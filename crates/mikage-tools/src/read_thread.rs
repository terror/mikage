use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[serde(default = "Arguments::max_chars")]
  #[schemars(range(min = 1000, max = 50000))]
  max_chars: usize,
  #[serde(default = "Arguments::runs")]
  #[schemars(range(min = 1, max = 20))]
  runs: usize,
  #[schemars(description = "A thread id, or a task id from delegate_task.")]
  thread_id: String,
}

impl Arguments {
  fn max_chars() -> usize {
    12_000
  }

  fn runs() -> usize {
    3
  }
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  runs: Vec<Turn>,
  status: Status,
  thread_id: String,
  title: String,
  truncated: bool,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Turn {
  messages: Vec<String>,
  prompt: String,
  run_id: String,
  status: String,
}

pub(crate) struct ReadThread(pub(crate) Gate);

impl ReadThread {
  fn read(
    state: &State,
    caller: &Caller,
    arguments: &Arguments,
  ) -> Result<(Output, Vec<TaskId>), ToolError> {
    let thread = arguments
      .thread_id
      .parse::<ThreadId>()
      .ok()
      .filter(|thread| state.threads().contains_key(thread))
      .or_else(|| {
        let task = arguments.thread_id.parse::<TaskId>().ok()?;
        state.tasks().get(&task).map(|task| task.child)
      })
      .filter(|thread| state.threads()[thread].project == caller.project)
      .context(tool_error::ThreadNotFound {
        id: &arguments.thread_id,
      })?;

    let runs = state.conversation(thread);

    let mut budget = arguments.max_chars;

    let mut truncated = false;

    let mut turns = runs
      .iter()
      .rev()
      .take(arguments.runs.clamp(1, 20))
      .map(|(id, run)| {
        let mut take = |text: &str| {
          let length = text.chars().count();

          if length > budget {
            truncated = true;
          }

          let text = text.chars().take(budget).collect::<String>();

          budget -= text.chars().count();

          text
        };

        let mut messages = run
          .transcript
          .items()
          .iter()
          .rev()
          .filter_map(|item| match item {
            Item::Message { text } => Some(take(text)),
            Item::Compaction { .. }
            | Item::Plan { .. }
            | Item::Retry(_)
            | Item::Thought { .. }
            | Item::ToolCall { .. } => None,
          })
          .filter(|text| !text.is_empty())
          .collect::<Vec<String>>();

        messages.reverse();

        let prompt = take(&run.prompt);

        Turn {
          messages,
          prompt,
          run_id: id.to_string(),
          status: match run.state {
            RunState::Cancelled => "cancelled",
            RunState::Completed { .. } => "completed",
            RunState::Failed { .. } => "failed",
            RunState::Limited { .. } => "limited",
            RunState::Queued => "queued",
            RunState::Running => "running",
          }
          .into(),
        }
      })
      .collect::<Vec<Turn>>();

    turns.reverse();

    let acknowledged = state
      .tasks()
      .iter()
      .filter(|(_, task)| {
        task.child == thread
          && task.parent == caller.thread
          && task
            .delivery()
            .is_some_and(|delivery| delivery != Delivery::Acknowledged)
      })
      .map(|(id, _)| *id)
      .collect();

    Ok((
      Output {
        runs: turns,
        status: Status::of(state, thread),
        thread_id: thread.to_string(),
        title: state.threads()[&thread].title.clone(),
        truncated,
      },
      acknowledged,
    ))
  }
}

impl TypedTool for ReadThread {
  const DESCRIPTION: &'static str = "Read the recent prompts and answers of a \
    mikage thread, such as a child started with delegate_task. Reading a \
    finished child's thread counts as receiving its result.";

  const NAME: &'static str = "read_thread";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().read_only(true))
  }

  fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> impl Future<Output = Result<Output, ToolError>> + Send {
    let read = Self::read(&self.0.state().borrow(), &caller, &arguments);

    future::ready(read.map(|(output, acknowledged)| {
      for task in acknowledged {
        self.0.acknowledge(&caller, task).ok();
      }

      output
    }))
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{Event, History, ProjectId, StopReason},
  };

  #[test]
  fn read() {
    let history = History::default().thread("foo");

    let caller = caller(history.project, history.thread);

    let history = history
      .delegates("bar", "baz")
      .session()
      .starts()
      .event(|history| Event::RunCompleted {
        id: history.run,
        stop_reason: StopReason::EndTurn,
        transcript: vec![
          Item::Message { text: "bob".into() },
          Item::Message {
            text: "quxquux".into(),
          },
        ]
        .into(),
      })
      .event(|history| Event::TaskEnded {
        id: history.task,
        state: TaskOutcome::Completed {
          result: "quxquux".into(),
        },
        wake: None,
      });

    let History {
      run, task, thread, ..
    } = history;

    let read =
      |history: &History, id: String, max_chars: usize, caller: &Caller| {
        ReadThread::read(
          history.state(),
          caller,
          &Arguments {
            max_chars,
            runs: 3,
            thread_id: id,
          },
        )
      };

    assert_eq!(
      read(&history, task.to_string(), 8, &caller).unwrap(),
      (
        Output {
          runs: vec![Turn {
            messages: vec!["b".into(), "quxquux".into()],
            prompt: String::new(),
            run_id: run.to_string(),
            status: "completed".into(),
          }],
          status: Status::Idle,
          thread_id: thread.to_string(),
          title: "bar".into(),
          truncated: true,
        },
        vec![task],
      ),
    );

    assert!(
      !read(&history, thread.to_string(), 100, &caller)
        .unwrap()
        .0
        .truncated
    );

    assert_eq!(
      read(
        &history,
        thread.to_string(),
        100,
        &Caller {
          project: ProjectId::generate(),
          ..caller.clone()
        },
      )
      .unwrap_err()
      .to_string(),
      format!("no thread or task `{thread}`"),
    );

    let history = history.event(|_| Event::ThreadRewound { run, thread });

    assert_eq!(
      read(&history, thread.to_string(), 100, &caller)
        .unwrap()
        .0
        .runs,
      [],
    );
  }
}
