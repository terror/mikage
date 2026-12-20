use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  automations: Vec<Summary>,
}

pub struct ListAutomations(pub watch::Receiver<State>);

impl ListAutomations {
  fn list(state: &State, caller: &Caller) -> Output {
    Output {
      automations: state
        .automations()
        .iter()
        .filter(|(_, automation)| automation.spec.project == caller.project)
        .map(|(id, automation)| Summary::new(*id, automation))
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
  use {
    super::*,
    mikage_protocol::{AutomationSpec, Event, ProjectId, Timestamp},
  };

  #[test]
  fn list() {
    let [project, other] = [ProjectId::generate(), ProjectId::generate()];

    let [foo, bar] = [AutomationId::generate(), AutomationId::generate()];

    let mut state = State::default();

    let spec = |project: ProjectId, title: &str| AutomationSpec {
      config: BTreeMap::new(),
      harness: "foo".parse().unwrap(),
      project,
      prompt: "bar".into(),
      schedule: Schedule::Once {
        at: Timestamp::from(0),
      },
      title: title.into(),
    };

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ProjectCreated {
        id: other,
        name: "bar".into(),
        root: "/bar".into(),
      },
      Event::AutomationCreated {
        id: foo,
        next: Some(Timestamp::from(0)),
        spec: spec(project, "foo"),
        thread: None,
      },
      Event::AutomationCreated {
        id: bar,
        next: None,
        spec: spec(other, "bar"),
        thread: None,
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      serde_json::to_value(ListAutomations::list(
        &state,
        &caller(project, ThreadId::generate()),
      ))
      .unwrap(),
      serde_json::json!({
        "automations": [{
          "automation_id": foo.to_string(),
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
