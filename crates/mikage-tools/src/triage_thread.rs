use super::*;

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Action {
  Archive,
  Delete,
  Settle,
  Snooze,
  Unarchive,
  Wake,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  action: Action,
  #[schemars(
    description = "With snooze, wake after this many minutes.",
    range(min = 1)
  )]
  minutes: Option<u32>,
  #[schemars(
    description = "A thread id in this project, from list_threads.",
    with = "String"
  )]
  thread_id: ThreadId,
  #[schemars(description = "With snooze, wake at this RFC 3339 time with an \
                            offset, such as 2026-01-01T09:00:00+01:00. \
                            Without minutes or until, the thread sleeps \
                            until woken.")]
  until: Option<String>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  action: Action,
  #[serde(skip_serializing_if = "Option::is_none")]
  snoozed_until: Option<String>,
  thread_id: String,
}

pub struct TriageThread(pub Orchestrator);

impl TypedTool for TriageThread {
  const DESCRIPTION: &'static str = "Triage a thread in this project the way \
    the app's sidebar does: archive it (hidden from the sidebar), unarchive \
    it, settle it (close it and remove its worktree; this thread settles \
    once the current turn ends), snooze it until a time or until woken, wake \
    it, or delete it with its history and worktree.";

  const NAME: &'static str = "triage_thread";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().destructive(true))
  }

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    let thread = arguments.thread_id;

    ensure!(
      self
        .0
        .state()
        .borrow()
        .threads()
        .get(&thread)
        .is_some_and(|thread| thread.project == caller.project),
      tool_error::ThreadNotFound {
        id: thread.to_string(),
      },
    );

    let until = match (arguments.until, arguments.minutes) {
      (Some(until), _) => until.parse()?,
      (None, Some(minutes)) => {
        ensure!(minutes > 0, tool_error::IntervalZero);
        Timestamp::now() + Duration::from_mins(minutes.into())
      }
      (None, None) => Timestamp::INDEFINITE,
    };

    let command = match arguments.action {
      Action::Archive => Command::ArchiveThread {
        archived: true,
        thread,
      },
      Action::Delete => Command::DeleteThread { thread },
      Action::Settle => Command::CloseThread { thread },
      Action::Snooze => Command::SnoozeThread {
        thread,
        until: Some(until),
      },
      Action::Unarchive => Command::ArchiveThread {
        archived: false,
        thread,
      },
      Action::Wake => Command::SnoozeThread {
        thread,
        until: None,
      },
    };

    if arguments.action == Action::Settle && thread == caller.thread {
      self
        .0
        .close_thread_after_turn(CommandId::generate(), thread)?;
    } else {
      self.0.execute(None, command).await?;
    }

    Ok(Output {
      action: arguments.action,
      snoozed_until: (arguments.action == Action::Snooze)
        .then(|| until.to_string()),
      thread_id: thread.to_string(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture, mikage_protocol::ProjectId};

  #[tokio::test]
  async fn triage() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(CommandId::generate(), caller.project, "bar", None)
      .await
      .unwrap();

    let tool = TriageThread(orchestrator.clone());

    let stranger = Caller {
      project: ProjectId::generate(),
      ..caller.clone()
    };

    assert_eq!(
      call(
        &tool,
        stranger,
        serde_json::json!({"action": "archive", "thread_id": thread.to_string()}),
      )
      .await
      .unwrap_err(),
      format!("no thread or task `{thread}`"),
    );

    assert_eq!(
      call(
        &tool,
        caller.clone(),
        serde_json::json!({
          "action": "snooze",
          "thread_id": thread.to_string(),
          "until": "2100-01-01T00:00:00Z",
        }),
      )
      .await
      .unwrap(),
      serde_json::json!({
        "action": "snooze",
        "snoozed_until": "2100-01-01T00:00:00Z",
        "thread_id": thread.to_string(),
      }),
    );

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].snoozed,
      Some("2100-01-01T00:00:00Z".parse().unwrap()),
    );

    call(
      &tool,
      caller.clone(),
      serde_json::json!({"action": "snooze", "thread_id": thread.to_string()}),
    )
    .await
    .unwrap();

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].snoozed,
      Some(Timestamp::INDEFINITE),
    );

    for action in ["wake", "archive", "unarchive", "settle", "delete"] {
      assert_eq!(
        call(
          &tool,
          caller.clone(),
          serde_json::json!({"action": action, "thread_id": thread.to_string()}),
        )
        .await
        .unwrap(),
        serde_json::json!({"action": action, "thread_id": thread.to_string()}),
      );
    }

    assert!(
      !orchestrator
        .state()
        .borrow()
        .threads()
        .contains_key(&thread)
    );

    let run = orchestrator
      .send(
        CommandId::generate(),
        caller.thread,
        "foo".parse().unwrap(),
        "wait".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| state.runs()[&run].state == RunState::Running)
      .await;

    assert_eq!(
      call(
        &tool,
        caller.clone(),
        serde_json::json!({
          "action": "settle",
          "thread_id": caller.thread.to_string(),
        }),
      )
      .await
      .unwrap(),
      serde_json::json!({
        "action": "settle",
        "thread_id": caller.thread.to_string(),
      }),
    );

    assert_eq!(
      orchestrator.state().borrow().threads()[&caller.thread].state,
      ThreadState::Open,
    );

    orchestrator.cancel(run).await.unwrap();

    fixture
      .wait(|state| {
        state.threads()[&caller.thread].state == ThreadState::Closed
      })
      .await;
  }
}
