use super::*;

const DAYS: u64 = 8;

const MODES: [(&str, &str, &str); 3] = [
  ("inherit", "Inherit", "Use the rules for all projects."),
  (
    "off",
    "Off",
    "Keep this project's worktrees until you delete them manually.",
  ),
  ("custom", "Custom", "Use these rules for this project."),
];

fn commit(s: &mut State, scope: mikage_protocol::Scope) {
  let Some(edit) = s.cleanup_days.take(&scope) else {
    return;
  };

  let value = SettingKey::DeleteInactive.value(edit.text.trim());

  let current = s
    .model
    .settings()
    .worktree_rules(scope)
    .inactive
    .map(SettingValue::Integer);

  if current.as_ref() != Some(&value)
    && SettingKey::DeleteInactive.definition().kind.accepts(&value)
  {
    set(s, scope, SettingKey::DeleteInactive, Some(value));
  }
}

fn days(
  s: &State,
  theme: &Theme,
  scope: mikage_protocol::Scope,
  days: Option<u64>,
) -> El {
  let p = theme.palette;

  let toggle = switch::switch(
    theme,
    "delete-inactive".into(),
    days.is_some(),
    SettingKey::DeleteInactive.definition().label,
  )
  .on_press(move |s: &mut State| {
    s.cleanup_days.clear();
    set(
      s,
      scope,
      SettingKey::DeleteInactive,
      days.is_none().then_some(SettingValue::Integer(DAYS)),
    );
  });

  let Some(days) = days else {
    return row()
      .gap(space::SPACE_3)
      .center_y()
      .child(text("Off").font(typography::UI).color(p.ink_tertiary))
      .child(toggle);
  };

  let edit = s
    .cleanup_days
    .get(&scope)
    .cloned()
    .unwrap_or_else(|| TextEdit::new(days.to_string()));

  row()
    .gap(space::SPACE_3)
    .center_y()
    .child(
      field::field(theme)
        .w(88.0)
        .gap(space::SPACE_1_5)
        .on_focus_within_change(
          move |s: &mut State, focused: bool, _: &mut Tx| {
            if !focused {
              commit(s, scope);
            }
          },
        )
        .child(
          text_input(&edit, typography::UI)
            .single_line()
            .key("delete-inactive-days")
            .label("Days")
            .color(p.ink)
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .on_edit(move |s: &mut State| {
              s.cleanup_days
                .entry(scope, || TextEdit::new(days.to_string()))
            })
            .on_submit(move |s: &mut State, _: &mut Tx| commit(s, scope)),
        )
        .child(text("days").font(typography::UI).color(p.ink_tertiary)),
    )
    .child(toggle)
}

fn now(s: &State, theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let settings = s.model.settings();

  let on = settings.rules(None).is_some()
    || s
      .model
      .projects()
      .keys()
      .any(|project| settings.rules(Some(*project)).is_some());

  let last = s.model.cleanup();

  let running = last.is_some_and(|cleanup| !cleanup.done());

  let button = Button::new(
    "cleanup-now",
    if running { "Deleting…" } else { "Delete now" },
  )
  .variant(ButtonVariant::Outline)
  .build(theme);

  let button = if on && !running {
    button.on_press(|s: &mut State| {
      s.run(Command::Cleanup);
    })
  } else {
    button.opacity(0.4)
  };

  let status = match last.filter(|cleanup| cleanup.done()) {
    Some(cleanup) => format!(
      "Last run {}. {} recovered.",
      cleanup
        .id
        .unix_ms()
        .map_or_else(String::new, |at| Stamp::new(at, now).to_string()),
      cleanup.bytes(),
    ),
    None => "Cleanup hasn't run yet.".into(),
  };

  let summary = last.filter(|cleanup| cleanup.done()).map(|cleanup| {
    text(cleanup.summary())
      .key("cleanup-summary")
      .font(typography::UI)
      .color(p.ink_secondary)
  });

  settings::group(
    theme,
    [
      settings::setting(
        theme,
        "Delete now",
        if on {
          "Run every cleanup rule that is on."
        } else {
          "Turn on a cleanup rule to use this."
        },
        button,
      ),
      settings::setting(theme, "Last run", &status, row().children(summary)),
    ],
  )
}

fn set(
  s: &mut State,
  scope: mikage_protocol::Scope,
  key: SettingKey,
  value: Option<SettingValue>,
) {
  s.configure_settings(vec![mikage_protocol::Change { key, scope, value }]);
}

pub(crate) fn toggle(
  theme: &Theme,
  scope: mikage_protocol::Scope,
  key: SettingKey,
  on: bool,
) -> El {
  let definition = key.definition();

  settings::setting(
    theme,
    definition.label,
    definition.description,
    switch::switch(theme, definition.key.into(), on, definition.label)
      .on_press(move |s: &mut State| {
        set(s, scope, key.clone(), Some(SettingValue::Bool(!on)));
      }),
  )
}

pub(crate) fn worktrees(s: &State, theme: &Theme, now: i64) -> El {
  let project = s.settings_project;

  let settings = s.model.settings();

  let layer = mikage_protocol::Scope::from(project);

  let mode = project.map(|project| {
    settings
      .get(
        mikage_protocol::Scope::Project(project),
        &SettingKey::Cleanup,
      )
      .and_then(SettingValue::text)
      .unwrap_or("inherit")
  });

  let modes = mode.map(|mode| {
    let (_, title, description) = MODES
      .into_iter()
      .find(|(id, ..)| *id == mode)
      .unwrap_or(MODES[0]);

    settings::setting(
      theme,
      SettingKey::Cleanup.definition().label,
      description,
      threads::select(
        theme,
        "worktree-cleanup",
        title,
        None,
        MODES
          .into_iter()
          .map(|(id, title, _)| (id.into(), title.into(), id == mode))
          .collect(),
        move |s: &mut State, picked| {
          set(
            s,
            layer,
            SettingKey::Cleanup,
            picked
              .filter(|picked| picked != "inherit")
              .map(SettingValue::from),
          );
        },
      ),
    )
  });

  let shown = mode.is_none_or(|mode| mode == "custom");

  let rules = settings.worktree_rules(layer);

  let keep = settings::setting(
    theme,
    SettingKey::Keep.definition().label,
    rules.keep.description(),
    threads::select(
      theme,
      "worktree-keep",
      rules.keep.name(),
      None,
      Keep::ALL
        .into_iter()
        .map(|keep| (keep.to_string(), keep.name().into(), keep == rules.keep))
        .collect(),
      move |s: &mut State, picked| {
        set(s, layer, SettingKey::Keep, picked.map(SettingValue::from));
      },
    ),
  );

  let inactive = SettingKey::DeleteInactive.definition();

  let rows = shown.then(|| {
    [
      toggle(theme, layer, SettingKey::DeleteMerged, rules.merged),
      settings::setting(
        theme,
        inactive.label,
        inactive.description,
        days(s, theme, layer, rules.inactive),
      ),
      toggle(theme, layer, SettingKey::DeleteUnchanged, rules.unchanged),
      keep,
    ]
  });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(settings::heading(theme, Pane::Worktrees.setting()))
    .child(settings::group(
      theme,
      [settings::setting(
        theme,
        "Applies to",
        "Set rules for all projects, or choose them for one.",
        threads::scope(s, theme, "worktrees-scope"),
      )]
      .into_iter()
      .chain(modes)
      .chain(rows.into_iter().flatten()),
    ))
    .child(settings::heading(theme, "Cleanup now").pt(space::SPACE_4))
    .child(self::now(s, theme, now))
}
