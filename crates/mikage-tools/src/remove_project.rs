use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[serde(default)]
  #[schemars(description = "Also delete the project's threads, their \
                            worktrees and its automations. Without it, a \
                            project that has any is refused.")]
  force: bool,
  #[schemars(
    description = "A project id from list_projects.",
    with = "String"
  )]
  project_id: ProjectId,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  project_id: String,
}

pub(crate) struct RemoveProject(pub(crate) Gate);

impl TypedTool for RemoveProject {
  const DESCRIPTION: &'static str = "Remove a project from mikage the way the \
    app's sidebar does. Its files stay on disk; with force, its threads, \
    their worktrees and its automations are deleted too.";

  const NAME: &'static str = "remove_project";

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
    self
      .0
      .execute(
        &caller,
        None,
        Command::RemoveProject {
          force: arguments.force,
          project: arguments.project_id,
        },
      )
      .await?;

    Ok(Output {
      project_id: arguments.project_id.to_string(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture};

  #[tokio::test]
  async fn remove() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let orchestrator = &fixture.orchestrator;

    let scratch = orchestrator.open_scratch().await.unwrap();

    let list = ListProjects(orchestrator.state());

    let project = |id: ProjectId, current, name: &str, root: &str, threads| {
      serde_json::json!({
        "current": current,
        "name": name,
        "project_id": id.to_string(),
        "root": root,
        "threads": threads,
      })
    };

    let root = orchestrator.state().borrow().projects()[&caller.project]
      .root
      .to_string();

    let scratch_root = orchestrator.state().borrow().projects()[&scratch]
      .root
      .to_string();

    assert_eq!(
      call(&list, caller.clone(), serde_json::json!({}))
        .await
        .unwrap(),
      serde_json::json!({
        "projects": [
          project(caller.project, true, "repository", &root, 1),
          project(scratch, false, "No project", &scratch_root, 0),
        ],
      }),
    );

    let tool = RemoveProject(Gate::new(orchestrator));

    assert_eq!(
      call(
        &tool,
        caller.clone(),
        serde_json::json!({"project_id": caller.project.to_string()}),
      )
      .await
      .unwrap_err(),
      format!(
        "project `{}` has threads or automations: remove it with force to \
         delete them",
        caller.project,
      ),
    );

    assert_eq!(
      call(
        &tool,
        caller.clone(),
        serde_json::json!({"project_id": scratch.to_string()}),
      )
      .await
      .unwrap(),
      serde_json::json!({"project_id": scratch.to_string()}),
    );

    assert_eq!(
      call(&list, caller.clone(), serde_json::json!({}))
        .await
        .unwrap(),
      serde_json::json!({
        "projects": [project(caller.project, true, "repository", &root, 1)],
      }),
    );
  }
}
