use {
  mikage_mcp::{Caller, Registry, TypedTool},
  mikage_orchestration::Orchestrator,
  mikage_protocol::{
    Automation, AutomationId, AutomationSpec, Command, CommandId, CronError,
    HarnessName, Item, Response, Run, RunId, RunState, Schedule, State, TaskId,
    TaskState, ThreadId, ThreadState, Timestamp, TimestampError,
  },
  rmcp::{
    model::ToolAnnotations,
    schemars::{self, JsonSchema},
  },
  serde::{Deserialize, Serialize},
  snafu::{OptionExt, Snafu, ensure},
  std::{
    collections::BTreeMap,
    convert::Infallible,
    future::{self, Future},
    num::NonZeroU32,
    sync::Arc,
    time::Duration,
  },
  tokio::sync::watch,
};

pub use self::{
  cancel_task::CancelTask, commit_changes::CommitChanges,
  create_automation::CreateAutomation, create_pull_request::CreatePullRequest,
  delegate_task::DelegateTask, fork_thread::ForkThread,
  list_automations::ListAutomations, list_threads::ListThreads,
  read_thread::ReadThread, send_message::SendMessage, tool_error::ToolError,
  triage_thread::TriageThread, update_automation::UpdateAutomation,
};

use self::{
  schedule_argument::ScheduleArgument, status::Status, summary::Summary,
  workspace::Workspace,
};

#[cfg(test)]
use self::testing::{call, caller, parent};

mod cancel_task;
mod commit_changes;
mod create_automation;
mod create_pull_request;
mod delegate_task;
mod fork_thread;
mod list_automations;
mod list_threads;
mod read_thread;
mod schedule_argument;
mod send_message;
mod status;
mod summary;
#[cfg(test)]
mod testing;
mod tool_error;
mod triage_thread;
mod update_automation;
mod workspace;

pub const INSTRUCTIONS: &str = "You are running inside mikage, which \
  coordinates several coding agents working on the same project. Use the \
  mikage tools to delegate self-contained work to other agents \
  (delegate_task), check on threads (list_threads, read_thread), message the \
  thread that started you or threads you started (send_message), cancel \
  tasks you started (cancel_task), archive, snooze, wake or delete threads \
  (triage_thread), fork a thread from one of its responses (fork_thread), commit this thread's changes or open a pull request for \
  them (commit_changes, create_pull_request), and schedule prompts to run \
  later or on a repeat (create_automation, list_automations, \
  update_automation). When a delegated task finishes, its result \
  arrives in this thread as a new message, so keep working or end your turn \
  instead of polling.";

pub const PROXY_INSTRUCTIONS: &str = "Only some mikage tools are listed. \
  Find the others with tool_search and call them with tool_call.";

const TITLE: usize = 60;

fn command<T: TypedTool>(
  caller: &Caller,
  request: Option<String>,
) -> Option<CommandId> {
  request.map(|request| {
    CommandId::derive(&[&caller.session.to_string(), T::NAME, &request])
  })
}

fn descends(state: &State, thread: ThreadId, ancestor: ThreadId) -> bool {
  std::iter::successors(Some(thread), |thread| {
    state.threads().get(thread).and_then(|thread| thread.parent)
  })
  .any(|thread| thread == ancestor)
}

pub fn registry(orchestrator: &Orchestrator) -> Registry {
  Registry::default()
    .with_instructions(INSTRUCTIONS)
    .register(Arc::new(CancelTask(orchestrator.clone())))
    .register(Arc::new(CommitChanges(orchestrator.clone())))
    .register(Arc::new(CreateAutomation(orchestrator.clone())))
    .register(Arc::new(CreatePullRequest(orchestrator.clone())))
    .register(Arc::new(DelegateTask(orchestrator.clone())))
    .register(Arc::new(ForkThread(orchestrator.clone())))
    .register(Arc::new(ListAutomations(orchestrator.state())))
    .register(Arc::new(ListThreads(orchestrator.state())))
    .register(Arc::new(ReadThread(orchestrator.clone())))
    .register(Arc::new(SendMessage(orchestrator.clone())))
    .register(Arc::new(TriageThread(orchestrator.clone())))
    .register(Arc::new(UpdateAutomation(orchestrator.clone())))
}

fn title(text: &str) -> String {
  text
    .lines()
    .next()
    .unwrap_or_default()
    .chars()
    .take(TITLE)
    .collect()
}

#[cfg(test)]
mod tests {
  use {mikage_orchestration::Fixture, mikage_protocol::Exposure};

  #[tokio::test]
  async fn registry() {
    let fixture = Fixture::default();

    assert_eq!(
      super::registry(&fixture.orchestrator)
        .definitions(Exposure::Direct)
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect::<Vec<String>>(),
      [
        "cancel_task",
        "commit_changes",
        "create_automation",
        "create_pull_request",
        "delegate_task",
        "fork_thread",
        "list_automations",
        "list_threads",
        "read_thread",
        "send_message",
        "triage_thread",
        "update_automation",
      ],
    );
  }
}
