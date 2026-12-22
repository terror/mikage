use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  automations: Vec<Summary>,
}

pub(crate) struct ListAutomations(pub(crate) watch::Receiver<State>);

impl ListAutomations {
  fn list(state: &State, caller: &Caller) -> Output {
    Output {
      automations: state
        .automations_of(caller.project)
        .map(|(id, automation)| Summary::new(id, automation))
        .collect(),
    }
  }
}

impl TypedTool for ListAutomations {
  const DESCRIPTION: &'static str = "List the automations in this project with \
    their schedule, next run and whether they are paused.";

  const NAME: &'static str = "list_automations";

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

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::History};

  #[test]
  fn list() {
    let history = History::default()
      .automates("bar")
      .project("bar")
      .automates("foo");

    assert_eq!(
      serde_json::to_value(ListAutomations::list(
        history.state(),
        &caller(history.project, history.thread),
      ))
      .unwrap(),
      serde_json::json!({
        "automations": [{
          "automation_id": history.automation.to_string(),
          "harness": "foo",
          "next_run": "1970-01-01T00:00:00Z",
          "options": {},
          "paused": false,
          "prompt": "bar",
          "schedule": "once at 1970-01-01T00:00:00Z",
          "thread_id": null,
          "title": "foo",
        }],
      }),
    );
  }
}
