use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Filter {
  Any,
  Archived,
  Closed,
  #[default]
  Open,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Scope {
  Children,
  #[default]
  Project,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  #[serde(default = "Arguments::limit")]
  #[schemars(range(min = 1, max = 100))]
  limit: usize,
  #[serde(default)]
  scope: Scope,
  #[serde(default)]
  state: Filter,
}

impl Arguments {
  fn limit() -> usize {
    25
  }
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  threads: Vec<Summary>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Summary {
  harness: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  last_message: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  parent_thread_id: Option<String>,
  status: Status,
  #[serde(skip_serializing_if = "Option::is_none")]
  task_id: Option<String>,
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
      .filter(|(_, thread)| {
        arguments.scope == Scope::Project
          || thread.parent == Some(caller.thread)
      })
      .filter(|(_, thread)| match arguments.state {
        Filter::Any => true,
        Filter::Archived => thread.archived,
        Filter::Closed => {
          !thread.archived && thread.state == ThreadState::Closed
        }
        Filter::Open => !thread.archived && thread.state == ThreadState::Open,
      })
      .map(|(id, thread)| {
        let last_message = state
          .runs_of(*id)
          .rev()
          .filter(|(_, run)| !run.rewound)
          .flat_map(|(_, run)| run.transcript.items().iter().rev())
          .find_map(|item| match item {
            Item::Message { text } => {
              Some(text.chars().take(Self::LAST_MESSAGE).collect())
            }
            _ => None,
          });

        let task = state
          .tasks()
          .iter()
          .find(|(_, task)| task.child == *id)
          .map(|(task, _)| task.to_string());

        Summary {
          harness: thread.harness.as_ref().map(ToString::to_string),
          last_message,
          parent_thread_id: thread.parent.map(|parent| parent.to_string()),
          status: Status::of(state, *id),
          task_id: task,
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

impl TypedTool for ListThreads {
  const DESCRIPTION: &'static str = "List the mikage threads in this project, \
    newest first, with their status, harness and last assistant message.";

  const NAME: &'static str = "list_threads";

  type Arguments = Arguments;

  type Error = Infallible;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().read_only(true))
  }

  fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> impl Future<Output = Result<Output, Infallible>> + Send {
    future::ready(Ok(Self::list(&self.0.borrow(), &caller, &arguments)))
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{
      Capabilities, Event, ProjectId, RunId, SessionId, StopReason,
    },
  };

  #[test]
  fn list() {
    #[track_caller]
    fn case(
      state: &State,
      caller: &Caller,
      scope: Scope,
      filter: Filter,
      expected: &[&str],
    ) {
      assert_eq!(
        ListThreads::list(
          state,
          caller,
          &Arguments {
            limit: 25,
            scope,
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

    let [foo, bar, baz, qux, archived] = [
      ThreadId::generate(),
      ThreadId::generate(),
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

    for (thread, project, title, parent) in [
      (foo, project, "foo", None),
      (bar, project, "bar", None),
      (baz, other, "baz", None),
      (qux, project, "qux", Some(foo)),
      (archived, project, "quux", None),
    ] {
      events.push(Event::ThreadCreated {
        id: thread,
        parent,
        pending: false,
        project,
        title: title.into(),
        worktree: "/foo".into(),
      });
    }

    events.push(Event::ThreadClosed { id: bar });

    events.push(Event::ThreadArchived { id: archived });

    for event in events {
      state.apply(&event).unwrap();
    }

    let caller = caller(project, foo);

    case(
      &state,
      &caller,
      Scope::Project,
      Filter::Open,
      &["qux", "foo"],
    );
    case(&state, &caller, Scope::Project, Filter::Closed, &["bar"]);
    case(
      &state,
      &caller,
      Scope::Project,
      Filter::Any,
      &["quux", "qux", "bar", "foo"],
    );
    case(&state, &caller, Scope::Project, Filter::Archived, &["quux"]);
    case(&state, &caller, Scope::Children, Filter::Any, &["qux"]);
  }

  #[test]
  fn rewound() {
    let (project, thread, session) = (
      ProjectId::generate(),
      ThreadId::generate(),
      SessionId::generate(),
    );

    let [kept, failed] = [RunId::generate(), RunId::generate()];

    let message = |text: &str| vec![Item::Message { text: text.into() }].into();

    let mut state = State::default();

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/foo".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
      Event::RunStarted {
        id: kept,
        prompt: "foo".into(),
        session,
      },
      Event::RunCompleted {
        id: kept,
        stop_reason: StopReason::EndTurn,
        transcript: message("bar"),
      },
      Event::RunStarted {
        id: failed,
        prompt: "foo".into(),
        session,
      },
      Event::RunFailed {
        id: failed,
        message: "foo".into(),
        transcript: message("baz"),
      },
      Event::ThreadRewound {
        run: failed,
        thread,
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      ListThreads::list(
        &state,
        &caller(project, thread),
        &Arguments {
          limit: 25,
          scope: Scope::Project,
          state: Filter::Open,
        },
      )
      .threads,
      [Summary {
        harness: Some("foo".into()),
        last_message: Some("bar".into()),
        parent_thread_id: None,
        status: Status::Idle,
        task_id: None,
        thread_id: thread.to_string(),
        title: "foo".into(),
      }],
    );
  }
}
