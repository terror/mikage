use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[schemars(description = "The absolute path of a git repository, or of a \
                            directory inside one. It needs at least one \
                            commit.")]
  path: String,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  project_id: String,
}

pub(crate) struct AddProject(pub(crate) Gate);

impl TypedTool for AddProject {
  const DESCRIPTION: &'static str = "Add a git repository on this machine to \
    mikage as a project, the way the app's Add project does. It appears in \
    the sidebar and its files are left alone. Adding one mikage already \
    knows returns the same project.";

  const NAME: &'static str = "add_project";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().destructive(false).idempotent(true))
  }

  async fn run(
    &self,
    caller: Caller,
    Arguments { path }: Arguments,
  ) -> Result<Output, ToolError> {
    ensure! {
      Path::new(&path).is_absolute(),
      tool_error::ProjectRelative { path },
    }

    let response = self
      .0
      .execute(&caller, None, Command::OpenProject { root: path.into() })
      .await?;

    let Response::ProjectOpened { project } = response else {
      return tool_error::UnexpectedResponse { response }.fail();
    };

    Ok(Output {
      project_id: project.to_string(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::{Checkout, Fixture},
  };

  #[tokio::test]
  async fn add() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let orchestrator = &fixture.orchestrator;

    let tool = AddProject(Gate::new(orchestrator));

    let add = |path: &str| {
      call(&tool, caller.clone(), serde_json::json!({"path": path}))
    };

    assert_eq!(
      add("foo").await.unwrap_err(),
      "project path `foo` must be absolute",
    );

    let checkout = Checkout::init(&fixture.repository.with_file_name("bar"));

    checkout.write("foo/bar", "baz").commit("foo");

    let added = add(checkout.path().join("foo").as_str()).await.unwrap();

    assert_eq!(add(checkout.path().as_str()).await.unwrap(), added);

    assert_eq!(
      orchestrator
        .state()
        .borrow()
        .projects()
        .iter()
        .filter(|(id, _)| **id != caller.project)
        .map(|(id, project)| {
          (
            serde_json::json!({"project_id": id.to_string()}),
            project.root.clone(),
          )
        })
        .collect::<Vec<_>>(),
      [(added, checkout.path().to_owned())],
    );
  }
}
