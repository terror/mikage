use super::*;

const SECRETS_REFUSED: &str = "failed to access secrets at \
                               `/Users/someone/mikage/secrets.json`: \
                               Permission denied (os error 13)";

pub(crate) fn about(s: &mut State) {
  demo(s);

  s.releases = Some(Arc::new(Canned(Some(s.version.next()))));

  s.folders = Some(Folders {
    config: "/config".into(),
    data: "/data".into(),
  });

  s.overlays.open(Modal::Settings(Pane::About));
}

pub(crate) fn about_command(s: &mut State) {
  about(s);

  s.install = Install::Homebrew;

  s.preferences.latest_release = Some(s.version.next());
}

pub(super) fn about_downloading(s: &mut State) {
  upgrade(s, |version| {
    Some(Updates::Downloading {
      percent: Some(42),
      version,
    })
  });
}

pub(crate) fn about_failed(s: &mut State) {
  about(s);

  s.releases = Some(Arc::new(Canned(None)));

  s.updates = Updates::Failed;
}

pub(super) fn about_ready(s: &mut State) {
  upgrade(s, |version| Some(Updates::Ready(version)));
}

pub(super) fn about_refused(s: &mut State) {
  upgrade(s, |_| {
    Some(Updates::Refused(
      "Move mikage to Applications so it can update itself.".into(),
    ))
  });
}

pub(super) fn about_restart(s: &mut State) {
  about_ready(s);

  s.overlays.dialog = Some(Dialog::Confirm(Confirm::Restart));
}

pub(super) fn about_update(s: &mut State) {
  upgrade(s, |_| None);
}

pub(crate) fn archive(s: &mut State) {
  triage(s);
  s.overlays.open(Modal::Settings(Pane::Archive));
}

pub(crate) fn keybindings(s: &mut State) {
  demo(s);
  s.overlays.open(Modal::Settings(Pane::Keybindings));
}

pub(crate) fn mcp_server_add(s: &mut State) {
  mcp_servers(s);

  s.add_mcp_server(&mut Tx::default());

  let form = s.overlays.form_mut::<McpForm>().unwrap();

  form.name = TextEdit::new("github");

  form.instance.program = TextEdit::new("npx");

  form.instance.args = ["-y", "@modelcontextprotocol/server-github"]
    .map(TextEdit::new)
    .into();

  form.instance.variables = vec![Variable {
    hidden: SecretInput::new("foo"),
    ..Variable::stored("GITHUB_TOKEN")
  }];
}

pub(crate) fn mcp_server_edit(s: &mut State) {
  mcp_servers(s);

  s.edit_mcp_server(&"docs".parse().unwrap(), &mut Tx::default());
}

pub(crate) fn mcp_server_refused(s: &mut State) {
  mcp_server_add(s);

  s.overlays.form_mut::<McpForm>().unwrap().instance.phase = FormPhase::Refused(
    "setting `mcp.github.command` cannot be set while `mcp.github.url` is: \
     an MCP server has a command or a URL, not both"
      .into(),
  );
}

pub(crate) fn mcp_servers(s: &mut State) {
  demo(s);

  for (key, value) in [
    (
      "mcp.docs.url",
      SettingValue::from("https://docs.foo.test/mcp"),
    ),
    ("mcp.docs.header.Authorization", SettingValue::Bool(true)),
    ("mcp.files.command", "npx".into()),
    (
      "mcp.files.args",
      vec![
        "-y".to_owned(),
        "@modelcontextprotocol/server-filesystem".to_owned(),
        ".".to_owned(),
      ]
      .into(),
    ),
    ("mcp.postgres.command", "uvx".into()),
    ("mcp.postgres.args", vec!["postgres-mcp".to_owned()].into()),
    ("mcp.postgres.secret.DATABASE_URL", SettingValue::Bool(true)),
    ("mcp.postgres.enabled", SettingValue::Bool(false)),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key: key.parse().unwrap(),
        scope: mikage_protocol::Scope::Global,
        value: Some(value),
      },
    );
  }

  s.overlays.open(Modal::Settings(Pane::Tools));
}

pub(crate) fn mcp_servers_empty(s: &mut State) {
  demo(s);

  s.overlays.open(Modal::Settings(Pane::Tools));
}

pub(super) fn probe(
  s: &mut State,
  harness: &str,
  status: ProbeStatus,
  version: Option<&str>,
  account: Option<&str>,
  support: Option<Support>,
  message: Option<&str>,
) {
  apply(
    s,
    &Event::HarnessProbed {
      harness: harness.parse().unwrap(),
      probe: Probe {
        account: account.map(Into::into),
        auth: vec![
          AuthMethod {
            description: Some("Opens your browser".into()),
            id: "browser".into(),
            kind: AuthKind::Agent,
            name: "Sign in".into(),
          },
          AuthMethod {
            description: None,
            id: "login".into(),
            kind: AuthKind::Terminal {
              command: format!("{harness} login"),
            },
            name: "Log in".into(),
          },
        ],
        message: message.map(Into::into),
        options: demo::script::options(&harness.parse().unwrap()),
        status,
        support,
        version: version.map(Into::into),
      },
    },
  );
}

pub(super) fn probed(s: &mut State) {
  for harness in ["claude-code", "codex"] {
    let harness = harness.parse::<HarnessName>().unwrap();

    apply(
      s,
      &Event::HarnessProbed {
        probe: Probe {
          options: demo::script::options(&harness),
          ..Probe::new(ProbeStatus::Ready)
        },
        harness,
      },
    );
  }
}

pub(super) fn probes(s: &mut State) {
  for (harness, status, version, account, support, message) in [
    (
      "antigravity",
      ProbeStatus::Ready,
      Some("1.4.0"),
      None,
      Some(Support::Broken),
      None,
    ),
    (
      "claude-code",
      ProbeStatus::Ready,
      Some("0.31.4"),
      Some("Claude Max"),
      None,
      None,
    ),
    (
      "codex",
      ProbeStatus::Unauthenticated,
      Some("0.14.0"),
      None,
      None,
      None,
    ),
    ("cursor", ProbeStatus::Disabled, None, None, None, None),
    (
      "fx",
      ProbeStatus::Error,
      None,
      None,
      None,
      Some("`fx` did not start within 120 seconds"),
    ),
    (
      "kiro",
      ProbeStatus::Warning,
      Some("2.28.1"),
      None,
      Some(Support::Supported),
      Some("agent returned error for `session/new`: model unavailable"),
    ),
    (
      "opencode",
      ProbeStatus::Checking,
      Some("1.16.2"),
      None,
      None,
      None,
    ),
    (
      "pi",
      ProbeStatus::Missing,
      None,
      None,
      None,
      Some("failed to spawn pi `pi`: No such file or directory (os error 2)"),
    ),
  ] {
    probe(s, harness, status, version, account, support, message);
  }
}

pub(crate) fn provider_add(s: &mut State) {
  providers(s);

  s.add_provider(&mut Tx::default());
}

pub(crate) fn provider_add_refused(s: &mut State) {
  provider_add(s);

  s.add_next();

  s.add_next();

  let instance = &mut s.overlays.form_mut::<AddProvider>().unwrap().instance;

  instance.variables = vec![Variable {
    hidden: SecretInput::new("foo"),
    ..Variable::stored("ANTHROPIC_API_KEY")
  }];

  instance.phase = FormPhase::Refused(SECRETS_REFUSED.into());
}

pub(crate) fn provider_edit(s: &mut State) {
  providers(s);

  let harness = "claude-code".parse::<HarnessName>().unwrap();

  for (key, value) in [
    (
      "harness.claude-code.args",
      SettingValue::from(vec!["--verbose".to_owned()]),
    ),
    (
      "harness.claude-code.env.ANTHROPIC_BASE_URL",
      "https://foo.test".into(),
    ),
    (
      "harness.claude-code.favorites",
      vec!["sonnet".to_owned()].into(),
    ),
    (
      "harness.claude-code.hidden",
      vec!["haiku".to_owned()].into(),
    ),
    (
      "harness.claude-code.secret.ANTHROPIC_API_KEY",
      SettingValue::Bool(true),
    ),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key: key.parse().unwrap(),
        scope: mikage_protocol::Scope::Global,
        value: Some(value),
      },
    );
  }

  s.list_harnesses();

  s.provider_settings.select(harness.clone());

  s.edit_instance(&harness).program = TextEdit::new("/opt/claude/bin/claude");
}

pub(crate) fn provider_edit_refused(s: &mut State) {
  provider_edit(s);

  s.edit_instance(&"claude-code".parse().unwrap()).phase =
    FormPhase::Refused(SECRETS_REFUSED.into());
}

pub(crate) fn providers(s: &mut State) {
  demo(s);

  probes(s);

  s.checked = Some(unix_ms() - 3 * MINUTE);

  apply(
    s,
    &Event::SettingChanged {
      key: "harness.cursor.enabled".parse().unwrap(),
      scope: mikage_protocol::Scope::Global,
      value: Some(SettingValue::Bool(false)),
    },
  );

  s.list_harnesses();

  s.overlays.open(Modal::Settings(Pane::Providers));
}

pub(crate) fn settings(s: &mut State) {
  demo(s);
  s.overlays.open(Modal::Settings(Pane::Appearance));
}

pub(crate) fn themes(s: &mut State) {
  settings(s);

  s.gallery.insert(Skin::new(
    "my-theme.json",
    "My theme",
    [Look::new(&Seed::new(Tone::Dark, 0x1a14_16ff, 0xe6c3_6aff))],
  ));
}

pub(crate) fn threads(s: &mut State) {
  picker(s);

  s.close_popover();

  let project = s.projects()[0];

  let option = |option: &str| SettingKey::Option {
    harness: "codex".parse().unwrap(),
    option: option.into(),
  };

  for (project, key, value) in [
    (None, SettingKey::Harness, "codex".into()),
    (None, option("model"), "gpt-6.2-sol".into()),
    (Some(project), option("effort"), "max".into()),
    (
      Some(project),
      SettingKey::SettleInactive,
      SettingValue::Integer(14),
    ),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key,
        scope: project.into(),
        value: Some(value),
      },
    );
  }

  s.settings_project = Some(project);

  s.overlays.open(Modal::Settings(Pane::Threads));
}

fn upgrade(s: &mut State, updates: fn(Version) -> Option<Updates>) {
  about(s);

  let updates = updates(s.version.next());

  s.preferences.latest_release = Some(s.version.next());

  s.updater = Some(Box::new(Rehearsal {
    playing: false,
    updates: updates.clone(),
  }));

  s.updates = updates.unwrap_or(Updates::Checked);
}

pub(crate) fn usage(s: &mut State) {
  let demo = populate(s);

  for event in demo::script::history(demo.project, unix_ms()) {
    apply(s, &event);
  }

  s.select(Selection::Thread(demo.main));

  s.overlays.open(Modal::Usage(UsageView {
    limits: Visibility::Hidden,
    ..UsageView::default()
  }));
}

pub(crate) fn usage_empty(s: &mut State) {
  demo(s);

  s.overlays.open(Modal::Usage(UsageView {
    limits: Visibility::Hidden,
    ..UsageView::default()
  }));
}

pub(crate) fn usage_limits(s: &mut State) {
  usage(s);

  s.overlays.open(Modal::Usage(UsageView::default()));
}

pub(crate) fn worktrees(s: &mut State) {
  let mut demo = opened(s);

  for (key, value) in [
    (SettingKey::DeleteMerged, SettingValue::Bool(true)),
    (SettingKey::DeleteInactive, SettingValue::Integer(14)),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key,
        scope: mikage_protocol::Scope::Global,
        value: Some(value),
      },
    );
  }

  let id = CleanupId::generate();

  let threads = [demo.spare(), demo.spare(), demo.spare()];

  apply(
    s,
    &Event::CleanupStarted {
      entries: Vec::new(),
      id,
      threads: threads.to_vec(),
    },
  );

  for (thread, outcome) in threads.into_iter().zip([
    CleanupOutcome::Removed {
      bytes: 1_840_000_000,
    },
    CleanupOutcome::Removed { bytes: 412_000_000 },
    CleanupOutcome::Kept {
      reason: "has local changes".into(),
    },
  ]) {
    apply(
      s,
      &Event::WorktreeCleaned {
        cleanup: id,
        entry: CleanupEntry {
          outcome,
          path: format!("/worktrees/{thread}").into(),
          thread,
        },
      },
    );
  }

  s.overlays.open(Modal::Settings(Pane::Worktrees));
}
