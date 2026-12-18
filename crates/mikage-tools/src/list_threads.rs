use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Filter {
  Any,
  Closed,
  #[default]
  Open,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {
  #[serde(default = "Arguments::limit")]
  #[schemars(range(min = 1, max = 100))]
  limit: usize,
  #[serde(default)]
  state: Filter,
}

impl Arguments {
  fn limit() -> usize {
    25
  }
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Output {
  threads: Vec<Summary>,
}

#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
  Closed,
  Failed,
  Idle,
  Working,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Summary {
  harness: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  last_message: Option<String>,
  status: Status,
  thread_id: String,
  title: String,
}

pub struct ListThreads(pub watch::Receiver<State>);

impl ListThreads {
  const LAST_MESSAGE: usize = 500;

  fn list(state: &State, caller: &Caller, arguments: &Arguments) -> Output {
    let mut threads = state
      .threads()
      .iter()
      .filter(|(_, thread)| thread.project == caller.project)
      .filter(|(_, thread)| match arguments.state {
        Filter::Any => true,
        Filter::Closed => thread.state == ThreadState::Closed,
        Filter::Open => thread.state == ThreadState::Open,
      })
      .map(|(id, thread)| {
        let runs = state
          .runs()
          .values()
          .filter(|run| run.thread == *id)
          .collect::<Vec<_>>();

        let status = if thread.state == ThreadState::Closed {
          Status::Closed
        } else if runs
          .iter()
          .any(|run| matches!(run.state, RunState::Queued | RunState::Running))
        {
          Status::Working
        } else if runs
          .last()
          .is_some_and(|run| matches!(run.state, RunState::Failed { .. }))
        {
          Status::Failed
        } else {
          Status::Idle
        };

        let last_message = runs.iter().rev().find_map(|run| {
          run
            .transcript
            .items()
            .iter()
            .rev()
            .find_map(|item| match item {
              Item::Message { text } => {
                Some(text.chars().take(Self::LAST_MESSAGE).collect())
              }
              _ => None,
            })
        });

        Summary {
          harness: thread.harness.as_ref().map(ToString::to_string),
          last_message,
          status,
          thread_id: id.to_string(),
          title: thread.title.clone(),
        }
      })
      .collect::<Vec<Summary>>();

    threads.reverse();

    threads.truncate(arguments.limit);

    Output { threads }
  }
}

impl Tool for ListThreads {
  fn call(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> BoxFuture<'_, CallToolResult> {
    Box::pin(async move {
      let arguments =
        match serde_json::from_value::<Arguments>(arguments.into()) {
          Ok(arguments) => arguments,
          Err(error) => {
            return CallToolResult::error(vec![ContentBlock::text(
              error.to_string(),
            )]);
          }
        };

      let output = Self::list(&self.0.borrow(), &caller, &arguments);

      CallToolResult::structured(serde_json::to_value(output).unwrap())
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "list_threads",
      "List the mikage threads in this project, newest first, with their \
       status, harness and last assistant message.",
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
    mikage_protocol::{Event, ProjectId, SessionId, ThreadId},
  };

  #[test]
  fn list() {
    #[track_caller]
    fn case(state: &State, caller: &Caller, filter: Filter, expected: &[&str]) {
      assert_eq!(
        ListThreads::list(
          state,
          caller,
          &Arguments {
            limit: 25,
            state: filter,
          },
        )
        .threads
        .iter()
        .map(|summary| summary.title.as_str())
        .collect::<Vec<&str>>(),
        expected,
      );
    }

    let project = ProjectId::generate();

    let [foo, bar, baz] = [
      ThreadId::generate(),
      ThreadId::generate(),
      ThreadId::generate(),
    ];

    let other = ProjectId::generate();

    let mut state = State::default();

    let mut events = vec![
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
    ];

    for (thread, project, title) in [
      (foo, project, "foo"),
      (bar, project, "bar"),
      (baz, other, "baz"),
    ] {
      events.push(Event::ThreadCreated {
        id: thread,
        pending: false,
        project,
        title: title.into(),
        worktree: "/foo".into(),
      });
    }

    events.push(Event::ThreadClosed { id: bar });

    for event in events {
      state.apply(&event).unwrap();
    }

    let caller = Caller {
      harness: "foo".parse().unwrap(),
      project,
      session: SessionId::generate(),
      thread: foo,
    };

    case(&state, &caller, Filter::Open, &["foo"]);
    case(&state, &caller, Filter::Closed, &["bar"]);
    case(&state, &caller, Filter::Any, &["bar", "foo"]);
  }
}
