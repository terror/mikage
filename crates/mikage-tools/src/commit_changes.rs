use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[schemars(
    description = "The commit message. Leave it out to generate one from the \
                   staged changes."
  )]
  message: Option<String>,
  #[serde(default)]
  #[schemars(description = "Also push the commit to the thread's remote.")]
  push: bool,
  #[schemars(
    description = "Optional key that makes retries safe: a second call with \
                   the same request_id commits nothing new."
  )]
  request_id: Option<String>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  status: String,
  thread_id: String,
}

pub(crate) struct CommitChanges(pub(crate) Gate);

impl TypedTool for CommitChanges {
  const DESCRIPTION: &'static str = "Commit this thread's worktree changes, \
    with a generated message unless you pass one, and optionally push them to \
    the thread's remote. The commit runs after your current turn ends; its \
    result shows in the thread's git panel. Refused in a read-only mode such \
    as plan.";

  const NAME: &'static str = "commit_changes";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    self
      .0
      .execute(
        &caller,
        command::<Self>(&caller, arguments.request_id),
        Command::Commit {
          branch: None,
          files: None,
          message: arguments.message,
          publish: if arguments.push {
            Publish::Push
          } else {
            Publish::Commit
          },
          thread: caller.thread,
        },
      )
      .await?;

    Ok(Output {
      status: "queued".into(),
      thread_id: caller.thread.to_string(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture, mikage_protocol::CommitState};

  #[tokio::test]
  async fn commit() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let tool = CommitChanges(Gate::new(&fixture.orchestrator));

    assert_eq!(
      call(&tool, caller.clone(), serde_json::json!({"push": true}))
        .await
        .unwrap_err(),
      format!("thread `{}` has no remote to push to", caller.thread),
    );

    let worktree = fixture
      .wait(|state| !state.threads()[&caller.thread].worktree_state.pending())
      .await
      .threads()[&caller.thread]
      .worktree
      .clone();

    assert_eq!(
      call(&tool, caller.clone(), serde_json::json!({"message": "foo"}))
        .await
        .unwrap(),
      serde_json::json!({
        "status": "queued",
        "thread_id": caller.thread.to_string(),
      }),
    );

    assert_eq!(
      fixture
        .wait(|state| !matches!(
          state.threads()[&caller.thread].commit,
          Some(CommitState::Committing { .. }),
        ))
        .await
        .threads()[&caller.thread]
        .commit,
      Some(CommitState::Failed {
        message: format!("no changes to commit in `{worktree}`"),
      }),
    );
  }
}
