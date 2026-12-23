use {
  super::*,
  mikage_protocol::{
    ApprovalOption, ApprovalOptionKind, AuthKind, AuthMethod, CompactionState,
    ConfigOption, ConfigValue, ContextWindow, Cost, Job, JobKind, PlanEntry,
    PlanStatus, Quota, QuotaMeter, QuotaPool, QuotaState, Reduction, Retry,
    RetryState, Scope, SettingValue, SlashCommand, StopReason, Support, Tokens,
    ToolCallStatus, ToolContent, ToolDetail, ToolKind, Usage,
  },
  mikage_storage::Receipt,
  std::{env, fmt::Debug, fs, num::NonZeroU32, str::FromStr},
};

#[track_caller]
fn assert_covered<T: Serialize + VariantNames>(samples: &[T]) {
  assert_eq!(
    samples
      .iter()
      .map(|sample| {
        serde_json::to_value(sample).unwrap()["type"]
          .as_str()
          .unwrap()
          .to_owned()
      })
      .collect::<BTreeSet<String>>(),
    T::VARIANTS
      .iter()
      .map(|variant| (*variant).to_owned())
      .collect::<BTreeSet<String>>(),
    "every variant needs a sample in `crates/mikage-orchestration/src/formats.rs`",
  );
}

fn config_option() -> ConfigOption {
  ConfigOption {
    category: Some(Category::Unknown("foo".into())),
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

fn diff(expected: &[String], actual: &[String]) -> String {
  let removed = expected
    .iter()
    .filter(|line| !actual.contains(line))
    .map(|line| format!("- {line}"));

  let added = actual
    .iter()
    .filter(|line| !expected.contains(line))
    .map(|line| format!("+ {line}"));

  removed.chain(added).collect::<Vec<String>>().join("\n")
}

fn fixtures() -> Utf8PathBuf {
  Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

#[test]
fn formats() {
  let (events, effects) = samples();

  assert_covered(&events);

  assert_covered(&effects);

  let actual = events
    .iter()
    .map(|event| serde_json::to_string(event).unwrap())
    .chain(
      effects
        .iter()
        .map(|effect| serde_json::to_string(effect).unwrap()),
    )
    .chain(
      responses()
        .iter()
        .map(|response| Receipt::new(id(1), response).response),
    )
    .collect::<Vec<String>>();

  let fixture = fixtures().join(format!("v{}.jsonl", Store::SCHEMA_VERSION));

  if !fixture.exists() && env::var_os("MIKAGE_BLESS").is_some() {
    for stale in fs::read_dir(fixtures()).unwrap() {
      fs::remove_file(stale.unwrap().path()).unwrap();
    }

    fs::write(&fixture, actual.join("\n") + "\n").unwrap();
  }

  assert!(
    fixture.exists(),
    "`{fixture}` does not exist: run `just bless` to write it",
  );

  let expected = fs::read_to_string(&fixture)
    .unwrap()
    .lines()
    .map(str::to_owned)
    .collect::<Vec<String>>();

  assert!(
    actual == expected,
    "stored formats differ from `{fixture}`: add a migration to \
    `crates/mikage-storage/src/migrations.rs`, named for what it adds \
    (`Migration::Additive(\"NAME\")` when only adding variants), then run \
    `just bless`\n{}",
    diff(&expected, &actual),
  );
}

pub(crate) fn id<T>(n: u8) -> T
where
  T: FromStr,
  T::Err: Debug,
{
  format!("00000000-0000-0000-0000-{n:012}").parse().unwrap()
}

fn responses() -> Vec<Response> {
  vec![
    Response::AutomationCreated { automation: id(1) },
    Response::AutomationOpened { thread: id(1) },
    Response::AutomationTriggered {
      run: id(1),
      thread: id(2),
    },
    Response::CloneStarted { clone: id(1) },
    Response::Delegated {
      run: id(1),
      task: id(2),
      thread: id(3),
    },
    Response::Done,
    Response::RunQueued { run: id(1) },
    Response::ThreadCreated { thread: id(1) },
  ]
}

pub(crate) fn samples() -> (Vec<Event>, Vec<Effect>) {
  let project = id::<ProjectId>(1);

  let session = id::<SessionId>(1);

  let thread = id::<ThreadId>(1);

  let child = id::<ThreadId>(2);

  let mut events = [
    (ProbeStatus::Checking, Some(Support::Broken)),
    (ProbeStatus::Disabled, Some(Support::Limited)),
    (ProbeStatus::Error, Some(Support::Supported)),
    (ProbeStatus::Missing, Some(Support::Unsupported)),
    (ProbeStatus::Ready, None),
    (ProbeStatus::Unauthenticated, None),
    (ProbeStatus::Warning, None),
  ]
  .map(|(status, support)| Event::HarnessProbed {
    harness: "foo".parse().unwrap(),
    probe: Probe {
      account: Some("baz".into()),
      auth: [
        AuthKind::Agent,
        AuthKind::Terminal {
          command: "qux".into(),
        },
      ]
      .map(|kind| AuthMethod {
        description: Some("foo".into()),
        id: "bar".into(),
        kind,
        name: "baz".into(),
      })
      .to_vec(),
      message: Some("foo".into()),
      options: vec![config_option()],
      status,
      support,
      version: Some("bar".into()),
    },
  })
  .to_vec();

  events.extend([
    Event::HarnessRemoved {
      harness: "foo".parse().unwrap(),
    },
    Event::ProjectCreated {
      id: project,
      name: "foo".into(),
      root: "/foo".into(),
    },
    Event::ScratchCreated {
      id: id(2),
      root: "/bar".into(),
    },
    Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project,
      title: "foo".into(),
      worktree: "/foo".into(),
    },
    Event::ThreadCreated {
      id: child,
      parent: Some(thread),
      pending: true,
      project,
      title: "bar".into(),
      worktree: "/bar".into(),
    },
    Event::WorktreeSetup {
      command: "foo".into(),
      thread: child,
    },
    Event::WorktreeAdded {
      base: Some("foo".into()),
      branch: Some("bar".into()),
      remote: Some("baz".into()),
      thread: child,
    },
    Event::ThreadCreated {
      id: id(3),
      parent: Some(thread),
      pending: true,
      project,
      title: "baz".into(),
      worktree: "/baz".into(),
    },
    Event::WorktreeFailed {
      message: "foo".into(),
      thread: id(3),
    },
    Event::WorktreeBranched {
      branch: Some("foo".into()),
      remote: Some("bar".into()),
      thread,
    },
    Event::WorktreeChanged {
      files: vec![FileChange {
        additions: 1,
        deletions: 2,
        path: "foo".into(),
      }],
      thread,
      uncommitted: true,
    },
    Event::WorktreeCommitting {
      message: Some("foo".into()),
      publish: Publish::Push,
      thread,
    },
    Event::WorktreeCommitted {
      commit: "foo".into(),
      pushed: true,
      thread,
    },
    Event::PullRequestOpened {
      pull_request: PullRequest {
        number: 1,
        status: None,
        title: "foo".into(),
        url: "bar".into(),
      },
      thread,
    },
    Event::PullRequestChanged {
      status: PullRequestStatus {
        checks: Checks {
          failing: 1,
          passing: 2,
          pending: 3,
        },
        review: Some(ReviewDecision::ChangesRequested),
        state: PullRequestState::Draft,
      },
      thread,
    },
    Event::PullRequestOpened {
      pull_request: PullRequest {
        number: 1,
        status: Some(PullRequestStatus {
          checks: Checks::default(),
          review: None,
          state: PullRequestState::Open,
        }),
        title: "foo".into(),
        url: "bar".into(),
      },
      thread,
    },
    Event::WorktreeCommitting {
      message: None,
      publish: Publish::PullRequest,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Generating,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Committing,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Pushing,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Describing,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Opening,
      thread,
    },
    Event::WorktreeCommitFailed {
      commit: Some("foo".into()),
      message: "bar".into(),
      thread,
    },
    Event::UpstreamChanged {
      thread,
      upstream: Some(Upstream {
        ahead: 1,
        behind: 2,
      }),
    },
    Event::WorktreeSyncing {
      sync: SyncKind::Pull,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Pulling,
      thread,
    },
    Event::WorktreeSynced {
      commit: "foo".into(),
      pushed: true,
      thread,
    },
    Event::UpstreamChanged {
      thread,
      upstream: None,
    },
    Event::SessionStarted {
      capabilities: [
        Capability::AudioPrompts,
        Capability::Configure,
        Capability::EmbeddedContext,
        Capability::ImagePrompts,
        Capability::ListSessions,
        Capability::LoadSession,
        Capability::McpHttp,
        Capability::McpSse,
        Capability::Steer,
      ]
      .into_iter()
      .collect(),
      harness: "foo".parse().unwrap(),
      id: session,
      native: Some("bar".into()),
      since: Some(id(1)),
      thread,
    },
    Event::SessionCommands {
      commands: vec![SlashCommand {
        description: "foo".into(),
        hint: Some("bar".into()),
        name: "baz".into(),
      }],
      id: session,
    },
    Event::SessionConfigured {
      id: session,
      options: vec![config_option()],
    },
  ]);

  events.extend(
    [
      Origin::Agent { thread: child },
      Origin::Task { task: id(1) },
      Origin::User,
    ]
    .into_iter()
    .zip(1..)
    .map(|(origin, n)| Event::RunQueued {
      attachments: vec!["/foo".parse::<Attachment>().unwrap()],
      fresh: false,
      id: id(n),
      origin,
      prompt: "bar".into(),
      steer: false,
      thread,
    }),
  );

  events.extend([
    Event::RunEdited {
      attachments: vec!["/foo".parse().unwrap()],
      id: id(1),
      prompt: "foo".into(),
    },
    Event::RunMoved {
      before: Some(id(2)),
      id: id(1),
    },
    Event::RunSteered { id: id(1) },
    Event::RunCheckpointed {
      checkpoint: "foo".into(),
      id: id(1),
    },
    Event::RunCancelled { id: id(1) },
    Event::RunCancelled { id: id(2) },
    Event::RunCheckpointed {
      checkpoint: "foo".into(),
      id: id(3),
    },
    Event::RunStarted {
      id: id(3),
      prompt: "bar".into(),
      session,
    },
    Event::RunDiffed {
      checkpoint: "bar".into(),
      files: vec![FileChange {
        additions: 1,
        deletions: 2,
        path: "baz".into(),
      }],
      id: id(3),
    },
  ]);

  events.extend((1..=4).map(|n| {
    Event::ApprovalRequested {
      detail: detail(ToolKind::Execute),
      id: id(n),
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
      session,
      title: "foo".into(),
    }
  }));

  events.extend(
    [
      ApprovalResponse::Answered { text: "foo".into() },
      ApprovalResponse::Declined,
      ApprovalResponse::Selected {
        option: "foo".into(),
      },
    ]
    .into_iter()
    .zip(1..)
    .map(|(response, n)| Event::ApprovalResolved {
      id: id(n),
      response,
    }),
  );

  events.push(Event::ApprovalExpired {
    id: id(4),
    reason: "foo".into(),
  });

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
      index: 0,
      item: Item::ToolCall {
        detail: detail(kind),
        id: "foo".into(),
        status,
        title: "bar".into(),
      },
      run: id(3),
    }),
  );

  events.extend(
    [
      CompactionState::Completed { reduction: None },
      CompactionState::Completed {
        reduction: Some(Reduction {
          after: 1,
          before: 2,
        }),
      },
      CompactionState::Failed { message: None },
      CompactionState::Failed {
        message: Some("foo".into()),
      },
      CompactionState::Running,
      CompactionState::Stopped,
    ]
    .map(|state| Event::ItemUpdated {
      index: 0,
      item: Item::Compaction {
        id: "foo".into(),
        state,
      },
      run: id(3),
    }),
  );

  events.extend(
    [
      (None, RetryState::Failed),
      (Some(2), RetryState::Recovered),
      (None, RetryState::Retrying { wait: None }),
      (Some(2), RetryState::Retrying { wait: Some(1) }),
      (None, RetryState::Stopped),
    ]
    .map(|(limit, state)| Event::ItemUpdated {
      index: 0,
      item: Item::Retry(Retry {
        attempt: 1,
        limit,
        reason: "foo".into(),
        state,
      }),
      run: id(3),
    }),
  );

  events.extend([
    Event::RunFailed {
      id: id(3),
      message: "foo".into(),
      transcript: transcript(),
    },
    Event::PromptSuggested {
      prompt: "foo".into(),
      run: id(3),
    },
    Event::StepsSummarized {
      first: 2,
      run: id(3),
      summary: "foo".into(),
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
    .into_iter()
    .zip(4..)
    .flat_map(|(stop_reason, n)| {
      [
        Event::RunStarted {
          id: id(n),
          prompt: "foo".into(),
          session,
        },
        Event::RunCompleted {
          id: id(n),
          stop_reason,
          transcript: transcript(),
        },
      ]
    }),
  );

  events.extend([
    Event::UsageRecorded {
      at: Timestamp::from(1),
      run: id(9),
      usage: Usage {
        context: Some(ContextWindow { size: 2, used: 1 }),
        cost: Some(Cost {
          amount: 0.5,
          currency: "USD".into(),
        }),
        model: Some("foo".into()),
        tokens: Tokens {
          cache_read: 1,
          cache_write: 2,
          input: 3,
          output: 4,
          reasoning: 5,
        },
      },
    },
    Event::UsageRecorded {
      at: Timestamp::from(2),
      run: id(9),
      usage: Usage::default(),
    },
    Event::QuotaUpdated {
      at: Timestamp::from(1),
      quota: Quota {
        pools: [
          Some(QuotaState::Available),
          Some(QuotaState::Exhausted),
          Some(QuotaState::Unavailable),
          None,
        ]
        .into_iter()
        .map(|state| QuotaPool {
          description: Some("foo".into()),
          id: "bar".into(),
          label: Some("baz".into()),
          meters: vec![QuotaMeter {
            id: "qux".into(),
            label: Some("quux".into()),
            remaining: Some(1.5),
            resets: Some(Timestamp::from(2)),
            unit: Some("corge".into()),
            used: Some(2.5),
            window: Some(3),
          }],
          state,
        })
        .collect(),
      },
      session,
    },
    Event::QuotaUpdated {
      at: Timestamp::from(2),
      quota: Quota::default(),
      session,
    },
    Event::ThreadViewed { run: id(9), thread },
    Event::ThreadUnread { id: thread },
    Event::ThreadRewound { run: id(9), thread },
    Event::ThreadForked {
      id: id(3),
      run: id(8),
    },
    Event::SideChatStarted { id: id(3) },
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: id(10),
      origin: Origin::User,
      prompt: "foo".into(),
      steer: true,
      thread: child,
    },
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: true,
      id: id(13),
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread: child,
    },
  ]);

  events.extend((1..=3).map(|n| Event::TaskCreated {
    child,
    id: id(n),
    parent: thread,
    parent_run: Some(id(9)),
    run: id(10),
    title: "foo".into(),
  }));

  events.extend(
    [
      TaskOutcome::Cancelled,
      TaskOutcome::Completed {
        result: "foo".into(),
      },
      TaskOutcome::Failed {
        message: "foo".into(),
      },
    ]
    .into_iter()
    .zip(1..)
    .map(|(state, n)| Event::TaskEnded {
      id: id(n),
      state,
      wake: Some(id(9)),
    }),
  );

  let automation = |schedule| AutomationSpec {
    config: [("foo".into(), "bar".into())].into(),
    harness: "foo".parse().unwrap(),
    project,
    prompt: "bar".into(),
    schedule,
    title: "baz".into(),
  };

  events.extend([
    Event::AutomationCreated {
      id: id(1),
      next: Some(Timestamp::from(0)),
      spec: automation(Schedule::Cron {
        expression: "0 9 * * *".parse().unwrap(),
      }),
      thread: None,
    },
    Event::AutomationCreated {
      id: id(2),
      next: Some(Timestamp::from(0)),
      spec: automation(Schedule::Interval {
        minutes: NonZeroU32::MIN,
      }),
      thread: Some(thread),
    },
    Event::AutomationUpdated {
      id: id(2),
      next: None,
      spec: automation(Schedule::Once {
        at: Timestamp::from(0),
      }),
    },
    Event::AutomationPaused { id: id(2) },
    Event::AutomationResumed {
      id: id(2),
      next: Some(Timestamp::from(0)),
    },
    Event::AutomationSkipped {
      id: id(1),
      next: Some(Timestamp::from(0)),
      reason: "foo".into(),
    },
    Event::AutomationThreaded { id: id(1), thread },
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: id(11),
      origin: Origin::Automation { automation: id(1) },
      prompt: "bar".into(),
      steer: false,
      thread,
    },
    Event::AutomationTriggered {
      id: id(1),
      next: None,
      run: id(11),
      thread,
    },
    Event::SessionJobs {
      id: session,
      jobs: [JobKind::Command, JobKind::Other, JobKind::Subagent]
        .map(|kind| Job {
          id: "foo".into(),
          kind,
          started: Some(Timestamp::from(1)),
          title: "bar".into(),
        })
        .to_vec(),
    },
    Event::RunCancelled { id: id(11) },
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: id(12),
      origin: Origin::Harness,
      prompt: String::new(),
      steer: false,
      thread,
    },
    Event::AutomationDeleted { id: id(2) },
  ]);

  events.extend([
    Event::TaskAcknowledged { id: id(1) },
    Event::QueuePaused { thread },
    Event::QueueResumed { thread },
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: id(13),
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread,
    },
    Event::RunLimited {
      id: id(13),
      message: "foo".into(),
      resets: Some(Timestamp::from(1)),
      transcript: transcript(),
    },
    Event::QueueResuming {
      at: Timestamp::from(1),
      thread,
    },
    Event::QueueResumed { thread },
    Event::ThreadConfigured {
      id: thread,
      option: "foo".into(),
      value: "bar".into(),
    },
    Event::ThreadPinned { id: thread },
    Event::ThreadTitled {
      id: thread,
      title: "foo".into(),
    },
    Event::ThreadRenamed {
      id: thread,
      title: "bar".into(),
    },
    Event::ThreadUnpinned { id: thread },
    Event::ThreadSnoozed {
      id: thread,
      until: Timestamp::from(0),
    },
    Event::ThreadWoke { id: thread },
    Event::SessionEnded { id: session },
    Event::ThreadClosed { id: thread },
    Event::ThreadReopened { id: thread },
    Event::ThreadClosed { id: thread },
    Event::ThreadArchived { id: thread },
    Event::ThreadUnarchived { id: thread },
    Event::ThreadDeleted { id: thread },
    Event::ProjectRemoved { id: project },
  ]);

  events.extend(
    [
      (SettingKey::Harness, "foo"),
      (
        SettingKey::Option {
          harness: "foo".parse().unwrap(),
          option: "bar".into(),
        },
        "baz",
      ),
    ]
    .into_iter()
    .flat_map(|(key, value)| {
      [Scope::Global, Scope::Project(project)]
        .into_iter()
        .flat_map(move |scope| {
          [Some(value.into()), None].map(|value| Event::SettingChanged {
            key: key.clone(),
            scope,
            value,
          })
        })
    }),
  );

  events.extend([Some(SettingValue::Integer(1)), None].map(|value| {
    Event::SettingChanged {
      key: SettingKey::Reprobe,
      scope: Scope::Global,
      value,
    }
  }));

  events.extend(
    [
      (SettingKey::DeleteLogs, SettingValue::Integer(1)),
      (SettingKey::KeepAwake, SettingValue::Bool(false)),
      (SettingKey::Suggestions, SettingValue::Bool(false)),
      (SettingKey::Summaries, SettingValue::Bool(true)),
      (SettingKey::TextHarness, "foo".into()),
      (
        SettingKey::TextModel {
          harness: "foo".parse().unwrap(),
        },
        "bar".into(),
      ),
      (SettingKey::Titles, SettingValue::Bool(false)),
      (
        SettingKey::Args {
          harness: "foo".parse().unwrap(),
        },
        vec!["bar".to_owned()].into(),
      ),
      (
        SettingKey::Base {
          harness: "foo".parse().unwrap(),
        },
        "bar".into(),
      ),
      (
        SettingKey::Enabled {
          harness: "foo".parse().unwrap(),
        },
        SettingValue::Bool(false),
      ),
      (
        SettingKey::Env {
          harness: "foo".parse().unwrap(),
          variable: "BAR".into(),
        },
        "baz".into(),
      ),
      (
        SettingKey::Favorites {
          harness: "foo".parse().unwrap(),
        },
        vec!["bar".to_owned()].into(),
      ),
      (
        SettingKey::Hidden {
          harness: "foo".parse().unwrap(),
        },
        vec!["bar".to_owned()].into(),
      ),
      (
        SettingKey::Label {
          harness: "foo".parse().unwrap(),
        },
        "bar".into(),
      ),
      (
        SettingKey::McpArgs {
          server: "foo".parse().unwrap(),
        },
        vec!["bar".to_owned()].into(),
      ),
      (
        SettingKey::McpCommand {
          server: "foo".parse().unwrap(),
        },
        "bar".into(),
      ),
      (
        SettingKey::McpEnabled {
          server: "foo".parse().unwrap(),
        },
        SettingValue::Bool(false),
      ),
      (
        SettingKey::McpEnv {
          server: "foo".parse().unwrap(),
          variable: "BAR".into(),
        },
        "baz".into(),
      ),
      (
        SettingKey::McpHeader {
          header: "Bar".into(),
          server: "bar".parse().unwrap(),
        },
        SettingValue::Bool(true),
      ),
      (
        SettingKey::McpSecret {
          server: "foo".parse().unwrap(),
          variable: "BAZ".into(),
        },
        SettingValue::Bool(true),
      ),
      (
        SettingKey::McpUrl {
          server: "bar".parse().unwrap(),
        },
        "https://bar".into(),
      ),
      (
        SettingKey::Program {
          harness: "foo".parse().unwrap(),
        },
        "bar".into(),
      ),
      (
        SettingKey::Secret {
          harness: "foo".parse().unwrap(),
          variable: "BAR".into(),
        },
        SettingValue::Bool(true),
      ),
    ]
    .map(|(key, value)| Event::SettingChanged {
      key,
      scope: Scope::Global,
      value: Some(value),
    }),
  );

  events.extend(
    [
      (
        Scope::Project(project),
        SettingKey::Cleanup,
        "custom".into(),
      ),
      (
        Scope::Global,
        SettingKey::DeleteInactive,
        SettingValue::Integer(8),
      ),
      (
        Scope::Global,
        SettingKey::DeleteMerged,
        SettingValue::Bool(true),
      ),
      (
        Scope::Global,
        SettingKey::DeleteUnchanged,
        SettingValue::Bool(true),
      ),
      (Scope::Global, SettingKey::Keep, "any".into()),
      (Scope::Global, SettingKey::BranchPrefix, "foo".into()),
      (Scope::Global, SettingKey::SettleInactive, "off".into()),
      (
        Scope::Global,
        SettingKey::StartFromRemote,
        SettingValue::Bool(false),
      ),
    ]
    .map(|(scope, key, value)| Event::SettingChanged {
      key,
      scope,
      value: Some(value),
    }),
  );

  events.extend([
    Event::CleanupStarted {
      entries: [
        CleanupOutcome::Failed {
          message: "foo".into(),
        },
        CleanupOutcome::Kept {
          reason: "bar".into(),
        },
      ]
      .map(|outcome| CleanupEntry {
        outcome,
        path: "/foo".into(),
        thread,
      })
      .into(),
      id: id(1),
      threads: vec![thread],
    },
    Event::WorktreeCleaned {
      cleanup: id(1),
      entry: CleanupEntry {
        outcome: CleanupOutcome::Removed { bytes: 1 },
        path: "/foo".into(),
        thread,
      },
    },
  ]);

  events.extend([
    Event::CloneStarted {
      id: id(1),
      root: "/foo".into(),
      url: "https://bar/baz".parse().unwrap(),
    },
    Event::CloneProgressed {
      id: id(1),
      percent: Some(5),
      stage: CloneStage::Receiving,
    },
    Event::CloneFailed {
      id: id(1),
      message: "foo".into(),
    },
    Event::CloneCancelled { id: id(1) },
    Event::CloneStarted {
      id: id(2),
      root: "/foo".into(),
      url: "https://bar/baz".parse().unwrap(),
    },
    Event::CloneFinished { id: id(2), project },
  ]);

  events.extend([
    Event::ThreadCreated {
      id: id(20),
      parent: None,
      pending: true,
      project,
      title: "foo".into(),
      worktree: "/qux".into(),
    },
    Event::WorktreeRequested {
      request: WorktreeRequest {
        base: Some("foo".into()),
        checkpoint: Some("bar".into()),
        fetch: Some("baz".into()),
      },
      thread: id(20),
    },
    Event::WorktreeProgressed {
      stage: WorktreeStage::Fetching,
      thread: id(20),
    },
    Event::WorktreeProgressed {
      stage: WorktreeStage::CheckingOut,
      thread: id(20),
    },
    Event::WorktreePlanned {
      commands: vec!["foo".into()],
      thread: id(20),
    },
    Event::WorktreeCancelled { thread: id(20) },
    Event::WorktreeRetried { thread: id(20) },
  ]);

  let effects = vec![
    Effect::AddWorktree {
      request: WorktreeRequest {
        base: Some("foo".into()),
        ..WorktreeRequest::default()
      },
      thread,
    },
    Effect::AddWorktree {
      request: WorktreeRequest {
        base: Some("foo".into()),
        checkpoint: Some("bar".into()),
        fetch: None,
      },
      thread,
    },
    Effect::AddWorktree {
      request: WorktreeRequest {
        fetch: Some("foo".into()),
        ..WorktreeRequest::default()
      },
      thread,
    },
    Effect::CleanWorktree {
      cleanup: id(1),
      path: "/foo".into(),
      thread,
    },
    Effect::Clone { clone: id(1) },
    Effect::CloseThread { thread },
    Effect::Commit {
      branch: Some("bar".into()),
      files: Some(vec!["baz".into()]),
      message: Some("foo".into()),
      publish: Publish::Push,
      thread,
    },
    Effect::Commit {
      branch: None,
      files: None,
      message: None,
      publish: Publish::PullRequest,
      thread,
    },
    Effect::DeleteWorktree {
      root: "/foo".into(),
      thread,
      worktree: "/bar".into(),
    },
    Effect::RemoveWorktree { thread },
    Effect::Rewind {
      checkpoint: Some("foo".into()),
      thread,
    },
    Effect::StartTurn {
      harness: "foo".parse().unwrap(),
      run: id(1),
      thread,
    },
    Effect::Suggest { run: id(1), thread },
    Effect::Summarize { run: id(1), thread },
    Effect::Sync {
      branch: Some("foo".into()),
      sync: SyncKind::Push,
      thread,
    },
    Effect::Sync {
      branch: None,
      sync: SyncKind::Pull,
      thread,
    },
    Effect::Title {
      harness: "foo".parse().unwrap(),
      run: id(1),
      thread,
    },
  ];

  (events, effects)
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
