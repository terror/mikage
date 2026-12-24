use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[schemars(
    description = "An automation id returned by create_automation or \
                   list_automations. Defaults to the automation that runs in \
                   this thread.",
    with = "Option<String>"
  )]
  automation_id: Option<AutomationId>,
  #[schemars(
    description = "Harness for the runs, such as claude-code, codex \
                            or pi.",
    with = "Option<String>"
  )]
  harness: Option<HarnessName>,
  #[schemars(
    description = "Harness options for the thread the automation starts when \
                   its thread is closed, such as {\"effort\": \"high\"}. \
                   Replaces the current options."
  )]
  options: Option<BTreeMap<String, String>>,
  #[schemars(description = "True pauses the automation, false resumes it.")]
  paused: Option<bool>,
  #[schemars(description = "The prompt each run sends.")]
  prompt: Option<String>,
  schedule: Option<ScheduleArgument>,
  #[schemars(description = "Short title.")]
  title: Option<String>,
}

pub(crate) struct UpdateAutomation(pub(crate) Gate);

impl UpdateAutomation {
  fn find(
    state: &State,
    caller: &Caller,
    id: Option<AutomationId>,
  ) -> Result<(AutomationId, Automation), ToolError> {
    let mut candidates = state.automations_of(caller.project);

    if let Some(id) = id {
      return candidates
        .find(|(candidate, _)| *candidate == id)
        .map(|(id, automation)| (id, automation.clone()))
        .context(tool_error::AutomationNotFound { id });
    }

    let here = candidates
      .filter(|(_, automation)| automation.thread == Some(caller.thread))
      .collect::<Vec<(AutomationId, &Automation)>>();

    match here.as_slice() {
      [(id, automation)] => Ok((*id, (*automation).clone())),
      _ => tool_error::ThreadAutomations { count: here.len() }.fail(),
    }
  }
}

impl TypedTool for UpdateAutomation {
  const DESCRIPTION: &'static str = "Change an automation in this project, by \
    default the one that runs in this thread: its title, prompt, schedule, \
    harness or options, or pause and resume it. Only the fields you pass \
    change.";

  const NAME: &'static str = "update_automation";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Summary;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Summary, ToolError> {
    let (id, automation) =
      Self::find(&self.0.state().borrow(), &caller, arguments.automation_id)?;

    let current = automation.spec.clone();

    let spec = AutomationSpec {
      config: arguments.options.unwrap_or(current.config),
      harness: arguments.harness.unwrap_or(current.harness),
      project: current.project,
      prompt: arguments.prompt.unwrap_or(current.prompt),
      schedule: match arguments.schedule {
        Some(schedule) => schedule.schedule()?,
        None => current.schedule,
      },
      title: arguments.title.unwrap_or(current.title),
    };

    let resumed = automation.paused() && arguments.paused == Some(false);

    let ceiling = Ceiling::of(&self.0.state().borrow(), caller.session)
      .filter(|_| spec != automation.spec || resumed);

    let spec = match ceiling {
      Some(ceiling) => AutomationSpec {
        config: ceiling.fill(spec.config),
        ..spec
      },
      None => spec,
    };

    if spec != automation.spec {
      self
        .0
        .execute(
          &caller,
          None,
          Command::UpdateAutomation {
            automation: id,
            spec,
          },
        )
        .await?;
    }

    if let Some(paused) = arguments.paused
      && paused != automation.paused()
    {
      self
        .0
        .execute(
          &caller,
          None,
          Command::PauseAutomation {
            automation: id,
            paused,
          },
        )
        .await?;
    }

    let state = self.0.state().borrow().clone();

    let updated = state
      .automations()
      .get(&id)
      .context(tool_error::AutomationNotFound { id })?;

    Ok(Summary::new(id, updated))
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{ProbeStatus, ProjectId},
  };

  #[tokio::test]
  async fn ceiling_without_session() {
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[(
        "FAKE_AGENT_MODES",
        r#"{"currentModeId":"default","availableModes":[{"id":"default","name":"Default"},{"id":"plan","name":"Plan"},{"id":"bypassPermissions","name":"Bypass"}]}"#,
      )],
    )]);

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let source = fixture.create(caller.project, "foo").await;

    source.send("bar").await.completes().await;

    orchestrator
      .configure(caller.thread, "mode".into(), "plan".into())
      .await
      .unwrap();

    let caller = Caller {
      session: fixture.session(caller.thread).await,
      ..caller
    };

    let tool = UpdateAutomation(Gate::new(orchestrator));

    let update = async |thread: Option<ThreadId>| {
      let Response::AutomationCreated { automation } = orchestrator
        .execute(
          None,
          Command::CreateAutomation {
            spec: AutomationSpec {
              config: BTreeMap::new(),
              harness: caller.harness.clone(),
              project: caller.project,
              prompt: "bar".into(),
              schedule: Schedule::Interval {
                minutes: NonZeroU32::MIN,
              },
              title: "baz".into(),
            },
            thread,
          },
        )
        .await
        .unwrap()
      else {
        unreachable!()
      };

      call(
        &tool,
        caller.clone(),
        serde_json::json!({
          "automation_id": automation,
          "options": {"mode": "plan"},
          "prompt": "qux",
        }),
      )
      .await
      .map(|output| output["prompt"].clone())
      .map_err(|error| error.replace(&automation.to_string(), "ID"))
    };

    let above = |mode: &str| {
      Err(format!(
        "automation `ID` runs in a thread with mode `{mode}`, above this \
         session's mode `plan`"
      ))
    };

    let allowed = || Ok("qux".into());

    let save = async |mode: &str| {
      fixture
        .configure(vec![Change {
          key: "harness.foo.option.mode".parse().unwrap(),
          scope: Scope::Global,
          value: Some(mode.into()),
        }])
        .await;
    };

    let thread = fixture.create(caller.project, "foo").await.id;

    assert_eq!(update(None).await, allowed());
    assert_eq!(update(Some(thread)).await, above("unknown"));

    orchestrator.probe();

    fixture
      .wait(|state| {
        state
          .harnesses()
          .get(&caller.harness)
          .is_some_and(|probe| probe.status == ProbeStatus::Ready)
      })
      .await;

    assert_eq!(update(Some(thread)).await, above("default"));

    save("bypassPermissions").await;

    assert_eq!(update(Some(thread)).await, above("bypassPermissions"));

    save("plan").await;

    assert_eq!(update(Some(thread)).await, allowed());

    let Response::ThreadCreated { thread: fork } = orchestrator
      .execute(
        None,
        Command::ForkThread {
          maker: None,
          run: None,
          thread: source.id,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    assert_eq!(update(Some(fork)).await, above("default"));

    orchestrator
      .configure(thread, "mode".into(), "bypassPermissions".into())
      .await
      .unwrap();

    assert_eq!(update(Some(thread)).await, above("bypassPermissions"));
  }

  #[tokio::test]
  async fn update() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let created = call(
      &CreateAutomation(Gate::new(orchestrator)),
      caller.clone(),
      serde_json::json!({
        "prompt": "bar",
        "schedule": {"type": "interval", "minutes": 5},
      }),
    )
    .await
    .unwrap();

    let id = created["automation_id"].as_str().unwrap().to_owned();

    let tool = UpdateAutomation(Gate::new(orchestrator));

    let update = |caller: Caller, arguments: serde_json::Value| {
      call(&tool, caller, arguments)
    };

    assert_eq!(
      update(
        caller.clone(),
        serde_json::json!({
          "automation_id": id,
          "options": {"effort": "high"},
          "paused": true,
          "schedule": {"type": "cron", "expression": "0 9 * * 1-5"},
          "title": "baz",
        }),
      )
      .await
      .unwrap(),
      serde_json::json!({
        "automation_id": id,
        "harness": "foo",
        "next_run": null,
        "options": {"effort": "high"},
        "paused": true,
        "prompt": "bar",
        "schedule": "cron 0 9 * * 1-5",
        "thread_id": caller.thread.to_string(),
        "title": "baz",
      }),
    );

    assert_eq!(
      update(caller.clone(), serde_json::json!({"paused": false}))
        .await
        .unwrap()["paused"],
      false,
    );

    let elsewhere = Caller {
      project: ProjectId::generate(),
      ..caller.clone()
    };

    for (caller, arguments, expected) in [
      (
        Caller {
          thread: ThreadId::generate(),
          ..caller.clone()
        },
        serde_json::json!({"paused": true}),
        "0 automations run in this thread: pass automation_id".into(),
      ),
      (
        elsewhere,
        serde_json::json!({"automation_id": id, "title": "qux"}),
        format!("automation `{id}` not found"),
      ),
      (
        caller.clone(),
        serde_json::json!({
          "automation_id": id,
          "schedule": {"type": "interval", "minutes": 0},
        }),
        "minutes must be at least 1".into(),
      ),
    ] {
      assert_eq!(update(caller, arguments).await.unwrap_err(), expected);
    }
  }
}
