use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[schemars(
    description = "The message for committing uncommitted changes first. \
                   Leave it out to generate one."
  )]
  message: Option<String>,
  #[schemars(
    description = "Optional key that makes retries safe: a second call with \
                   the same request_id opens nothing new."
  )]
  request_id: Option<String>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  status: String,
  thread_id: String,
}

pub(crate) struct CreatePullRequest(pub(crate) Gate);

impl TypedTool for CreatePullRequest {
  const DESCRIPTION: &'static str = "Open a GitHub pull request for this \
    thread's branch: commit any uncommitted changes (with a generated message \
    unless you pass one), push, and create the pull request with a generated \
    title and body through the server's gh CLI, or reuse the branch's open \
    pull request. It runs after your current turn ends; the pull request \
    shows in the thread's git panel. Refused in a read-only mode such as \
    plan.";

  const NAME: &'static str = "create_pull_request";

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
          publish: Publish::PullRequest,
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
  use {super::*, mikage_orchestration::Fixture};

  #[tokio::test]
  async fn pull_request() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let tool = CreatePullRequest(Gate::new(&fixture.orchestrator));

    assert_eq!(
      call(&tool, caller, serde_json::json!({}))
        .await
        .unwrap_err(),
      "Add an \"origin\" remote before creating a pull request.",
    );
  }
}
