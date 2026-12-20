use super::*;

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

fn card(s: &State, theme: &Theme, harness: &HarnessName) -> El {
  let p = theme.palette;

  let probe = s.model.harnesses().get(harness);

  let title =
    row()
      .gap(space::SPACE_2)
      .center_y()
      .child(text(s.label(harness)).font(TITLE).color(p.ink))
      .children(probe.and_then(|probe| probe.version.as_ref()).map(
        |version| {
          text(format!("v{version}"))
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
        },
      ));

  let message = probe
    .and_then(|probe| probe.message.clone())
    .map(|message| {
      text(message.clone())
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .max_lines(2)
        .w_full()
        .help(message)
    });

  let line = probe.map_or_else(|| "Waiting for the server".to_owned(), status);

  let methods = probe
    .filter(|probe| probe.status == ProbeStatus::Unauthenticated)
    .map_or_else(Vec::new, |probe| probe.auth.clone())
    .into_iter()
    .map(|method| sign_in(s, theme, "provider", harness, method));

  row()
    .key(format!("provider-{harness}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_3)
    .center_y()
    .child(brand::mark(theme, harness, 20.0))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_1)
        .child(title)
        .child(
          text(line)
            .key(format!("provider-{harness}/status"))
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .w_full(),
        )
        .children(message)
        .children(methods),
    )
}

pub(crate) fn providers(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let now = unix_ms();

  let checking = s
    .model
    .harnesses()
    .values()
    .any(|probe| probe.status == ProbeStatus::Checking);

  let checked = if checking {
    "Checking…".to_owned()
  } else {
    s.checked.map_or_else(String::new, |checked| {
      match Elapsed::between(checked, now).ago().as_str() {
        "now" => "Updated just now".to_owned(),
        ago => format!("Updated {ago} ago"),
      }
    })
  };

  let header = row()
    .w_full()
    .gap(space::SPACE_3)
    .center_y()
    .child(settings::heading(theme, Pane::Providers.setting()).grow(1.0))
    .child(
      text(checked)
        .key("providers-checked")
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
    )
    .child(
      Button::new("providers-refresh", "Refresh")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(|s: &mut State| s.probe(None)),
    );

  let empty = s.harnesses.is_empty().then(|| {
    text("No providers configured.")
      .font(typography::UI)
      .color(p.ink_tertiary)
      .px(space::SPACE_4)
  });

  let every = s.model.settings().reprobe();

  let intervals = [(1, "1 min"), (5, "5 min"), (15, "15 min"), (60, "1 hour")]
    .map(|(minutes, label)| {
      settings::choice(
        theme,
        format!("reprobe-{minutes}"),
        label,
        every == Duration::from_mins(minutes),
      )
      .on_press(move |s: &mut State| {
        s.configure_settings(vec![mikage_protocol::Change {
          key: SettingKey::Reprobe,
          scope: mikage_protocol::Scope::Global,
          value: Some(SettingValue::Integer(minutes)),
        }]);
      })
    });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(header)
    .child(settings::group(
      theme,
      [settings::setting(
        theme,
        "Check every",
        "How often the server re-checks each provider in the background.",
        row().gap(space::SPACE_1).children(intervals),
      )],
    ))
    .children(empty)
    .children((!s.harnesses.is_empty()).then(|| {
      settings::group(
        theme,
        s.harnesses.iter().map(|info| card(s, theme, &info.name)),
      )
    }))
}

pub(crate) fn sign_in(
  s: &State,
  theme: &Theme,
  prefix: &str,
  harness: &HarnessName,
  method: AuthMethod,
) -> El {
  let p = theme.palette;

  let key = format!("{prefix}-{harness}/sign-in-{}", method.id);

  let (detail, button) = match method.kind {
    AuthKind::Agent => {
      let harness = harness.clone();

      (
        method.description.unwrap_or_default(),
        Button::new(key, &method.name)
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Outline)
          .build(theme)
          .on_press(move |s: &mut State| {
            s.sign_in(harness.clone(), method.id.clone());
          }),
      )
    }
    AuthKind::Terminal { command } => {
      let label = if s.copied(&key, unix_ms()) {
        "Copied"
      } else {
        "Copy command"
      };

      (
        format!("Run `{command}` in a terminal, then Refresh"),
        Button::new(key.clone(), label)
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Outline)
          .build(theme)
          .on_press(move |s: &mut State, tx: &mut Tx| {
            let now = unix_ms();
            tx.copy(command.clone());
            tx.wake_at_unix(now + State::COPIED);
            s.copied = Some((key.clone(), now));
          }),
      )
    }
  };

  row()
    .w_full()
    .gap(space::SPACE_2)
    .center_y()
    .child(
      text(detail.clone())
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .truncate_fade()
        .help(detail),
    )
    .child(button)
}

pub(crate) fn status(probe: &Probe) -> String {
  let status = match probe.status {
    ProbeStatus::Checking => "Checking provider status".to_owned(),
    ProbeStatus::Disabled => "Disabled for new sessions".to_owned(),
    ProbeStatus::Error => "Failed its startup checks".to_owned(),
    ProbeStatus::Missing => "Not installed".to_owned(),
    ProbeStatus::Ready => probe.account.as_ref().map_or_else(
      || "Ready".to_owned(),
      |account| format!("Authenticated · {account}"),
    ),
    ProbeStatus::Unauthenticated => "Not signed in".to_owned(),
    ProbeStatus::Warning => "Needs attention".to_owned(),
  };

  match probe.support {
    Some(Support::Broken) => format!("{status} · Known broken version"),
    Some(Support::Limited) => format!("{status} · Limited support"),
    Some(Support::Unsupported) => format!("{status} · Unsupported version"),
    Some(Support::Supported) | None => status,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn status() {
    #[track_caller]
    fn case(
      status: ProbeStatus,
      account: Option<&str>,
      support: Option<Support>,
      expected: &str,
    ) {
      assert_eq!(
        super::status(&Probe {
          account: account.map(Into::into),
          auth: Vec::new(),
          message: None,
          options: Vec::new(),
          status,
          support,
          version: None,
        }),
        expected,
      );
    }

    case(
      ProbeStatus::Checking,
      None,
      None,
      "Checking provider status",
    );
    case(
      ProbeStatus::Disabled,
      None,
      None,
      "Disabled for new sessions",
    );
    case(ProbeStatus::Error, None, None, "Failed its startup checks");
    case(ProbeStatus::Missing, None, None, "Not installed");
    case(ProbeStatus::Ready, None, None, "Ready");
    case(
      ProbeStatus::Ready,
      Some("foo"),
      Some(Support::Supported),
      "Authenticated · foo",
    );
    case(ProbeStatus::Unauthenticated, None, None, "Not signed in");
    case(ProbeStatus::Warning, None, None, "Needs attention");
    case(
      ProbeStatus::Ready,
      None,
      Some(Support::Broken),
      "Ready · Known broken version",
    );
    case(
      ProbeStatus::Ready,
      None,
      Some(Support::Limited),
      "Ready · Limited support",
    );
    case(
      ProbeStatus::Ready,
      None,
      Some(Support::Unsupported),
      "Ready · Unsupported version",
    );
  }
}
