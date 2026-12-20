use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  projects: Vec<Summary>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Summary {
  current: bool,
  name: String,
  project_id: String,
  root: String,
  threads: usize,
}

pub struct ListProjects(pub watch::Receiver<State>);

impl ListProjects {
  fn list(state: &State, caller: &Caller) -> Output {
    Output {
      projects: state
        .projects()
        .iter()
        .map(|(id, project)| Summary {
          current: *id == caller.project,
          name: project.name.clone(),
          project_id: id.to_string(),
          root: project.root.to_string(),
          threads: state
            .threads()
            .values()
            .filter(|thread| thread.project == *id)
            .count(),
        })
        .collect(),
    }
  }
}

impl TypedTool for ListProjects {
  const DESCRIPTION: &'static str = "List the projects mikage knows, with \
    their root directory, thread count and which one this thread is in.";

  const NAME: &'static str = "list_projects";

  type Arguments = Arguments;

  type Error = Infallible;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().read_only(true))
  }

  fn run(
    &self,
    caller: Caller,
    _arguments: Arguments,
  ) -> impl Future<Output = Result<Output, Infallible>> + Send {
    future::ready(Ok(Self::list(&self.0.borrow(), &caller)))
  }
}
