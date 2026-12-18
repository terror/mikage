use {
  mikage_mcp::{BoxFuture, Caller, Registry, Tool},
  mikage_orchestration::Orchestrator,
  mikage_protocol::{
    Command, CommandId, HarnessName, Item, Response, Run, RunState, State,
    TaskId, TaskState, ThreadId, ThreadState,
  },
  rmcp::{
    model::{CallToolResult, ContentBlock, JsonObject, ToolAnnotations},
    schemars::{self, JsonSchema},
  },
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  std::{fmt::Display, sync::Arc, time::Duration},
  tokio::sync::watch,
};

pub use self::{
  cancel_task::CancelTask, delegate_task::DelegateTask,
  list_threads::ListThreads, read_thread::ReadThread,
  send_message::SendMessage,
};

use self::{status::Status, workspace::Workspace};

mod cancel_task;
mod delegate_task;
mod list_threads;
mod read_thread;
mod send_message;
mod status;
mod workspace;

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
    .register(Arc::new(CancelTask(orchestrator.clone())))
    .register(Arc::new(DelegateTask(orchestrator.clone())))
    .register(Arc::new(ListThreads(orchestrator.state())))
    .register(Arc::new(ReadThread(orchestrator.clone())))
    .register(Arc::new(SendMessage(orchestrator.clone())))
}

fn success(output: impl Serialize) -> CallToolResult {
  CallToolResult::structured(serde_json::to_value(output).unwrap())
}
