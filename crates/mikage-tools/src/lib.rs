use {
  mikage_mcp::{BoxFuture, Caller, Registry, Tool},
  mikage_orchestration::Orchestrator,
  mikage_protocol::{
    Automation, AutomationId, AutomationSpec, Command, CommandId, CronError,
    Destination, HarnessName, Item, Response, Run, RunState, Schedule, State,
    TaskId, TaskState, ThreadId, ThreadState, TimestampError,
  },
  rmcp::{
    model::{CallToolResult, ContentBlock, JsonObject, ToolAnnotations},
    schemars::{self, JsonSchema},
  },
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  std::{
    collections::BTreeMap, fmt::Display, num::NonZeroU32, sync::Arc,
    time::Duration,
  },
  tokio::sync::watch,
};

pub use self::{
  cancel_task::CancelTask, create_automation::CreateAutomation,
  delegate_task::DelegateTask, list_automations::ListAutomations,
  list_threads::ListThreads, read_thread::ReadThread,
  send_message::SendMessage, update_automation::UpdateAutomation,
};

use self::{
  schedule_argument::ScheduleArgument, status::Status, summary::Summary,
  workspace::Workspace,
};

mod cancel_task;
mod create_automation;
mod delegate_task;
mod list_automations;
mod list_threads;
mod read_thread;
mod schedule_argument;
mod send_message;
mod status;
mod summary;
mod update_automation;
mod workspace;

pub const INSTRUCTIONS: &str = "You are running inside mikage, which \
  coordinates several coding agents working on the same project. Use the \
  mikage tools to delegate self-contained work to other agents \
  (delegate_task), check on threads (list_threads, read_thread), message the \
  thread that started you or threads you started (send_message), cancel \
  tasks you started (cancel_task), and schedule prompts to run later or on a \
  repeat (create_automation, list_automations, update_automation). When a delegated task finishes, its result \
  arrives in this thread as a new message, so keep working or end your turn \
  instead of polling.";

pub const PROXY_INSTRUCTIONS: &str = "Only some mikage tools are listed. \
  Find the others with tool_search and call them with tool_call.";

fn arguments<T: DeserializeOwned>(
  arguments: JsonObject,
) -> Result<T, CallToolResult> {
  serde_json::from_value(arguments.into()).map_err(failure)
}

fn descends(state: &State, thread: ThreadId, ancestor: ThreadId) -> bool {
  std::iter::successors(Some(thread), |thread| {
    state.threads().get(thread).and_then(|thread| thread.parent)
  })
  .any(|thread| thread == ancestor)
}

fn failure(error: impl Display) -> CallToolResult {
  CallToolResult::error(vec![ContentBlock::text(error.to_string())])
}

pub fn registry(orchestrator: &Orchestrator) -> Registry {
  Registry::default()
    .with_instructions(INSTRUCTIONS)
    .register(Arc::new(CancelTask(orchestrator.clone())))
    .register(Arc::new(CreateAutomation(orchestrator.clone())))
    .register(Arc::new(DelegateTask(orchestrator.clone())))
    .register(Arc::new(ListAutomations(orchestrator.state())))
    .register(Arc::new(ListThreads(orchestrator.state())))
    .register(Arc::new(ReadThread(orchestrator.clone())))
    .register(Arc::new(SendMessage(orchestrator.clone())))
    .register(Arc::new(UpdateAutomation(orchestrator.clone())))
}

fn success(output: impl Serialize) -> CallToolResult {
  CallToolResult::structured(serde_json::to_value(output).unwrap())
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
        "create_automation",
        "delegate_task",
        "list_automations",
        "list_threads",
        "read_thread",
        "send_message",
        "update_automation",
      ],
    );
  }
}
