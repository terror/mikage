use super::*;

impl Orchestrator {
  const SUGGESTION_TIMEOUT: Duration = Duration::from_secs(30);

  const SUMMARY_CALLS: usize = 3;

  const SUMMARY_TIMEOUT: Duration = Duration::from_secs(30);

  const TITLE_TIMEOUT: Duration = Duration::from_secs(30);

  pub(super) fn answer(run: &Run) -> Option<&str> {
    run.transcript.messages().next_back()
  }

  pub(super) fn queue_suggestion(&self, id: RunId) {
    let result = self.log().commit(|state| {
      let suggest = state.suggestible(id).then(|| {
        Effect::Suggest {
          run: id,
          thread: state.runs()[&id].thread,
        }
        .enqueue(CommandId::generate())
      });

      Ok(Commit::new().effects(suggest))
    });

    result.report(format_args!("queue a suggestion after run `{id}`"));
  }

  pub(super) fn queue_summaries(&self, id: RunId) {
    let thread = {
      let state = self.log().read();

      if Self::summarizable(&state, id).is_empty() {
        return;
      }

      state.runs()[&id].thread
    };

    if !self.0.summaries.enqueue(id) {
      return;
    }

    let summarize = Effect::Summarize { run: id, thread };

    let commit = Commit::new().effect(summarize.enqueue(CommandId::generate()));

    let queued = self
      .log()
      .commit(|_| Ok(commit))
      .report(format_args!("queue summaries of run `{id}`"));

    if queued.is_none() {
      self.0.summaries.dequeue(id);
    }
  }

  pub(super) async fn suggest(&self, id: RunId) -> Result<Vec<Event>> {
    let (harness, project, prompt) = {
      let state = self.log().read();

      if !state.suggestible(id) {
        return Ok(Vec::new());
      }

      let run = &state.runs()[&id];

      let thread = state.thread(run.thread)?;

      let Some(answer) = Self::answer(run) else {
        return Ok(Vec::new());
      };

      let Some(harness) = self.0.harnesses.generator(state.settings(), thread)
      else {
        return Ok(Vec::new());
      };

      let prompt = SuggestionPrompt {
        answer,
        message: &run.message(),
        prompt_len: Run::SUGGESTION_LEN,
      }
      .render();

      (harness, thread.project, prompt)
    };

    let reply = self
      .0
      .harnesses
      .generate(&harness, project, prompt, Self::SUGGESTION_TIMEOUT)
      .await?;

    let Some(prompt) = Reply(&reply).suggestion() else {
      return Ok(Vec::new());
    };

    self.log().commit(|state| {
      let suggested = state
        .suggestible(id)
        .then_some(Event::PromptSuggested { prompt, run: id });

      Ok(Commit::new().events(suggested))
    })?;

    Ok(Vec::new())
  }

  pub(super) fn summarizable(state: &State, id: RunId) -> Vec<Range<usize>> {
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
    self.0.summaries.dequeue(id);

    let (firsts, harness, project, prompt) = {
      let state = self.log().read();

      let groups = Self::summarizable(&state, id);

      if groups.is_empty() {
        return Ok(Vec::new());
      }

      let run = &state.runs()[&id];

      let Some(thread) = state.threads().get(&run.thread) else {
        return Ok(Vec::new());
      };

      let Some(harness) = self.0.harnesses.generator(state.settings(), thread)
      else {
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

      (
        groups[..count]
          .iter()
          .map(|group| group.start)
          .collect::<Vec<usize>>(),
        harness,
        thread.project,
        prompt.render(),
      )
    };

    if !self.0.summaries.request(id) {
      return Ok(Vec::new());
    }

    let reply = self
      .0
      .harnesses
      .generate(&harness, project, prompt, Self::SUMMARY_TIMEOUT)
      .await?;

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

  pub(super) async fn title(
    &self,
    id: ThreadId,
    harness: &HarnessName,
    run: RunId,
  ) -> Result<Vec<Event>> {
    let (harness, project, prompt) = {
      let state = self.log().read();

      let thread = state.thread(id)?;

      let run = state.run(run)?;

      let harness = state
        .settings()
        .text_harness(Some(thread.project))
        .unwrap_or_else(|| harness.clone());

      let attachments = run
        .attachments
        .iter()
        .map(|attachment| attachment.name().to_owned())
        .collect::<Vec<String>>();

      let harness = self.0.harnesses.get(state.settings(), &harness)?;

      let prompt = TitlePrompt {
        attachments: &attachments,
        message: &run.prompt,
        project: state
          .projects()
          .get(&thread.project)
          .map(|project| project.name.as_str()),
        title_len: Reply::TITLE_LEN,
      }
      .render();

      (harness, thread.project, prompt)
    };

    let reply = self
      .0
      .harnesses
      .generate(&harness, project, prompt, Self::TITLE_TIMEOUT)
      .await?;

    let title = Reply(&reply)
      .title()
      .context(error::TitleInvalid { reply })?;

    Ok(vec![Event::ThreadTitled { id, title }])
  }

  pub(super) fn untitled(state: &State, id: ThreadId, prompt: &Prompt) -> bool {
    state.threads().get(&id).is_some_and(|thread| {
      let unasked = thread.side_chat() && thread.title == Thread::SIDE_CHAT;

      let first = thread.title == prompt.title();

      (unasked || first) && state.settings().titles(Some(thread.project))
    }) && state.runs_of(id).next().is_none()
  }
}
