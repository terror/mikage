use {
  mikage_mcp::{Caller, Registry, TypedTool},
  mikage_orchestration::Orchestrator,
  mikage_prompts::Template,
  mikage_protocol::{
    Automation, AutomationId, AutomationSpec, Category, Change, Command,
    CommandId, ConfigOption, CronError, Exposure, HarnessName, Item, Kind,
    ProjectId, PromptText, Publish, Response, Risk, RunId, RunState, Schedule,
    Scope, ScopeKind, SessionId, SettingKey, SettingKeyError, SettingValue,
    State, TaskId, TaskOutcome, ThreadId, ThreadState, Timestamp,
    TimestampError,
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
  configure_settings::ConfigureSettings, create_automation::CreateAutomation,
  create_pull_request::CreatePullRequest, delegate_task::DelegateTask,
  fork_thread::ForkThread, list_automations::ListAutomations,
  list_projects::ListProjects, list_settings::ListSettings,
  list_threads::ListThreads, read_thread::ReadThread,
  remove_project::RemoveProject, send_message::SendMessage,
  tool_error::ToolError, triage_thread::TriageThread,
  update_automation::UpdateAutomation,
};

use self::{
  ceiling::Ceiling, instructions::Instructions,
  schedule_argument::ScheduleArgument, status::Status, summary::Summary,
  workspace::Workspace,
};

#[cfg(test)]
use self::testing::{call, caller, parent};

mod cancel_task;
mod ceiling;
mod commit_changes;
mod configure_settings;
mod create_automation;
mod create_pull_request;
mod delegate_task;
mod fork_thread;
mod instructions;
mod list_automations;
mod list_projects;
mod list_settings;
mod list_threads;
mod read_thread;
mod remove_project;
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

fn command<T: TypedTool>(
  caller: &Caller,
  request: Option<String>,
) -> Option<CommandId> {
  request.map(|request| {
    CommandId::derive(&[&caller.session.to_string(), T::NAME, &request])
  })
}

pub fn instructions(exposure: Exposure) -> String {
  Instructions {
    proxy: exposure == Exposure::Proxy,
  }
  .render()
}

fn descends(state: &State, thread: ThreadId, ancestor: ThreadId) -> bool {
  std::iter::successors(Some(thread), |thread| {
    state.threads().get(thread).and_then(|thread| thread.parent)
  })
  .any(|thread| thread == ancestor)
}

pub fn registry(orchestrator: &Orchestrator) -> Registry {
  Registry::default()
    .with_instructions(&instructions(Exposure::Direct))
    .register(Arc::new(CancelTask(orchestrator.clone())))
    .register(Arc::new(CommitChanges(orchestrator.clone())))
    .register(Arc::new(ConfigureSettings(orchestrator.clone())))
    .register(Arc::new(CreateAutomation(orchestrator.clone())))
    .register(Arc::new(CreatePullRequest(orchestrator.clone())))
    .register(Arc::new(DelegateTask(orchestrator.clone())))
    .register(Arc::new(ForkThread(orchestrator.clone())))
    .register(Arc::new(ListAutomations(orchestrator.state())))
    .register(Arc::new(ListProjects(orchestrator.state())))
    .register(Arc::new(ListSettings(orchestrator.clone())))
    .register(Arc::new(ListThreads(orchestrator.state())))
    .register(Arc::new(ReadThread(orchestrator.clone())))
    .register(Arc::new(RemoveProject(orchestrator.clone())))
    .register(Arc::new(SendMessage(orchestrator.clone())))
    .register(Arc::new(TriageThread(orchestrator.clone())))
    .register(Arc::new(UpdateAutomation(orchestrator.clone())))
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
        "configure_settings",
        "create_automation",
        "create_pull_request",
        "delegate_task",
        "fork_thread",
        "list_automations",
        "list_projects",
        "list_settings",
        "list_threads",
        "read_thread",
        "remove_project",
        "send_message",
        "triage_thread",
        "update_automation",
      ],
    );
  }
}
