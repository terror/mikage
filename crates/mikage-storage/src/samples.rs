use {
  super::*,
  mikage_protocol::{
    ApprovalOption, ApprovalOptionKind, ApprovalResponse, Attachment,
    AuthMethod, ConfigOption, ConfigValue, FileChange, Item, Origin, PlanEntry,
    PlanStatus, Probe, ProbeStatus, SlashCommand, StopReason, TaskState,
    ToolCallStatus, ToolContent, ToolDetail, ToolKind, Transcript,
  },
  std::{fmt::Debug, str::FromStr},
};

fn config_option() -> ConfigOption {
  ConfigOption {
    category: Some("foo".into()),
    current: "bar".into(),
    id: "baz".into(),
    name: "qux".into(),
    values: vec![ConfigValue {
      name: "foo".into(),
      value: "bar".into(),
    }],
  }
}

fn detail(kind: ToolKind) -> ToolDetail {
  ToolDetail {
    content: vec![
      ToolContent::Diff {
        new: "foo".into(),
        old: Some("bar".into()),
        path: "/baz".into(),
      },
      ToolContent::Terminal { id: "foo".into() },
      ToolContent::Text { text: "foo".into() },
    ],
    input: Some("foo".into()),
    kind,
    locations: vec!["/foo".into()],
  }
}

pub(crate) fn events() -> Vec<Event> {
  let mut events = vec![
    Event::ApprovalExpired {
      id: id(),
      reason: "foo".into(),
    },
    Event::ApprovalRequested {
      id: id(),
      input: true,
      options: [
        ApprovalOptionKind::AllowAlways,
        ApprovalOptionKind::AllowOnce,
        ApprovalOptionKind::Other,
        ApprovalOptionKind::RejectAlways,
        ApprovalOptionKind::RejectOnce,
      ]
      .into_iter()
      .map(|kind| ApprovalOption {
        id: "foo".into(),
        kind,
        name: "bar".into(),
      })
      .collect(),
      session: id(),
      title: "foo".into(),
    },
  ];

  events.extend(
    [
      ApprovalResponse::Answered { text: "foo".into() },
      ApprovalResponse::Declined,
      ApprovalResponse::Selected {
        option: "foo".into(),
      },
    ]
    .map(|response| Event::ApprovalResolved { id: id(), response }),
  );

  events.extend(
    [
      ProbeStatus::Error,
      ProbeStatus::Ready,
      ProbeStatus::Unauthenticated,
    ]
    .map(|status| Event::HarnessProbed {
      harness: "foo".parse().unwrap(),
      probe: Probe {
        auth: vec![AuthMethod {
          description: Some("foo".into()),
          id: "bar".into(),
          name: "baz".into(),
        }],
        message: Some("foo".into()),
        options: vec![config_option()],
        status,
        version: Some("bar".into()),
      },
    }),
  );

  events.extend(
    [
      (ToolKind::Delete, ToolCallStatus::Completed),
      (ToolKind::Edit, ToolCallStatus::Failed),
      (ToolKind::Execute, ToolCallStatus::InProgress),
      (ToolKind::Fetch, ToolCallStatus::Pending),
      (ToolKind::Move, ToolCallStatus::Completed),
      (ToolKind::Other, ToolCallStatus::Completed),
      (ToolKind::Read, ToolCallStatus::Completed),
      (ToolKind::Search, ToolCallStatus::Completed),
      (ToolKind::Think, ToolCallStatus::Completed),
    ]
    .map(|(kind, status)| Event::ItemUpdated {
      index: 1,
      item: Item::ToolCall {
        detail: detail(kind),
        id: "foo".into(),
        status,
        title: "bar".into(),
      },
      run: id(),
    }),
  );

  events.extend([
    Event::ProjectCreated {
      id: id(),
      name: "foo".into(),
      root: "/bar".into(),
    },
    Event::RunCancelled { id: id() },
    Event::RunCheckpointed {
      checkpoint: "foo".into(),
      id: id(),
    },
  ]);

  events.extend(
    [
      StopReason::Cancelled,
      StopReason::EndTurn,
      StopReason::MaxTokens,
      StopReason::MaxTurnRequests,
      StopReason::Other,
      StopReason::Refusal,
    ]
    .map(|stop_reason| Event::RunCompleted {
      id: id(),
      stop_reason,
      transcript: transcript(),
    }),
  );

  events.push(Event::RunFailed {
    id: id(),
    message: "foo".into(),
    transcript: transcript(),
  });

  events.extend(
    [
      Origin::Agent { thread: id() },
      Origin::Task { task: id() },
      Origin::User,
    ]
    .map(|origin| Event::RunQueued {
      attachments: vec!["/foo".parse::<Attachment>().unwrap()],
      id: id(),
      origin,
      prompt: "bar".into(),
      thread: id(),
    }),
  );

  events.extend([
    Event::RunStarted {
      id: id(),
      prompt: "foo".into(),
      session: id(),
    },
    Event::ScratchCreated {
      id: id(),
      root: "/foo".into(),
    },
    Event::SessionCommands {
      commands: vec![SlashCommand {
        description: "foo".into(),
        hint: Some("bar".into()),
        name: "baz".into(),
      }],
      id: id(),
    },
    Event::SessionConfigured {
      id: id(),
      options: vec![config_option()],
    },
    Event::SessionEnded { id: id() },
    Event::SessionStarted {
      harness: "foo".parse().unwrap(),
      id: id(),
      native: Some("bar".into()),
      thread: id(),
    },
    Event::TaskAcknowledged { id: id() },
    Event::TaskCreated {
      child: id(),
      id: id(),
      parent: id(),
      parent_run: Some(id()),
      run: id(),
      title: "foo".into(),
    },
  ]);

  events.extend(
    [
      TaskState::Cancelled,
      TaskState::Completed {
        result: "foo".into(),
      },
      TaskState::Failed {
        message: "foo".into(),
      },
      TaskState::Running,
    ]
    .map(|state| Event::TaskEnded {
      id: id(),
      state,
      wake: Some(id()),
    }),
  );

  events.extend([
    Event::ThreadClosed { id: id() },
    Event::ThreadConfigured {
      id: id(),
      option: "foo".into(),
      value: "bar".into(),
    },
    Event::ThreadCreated {
      id: id(),
      parent: Some(id()),
      pending: true,
      project: id(),
      title: "foo".into(),
      worktree: "/bar".into(),
    },
    Event::ThreadPinned { id: id() },
    Event::ThreadRenamed {
      id: id(),
      title: "foo".into(),
    },
    Event::ThreadRewound {
      run: id(),
      thread: id(),
    },
    Event::ThreadUnpinned { id: id() },
    Event::ThreadViewed {
      run: id(),
      thread: id(),
    },
    Event::WorktreeAdded {
      base: Some("foo".into()),
      branch: Some("bar".into()),
      remote: Some("baz".into()),
      thread: id(),
    },
    Event::WorktreeChanged {
      files: vec![FileChange {
        additions: 1,
        deletions: 2,
        path: "foo".into(),
      }],
      thread: id(),
      uncommitted: true,
    },
    Event::WorktreeCommitFailed {
      commit: Some("foo".into()),
      message: "bar".into(),
      thread: id(),
    },
    Event::WorktreeCommitted {
      commit: "foo".into(),
      pushed: true,
      thread: id(),
    },
    Event::WorktreeCommitting {
      message: "foo".into(),
      push: true,
      thread: id(),
    },
    Event::WorktreeFailed {
      message: "foo".into(),
      thread: id(),
    },
    Event::WorktreeSetup {
      command: "foo".into(),
      thread: id(),
    },
  ]);

  events
}

fn id<T>() -> T
where
  T: FromStr,
  T::Err: Debug,
{
  "00000000-0000-0000-0000-000000000000".parse().unwrap()
}

fn transcript() -> Transcript {
  Transcript::from(vec![
    Item::Message { text: "foo".into() },
    Item::Plan {
      entries: [
        PlanStatus::Completed,
        PlanStatus::InProgress,
        PlanStatus::Pending,
      ]
      .into_iter()
      .map(|status| PlanEntry {
        content: "foo".into(),
        status,
      })
      .collect(),
    },
    Item::Thought { text: "foo".into() },
    Item::ToolCall {
      detail: detail(ToolKind::Edit),
      id: "foo".into(),
      status: ToolCallStatus::Completed,
      title: "bar".into(),
    },
  ])
}
