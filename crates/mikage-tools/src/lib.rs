use {
  self::{
    add_project::AddProject, cancel_task::CancelTask, ceiling::Ceiling,
    commit_changes::CommitChanges, configure_settings::ConfigureSettings,
    create_automation::CreateAutomation,
    create_pull_request::CreatePullRequest, delegate_task::DelegateTask,
    fork_thread::ForkThread, gate::Gate, instructions::Instructions,
    list_automations::ListAutomations, list_projects::ListProjects,
    list_settings::ListSettings, list_threads::ListThreads,
    read_thread::ReadThread, remove_project::RemoveProject,
    schedule_argument::ScheduleArgument, send_message::SendMessage,
    status::Status, summary::Summary, tool_error::ToolError,
    triage_thread::TriageThread, update_automation::UpdateAutomation,
    workspace::Workspace,
  },
  mikage_mcp::{Caller, Registry, TypedTool},
  mikage_orchestration::Orchestrator,
  mikage_prompts::Template,
  mikage_protocol::{
    Access, Automation, AutomationId, AutomationSpec, Category, Change,
    Command, CommandId, CronError, Delivery, Exposure, HarnessInfo,
    HarnessName, Item, Kind, ProbeStatus, Progress, ProjectId, PromptText,
    Publish, Response, Risk, RunId, RunState, Schedule, Scope, ScopeKind,
    Session, SessionId, SessionState, SettingKey, SettingKeyError,
    SettingValue, State, TaskId, TaskOutcome, ThreadId, Timestamp,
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
    path::Path,
    sync::Arc,
    time::Duration,
  },
  tokio::sync::watch,
};

#[cfg(test)]
use self::testing::{call, caller, parent};

mod add_project;
mod cancel_task;
mod ceiling;
mod commit_changes;
mod configure_settings;
mod create_automation;
mod create_pull_request;
mod delegate_task;
mod fork_thread;
mod gate;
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
  let gate = Gate::new(orchestrator);

  Registry::default()
    .with_instructions(&instructions(Exposure::Direct))
    .register(Arc::new(AddProject(gate.clone())))
    .register(Arc::new(CancelTask(gate.clone())))
    .register(Arc::new(CommitChanges(gate.clone())))
    .register(Arc::new(ConfigureSettings(gate.clone())))
    .register(Arc::new(CreateAutomation(gate.clone())))
    .register(Arc::new(CreatePullRequest(gate.clone())))
    .register(Arc::new(DelegateTask(gate.clone())))
    .register(Arc::new(ForkThread(gate.clone())))
    .register(Arc::new(ListAutomations(orchestrator.state())))
    .register(Arc::new(ListProjects(orchestrator.state())))
    .register(Arc::new(ListSettings(gate.clone())))
    .register(Arc::new(ListThreads(orchestrator.state())))
    .register(Arc::new(ReadThread(gate.clone())))
    .register(Arc::new(RemoveProject(gate.clone())))
    .register(Arc::new(SendMessage(gate.clone())))
    .register(Arc::new(TriageThread(gate.clone())))
    .register(Arc::new(UpdateAutomation(gate.clone())))
}

#[cfg(test)]
mod tests {
  use {mikage_orchestration::Fixture, mikage_protocol::Exposure};

  #[tokio::test]
  async fn registry() {
    let fixture = Fixture::default();

    let tools = super::registry(&fixture.orchestrator)
      .definitions(Exposure::Direct)
      .into_iter()
      .map(|tool| tool.name.to_string())
      .collect::<Vec<String>>();

    assert_eq!(
      tools,
      [
        "add_project",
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

    let instructions = super::instructions(Exposure::Direct);

    assert_eq!(
      tools
        .into_iter()
        .filter(|tool| !instructions.contains(tool))
        .collect::<Vec<String>>(),
      Vec::<String>::new(),
    );
  }
}
