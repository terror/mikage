use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Output {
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

impl Tool for ListAutomations {
  fn call(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> BoxFuture<'_, CallToolResult> {
    Box::pin(async move {
      if let Err(error) = super::arguments::<Arguments>(arguments) {
        return error;
      }

      success(Self::list(&self.0.borrow(), &caller))
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "list_automations",
      "List the automations in this project with their schedule, next run \
       and whether they are paused.",
      Arc::new(JsonObject::new()),
    )
    .with_input_schema::<Arguments>()
    .with_output_schema::<Output>()
    .with_annotations(ToolAnnotations::new().read_only(true))
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{
      AutomationSpec, Event, Exposure, ProjectId, SessionId, ThreadId,
      Timestamp,
    },
  };

  #[test]
  fn list() {
    let [project, other] = [ProjectId::generate(), ProjectId::generate()];

    let [foo, bar] = [AutomationId::generate(), AutomationId::generate()];

    let mut state = State::default();

    let spec = |project: ProjectId, title: &str| AutomationSpec {
      config: BTreeMap::new(),
      destination: Destination::NewThread,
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
      },
      Event::AutomationCreated {
        id: bar,
        next: None,
        spec: spec(other, "bar"),
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      serde_json::to_value(ListAutomations::list(
        &state,
        &Caller {
          exposure: Exposure::Direct,
          harness: "foo".parse().unwrap(),
          project,
          session: SessionId::generate(),
          thread: ThreadId::generate(),
        },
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
