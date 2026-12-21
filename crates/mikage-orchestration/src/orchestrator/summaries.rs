use super::*;

impl Orchestrator {
  const SUMMARY_CALLS: usize = 3;

  const SUMMARY_TIMEOUT: Duration = Duration::from_secs(30);

  pub(super) fn generator(
    &self,
    state: &State,
    thread: &Thread,
  ) -> Option<Harness> {
    let name = state
      .settings()
      .text_harness(Some(thread.project))
      .or_else(|| thread.harness.clone())
      .unwrap_or_else(|| state.settings().harness(Some(thread.project)));

    let harnesses =
      self.instances(state.settings().harnesses(&self.builtins()));

    let usable = harnesses.iter().filter(|harness| harness.enabled);

    usable
      .clone()
      .find(|harness| harness.name == name)
      .or_else(|| usable.clone().next())
      .cloned()
  }

  pub(super) fn queue_summaries(&self, id: RunId) {
    let thread = {
      let state = self.0.state.borrow();

      if Self::summarizable(&state, id).is_empty() {
        return;
      }

      state.runs()[&id].thread
    };

    if !self
      .0
      .summarizing
      .lock()
      .unwrap()
      .entry(id)
      .or_default()
      .enqueue()
    {
      return;
    }

    if let Err(error) = self.commit(Commit {
      enqueue: vec![Self::enqueue(
        CommandId::generate(),
        &Effect::Summarize { run: id, thread },
      )],
      ..Commit::default()
    }) {
      eprintln!(
        "error: failed to queue summaries of run `{id}`: {}",
        ErrorChain(&error)
      );

      self
        .0
        .summarizing
        .lock()
        .unwrap()
        .entry(id)
        .or_default()
        .dequeue();
    }
  }

  fn summarizable(state: &State, id: RunId) -> Vec<Range<usize>> {
    let Some(run) = state.runs().get(&id) else {
      return Vec::new();
    };

    let project = state
      .threads()
      .get(&run.thread)
      .map(|thread| thread.project);

    if !state.settings().summaries(project) {
      return Vec::new();
    }

    run
      .closed()
      .into_iter()
      .filter(|group| {
        !run.summaries.contains_key(&group.start)
          && run.transcript.items()[group.clone()]
            .iter()
            .filter(|item| matches!(item, Item::ToolCall { .. }))
            .count()
            >= Self::SUMMARY_CALLS
      })
      .collect()
  }

  pub(super) async fn summarize(&self, id: RunId) -> Result<Vec<Event>> {
    self
      .0
      .summarizing
      .lock()
      .unwrap()
      .entry(id)
      .or_default()
      .dequeue();

    let (firsts, harness, generation) = {
      let state = self.0.state.borrow();

      let groups = Self::summarizable(&state, id);

      if groups.is_empty() {
        return Ok(Vec::new());
      }

      let run = &state.runs()[&id];

      let Some(thread) = state.threads().get(&run.thread) else {
        return Ok(Vec::new());
      };

      let Some(harness) = self.generator(&state, thread) else {
        return Ok(Vec::new());
      };

      let steps = groups
        .iter()
        .map(|group| {
          StepGroup::new(
            run.transcript.items(),
            group.clone(),
            &thread.worktree,
          )
        })
        .collect::<Vec<StepGroup>>();

      let prompt = SummaryPrompt::fit(&steps, &run.prompt);

      let count = prompt.groups.len();

      let model = state
        .settings()
        .text_model(Some(thread.project), &harness.name);

      (
        groups[..count]
          .iter()
          .map(|group| group.start)
          .collect::<Vec<usize>>(),
        harness,
        Generation {
          model,
          prompt: prompt.render(),
          timeout: Self::SUMMARY_TIMEOUT,
        },
      )
    };

    if !self
      .0
      .summarizing
      .lock()
      .unwrap()
      .entry(id)
      .or_default()
      .request()
    {
      return Ok(Vec::new());
    }

    let reply = self.0.driver.generate(&harness, generation).await?;

    let summaries =
      Reply(&reply)
        .summaries(firsts.len())
        .context(error::SummaryReply {
          harness: harness.name.clone(),
          run: id,
        })?;

    Ok(
      firsts
        .into_iter()
        .zip(summaries)
        .map(|(first, summary)| Event::StepsSummarized {
          first,
          run: id,
          summary,
        })
        .collect(),
    )
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{
      Capabilities, Scope, SettingValue, StopReason, ToolCallStatus, ToolDetail,
    },
    mikage_provider_acp::Acp,
    tempfile::TempDir,
  };

  fn completed(project: ProjectId, run: RunId, items: &str) -> Vec<Event> {
    let (thread, session) = (ThreadId::generate(), SessionId::generate());

    vec![
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/bar".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      },
      Event::RunCompleted {
        id: run,
        stop_reason: StopReason::EndTurn,
        transcript: items
          .chars()
          .map(|c| match c {
            'm' => Item::Message { text: "foo".into() },
            _ => Item::ToolCall {
              detail: ToolDetail::default(),
              id: "foo".into(),
              status: ToolCallStatus::Completed,
              title: "foo".into(),
            },
          })
          .collect::<Vec<Item>>()
          .into(),
      },
    ]
  }

  #[tokio::test]
  async fn queue_summaries() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let run = RunId::generate();

    Store::open(&data.join("mikage.redb"))
      .unwrap()
      .commit(
        Timestamp::from(1),
        Commit {
          events: completed(ProjectId::generate(), run, "cccm"),
          ..Commit::default()
        },
      )
      .unwrap();

    let orchestrator = Orchestrator::open(
      data,
      Acp::default(),
      vec![Fixture::harness("foo", &[])],
      Timing::default(),
    )
    .unwrap();

    orchestrator.queue_summaries(run);

    let state = tokio::time::timeout(
      Duration::from_secs(5),
      orchestrator
        .state()
        .wait_for(|state| !state.runs()[&run].summaries.is_empty()),
    )
    .await
    .unwrap()
    .unwrap()
    .clone();

    assert_eq!(state.runs()[&run].summaries, [(0, "Foo 1".into())].into());
  }

  #[tokio::test]
  async fn summarize() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "steps".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&run].summaries.is_empty())
      .await;

    assert_eq!(state.runs()[&run].summaries, [(0, "Foo 1".into())].into());
  }

  #[test]
  fn summarizable() {
    #[track_caller]
    fn case(
      items: &str,
      summarized: Option<usize>,
      enabled: bool,
      expected: &[(usize, usize)],
    ) {
      let (project, run) = (ProjectId::generate(), RunId::generate());

      let mut events = completed(project, run, items);

      events.push(Event::SettingChanged {
        key: SettingKey::Summaries,
        scope: Scope::Project(project),
        value: Some(SettingValue::Bool(enabled)),
      });

      events.extend(summarized.map(|first| Event::StepsSummarized {
        first,
        run,
        summary: "foo".into(),
      }));

      let mut state = State::default();

      for event in &events {
        state.apply(event).unwrap();
      }

      assert_eq!(
        Orchestrator::summarizable(&state, run)
          .into_iter()
          .map(|group| (group.start, group.end))
          .collect::<Vec<(usize, usize)>>(),
        expected,
      );
    }

    case("cccmcc", None, true, &[(0, 3)]);
    case("cccmccc", None, true, &[(0, 3), (4, 7)]);
    case("cccmccc", Some(0), true, &[(4, 7)]);
    case("ccc", None, false, &[]);
  }
}
