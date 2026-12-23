use super::*;

const MODES: [(&str, &str, &str); 3] = [
  ("inherit", "Inherit", "Use the rules for all projects."),
  (
    "off",
    "Off",
    "Keep this project's worktrees until you delete them manually.",
  ),
  ("custom", "Custom", "Use these rules for this project."),
];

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

fn prefix(s: &State, theme: &Theme, project: Option<ProjectId>) -> El {
  let p = theme.palette;

  let settings = s.model.settings();

  let layer = mikage_protocol::Scope::from(project);

  let key = SettingKey::BranchPrefix;

  let definition = key.definition();

  let overridden = settings.get(layer, &key).is_some();

  let current = settings.branch_prefix(project).to_string();

  let edit = s
    .days
    .get(&(layer, key.clone()))
    .filter(|edit| edit.focused)
    .cloned()
    .unwrap_or_else(|| TextEdit::new(current.clone()));

  let hint = if edit.text.is_empty() || edit.text.ends_with('/') {
    "thread-title"
  } else {
    "/thread-title"
  };

  let input = text_input(&edit, typography::UI)
    .single_line()
    .key("branch-prefix")
    .label(definition.label)
    .placeholder("No prefix", p.ink_tertiary)
    .color(p.ink)
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .on_edit({
      let current = current.clone();

      move |s: &mut State| {
        let id = (layer, SettingKey::BranchPrefix);

        if s.days.get(&id).is_some_and(|edit| !edit.focused) {
          s.days.clear();
        }

        s.days.entry(id, || TextEdit::new(current.clone()))
      }
    })
    .on_submit({
      let current = current.clone();

      move |s: &mut State, _: &mut Tx| prefixed(s, layer, &current)
    });

  settings::setting(
    theme,
    definition.label,
    &threads::origin(project, overridden, definition.description),
    row()
      .gap(space::SPACE_3)
      .center_y()
      .children(threads::inherit(theme, project, key, overridden))
      .child(
        field::field(theme)
          .w(220.0)
          .gap(space::SPACE_1_5)
          .on_focus_within_change(
            move |s: &mut State, focused: bool, _: &mut Tx| {
              if !focused {
                prefixed(s, layer, &current);
              }
            },
          )
          .child(input)
          .child(text(hint).font(typography::UI).color(p.ink_tertiary)),
      ),
  )
}

fn prefixed(s: &mut State, scope: mikage_protocol::Scope, current: &str) {
  let key = SettingKey::BranchPrefix;

  let Some(edit) = s.days.get_mut(&(scope, key.clone())) else {
    return;
  };

  let value = key.value(edit.text.trim());

  let accepted = key.definition().kind.accepts(&value);

  let saved = value.text().filter(|_| accepted).unwrap_or(current);

  if edit.text != saved {
    edit.text = saved.into();
    edit.anchor = edit.text.len();
    edit.focus = edit.text.len();
  }

  if saved != current {
    set(s, scope, key, Some(value));
  }
}

pub(crate) fn set(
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
        days::days(s, theme, layer, SettingKey::DeleteInactive, rules.inactive),
      ),
      toggle(theme, layer, SettingKey::DeleteUnchanged, rules.unchanged),
      keep,
    ]
  });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(settings::heading(theme, "Creation"))
    .child(settings::group(
      theme,
      [
        settings::setting(
          theme,
          "Applies to",
          "Set defaults for all projects, or override them for one.",
          threads::scope(s, theme, "worktrees-scope"),
        ),
        threads::flag(
          s,
          theme,
          project,
          SettingKey::StartFromRemote,
          settings.start_from_remote(project),
        ),
      ],
    ))
    .child(settings::heading(theme, "Branches").pt(space::SPACE_4))
    .child(settings::group(theme, [prefix(s, theme, project)]))
    .child(
      settings::heading(theme, Pane::Worktrees.setting()).pt(space::SPACE_4),
    )
    .child(settings::group(
      theme,
      modes.into_iter().chain(rows.into_iter().flatten()),
    ))
    .child(settings::heading(theme, "Cleanup now").pt(space::SPACE_4))
    .child(self::now(s, theme, now))
}
