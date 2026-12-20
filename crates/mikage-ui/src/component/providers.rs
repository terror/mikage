use super::*;

const LIST: f32 = 300.0;

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

fn add(theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("providers-add")
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_3)
    .center_y()
    .hover_fill(p.fill_hover)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label("Add provider")
    .child(
      el()
        .size(20.0, 20.0)
        .center()
        .child(icon(&glyph::PLUS, 16.0).color(p.ink_secondary)),
    )
    .child(text("Add provider").font(TITLE).color(p.ink_secondary))
    .on_press(|s: &mut State| s.add_provider())
}

fn card(s: &State, theme: &Theme, info: &HarnessInfo, selected: bool) -> El {
  let p = theme.palette;

  let harness = &info.name;

  let probe = s.model.harnesses().get(harness);

  let title =
    row()
      .gap(space::SPACE_2)
      .center_y()
      .child(text(info.label.clone()).font(TITLE).color(p.ink))
      .children(probe.and_then(|probe| probe.version.as_ref()).map(
        |version| {
          text(format!("v{version}"))
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
        },
      ));

  let line = probe.map_or_else(|| "Waiting for the server".to_owned(), status);

  let toggle = {
    let harness = harness.clone();

    switch::switch(
      theme,
      format!("provider-{harness}/enabled"),
      info.enabled,
      if info.enabled { "Turn off" } else { "Turn on" },
    )
    .on_press(move |s: &mut State| s.toggle_enabled(&harness))
  };

  let select = harness.clone();

  row()
    .key(format!("provider-{harness}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_3)
    .center_y()
    .fill(if selected {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(if selected {
      p.fill_selected
    } else {
      p.fill_hover
    })
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .on_press(move |s: &mut State| s.select_provider(select.clone()))
    .child(brand::mark(
      theme,
      info.base.as_ref().unwrap_or(harness),
      20.0,
    ))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_1)
        .child(title)
        .child(
          text(line.clone())
            .key(format!("provider-{harness}/status"))
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .w_full()
            .truncate_fade()
            .help(line),
        ),
    )
    .child(toggle)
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

  let every = s.model.settings().reprobe();

  let selected = s.selected_provider();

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
    .child(
      row()
        .w_full()
        .gap(space::SPACE_3)
        .items_start()
        .child(
          settings::group(
            theme,
            s.harnesses
              .iter()
              .map(|info| card(s, theme, info, Some(info) == selected))
              .chain([add(theme)]),
          )
          .w(LIST)
          .clip_rounded(radius::LG),
        )
        .children(selected.map(|info| {
          col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .child(provider::card(s, theme, info))
        })),
    )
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
