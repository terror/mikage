use super::*;

pub(crate) const RESET: &str = "reset";

pub(crate) fn flag(
  s: &State,
  theme: &Theme,
  project: Option<ProjectId>,
  key: SettingKey,
  on: bool,
) -> El {
  let layer = mikage_protocol::Scope::from(project);

  let overridden = s.model.settings().get(layer, &key).is_some();

  let definition = key.definition();

  let inherit = inherit(theme, project, key.clone(), overridden);

  settings::setting(
    theme,
    definition.label,
    &origin(project, overridden, definition.description),
    row()
      .gap(space::SPACE_3)
      .center_y()
      .children(inherit)
      .child(
        switch::switch(theme, definition.key.into(), on, definition.label)
          .on_press(move |s: &mut State| {
            worktrees::set(
              s,
              layer,
              key.clone(),
              Some(SettingValue::Bool(!on)),
            );
          }),
      ),
  )
}

pub(crate) fn inherit(
  theme: &Theme,
  project: Option<ProjectId>,
  key: SettingKey,
  overridden: bool,
) -> Option<El> {
  let label = reset(project, overridden && project.is_some())?;

  let layer = mikage_protocol::Scope::from(project);

  let (_, id) = key.definition().key.split_once('.')?;

  Some(
    Button::new(format!("{id}-reset"), label)
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Quiet)
      .build(theme)
      .on_press(move |s: &mut State| {
        s.days.clear();
        s.configure_settings(vec![mikage_protocol::Change {
          key: key.clone(),
          scope: layer,
          value: None,
        }]);
      }),
  )
}

pub(crate) fn origin(
  project: Option<ProjectId>,
  overridden: bool,
  global: &str,
) -> String {
  match (project, overridden) {
    (None, _) => global.into(),
    (Some(_), true) => "Overridden for this project.".into(),
    (Some(_), false) => "Inherited from All projects.".into(),
  }
}

fn reset(project: Option<ProjectId>, overridden: bool) -> Option<&'static str> {
  match (project, overridden) {
    (_, false) => None,
    (None, true) => Some("Use the built-in default"),
    (Some(_), true) => Some("Use All projects"),
  }
}

pub(crate) fn scope(s: &State, theme: &Theme, key: &str) -> El {
  let project = s.settings_project;

  let projects = s
    .projects()
    .into_iter()
    .filter_map(|id| Some((id, s.model.projects().get(&id)?.name.clone())));

  select(
    theme,
    key,
    project
      .and_then(|id| s.model.projects().get(&id))
      .map_or("All projects", |project| project.name.as_str()),
    None,
    [(RESET.into(), "All projects".into(), project.is_none())]
      .into_iter()
      .chain(
        projects.map(|(id, name)| (id.to_string(), name, Some(id) == project)),
      )
      .collect(),
    |s: &mut State, picked| {
      s.settings_project = picked.and_then(|id| id.parse().ok());
    },
  )
}

pub(crate) fn select(
  theme: &Theme,
  key: &str,
  label: &str,
  reset: Option<&'static str>,
  items: Vec<(String, String, bool)>,
  pick: impl Fn(&mut State, Option<String>) + Clone + 'static,
) -> El {
  let p = theme.palette;

  let menu = items.into_iter().fold(
    reset.map_or_else(PopupMenu::new, |title| {
      PopupMenu::new()
        .item(PopupItem::new(RESET, title))
        .separator()
    }),
    |menu, (id, title, checked)| {
      menu.item(PopupItem::new(id, title).checked(checked))
    },
  );

  let anchor = key.to_owned();

  inspector::menu_button(theme, key, label, p.ink, p.fill_hover).on_press(
    move |_: &mut State, tx: &mut Tx| {
      let pick = pick.clone();

      tx.popup_menu(menu.clone(), &anchor, move |s: &mut State, picked, _| {
        match picked {
          Some(RESET) => pick(s, None),
          Some(picked) => pick(s, Some(picked.to_owned())),
          None => {}
        }
      });
    },
  )
}

fn settling(s: &State, theme: &Theme, project: Option<ProjectId>) -> El {
  let settings = s.model.settings();

  let layer = mikage_protocol::Scope::from(project);

  let inactive = SettingKey::SettleInactive.definition();

  let overridden = settings.get(layer, &SettingKey::SettleInactive).is_some();

  let inherit = inherit(theme, project, SettingKey::SettleInactive, overridden);

  settings::setting(
    theme,
    inactive.label,
    &origin(project, overridden, inactive.description),
    row()
      .gap(space::SPACE_3)
      .center_y()
      .children(inherit)
      .child(days::days(
        s,
        theme,
        layer,
        SettingKey::SettleInactive,
        settings.settle_inactive(project),
      )),
  )
}

pub(crate) fn threads(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let project = s.settings_project;

  let settings = s.model.settings();

  let layer = mikage_protocol::Scope::from(project);

  let harness = settings.harness(project);

  let scope = scope(s, theme, "threads-scope");

  let overridden = settings.get(layer, &SettingKey::Harness).is_some();

  let harnesses = select(
    theme,
    "default-harness",
    &s.label(&harness),
    reset(project, overridden),
    s.listed(s.selection)
      .into_iter()
      .map(|name| {
        let label = s.unready(name).map_or_else(
          || s.label(name),
          |probe| format!("{} · {}", s.label(name), providers::status(probe)),
        );

        (name.to_string(), label, *name == harness)
      })
      .collect(),
    move |s: &mut State, picked| {
      s.configure_settings(vec![mikage_protocol::Change {
        key: SettingKey::Harness,
        scope: layer,
        value: picked.map(SettingValue::from),
      }]);
    },
  );

  let config = settings.config(project, &harness);

  let options = s.catalog(&harness).iter().map(|option| {
    let current = option.chosen(&config);

    let key = SettingKey::Option {
      harness: harness.clone(),
      option: option.id.clone(),
    };

    let overridden = settings.get(layer, &key).is_some();

    let global = if config.contains_key(&option.id) {
      "Saved for new threads."
    } else {
      "The agent's own default."
    };

    settings::setting(
      theme,
      &option.name,
      &origin(project, overridden, global),
      select(
        theme,
        &format!("default-option-{}", option.id),
        option.label(current),
        reset(project, overridden),
        option
          .values
          .iter()
          .map(|value| {
            (
              value.value.clone(),
              value.name.clone(),
              value.value == current,
            )
          })
          .collect(),
        move |s: &mut State, picked| {
          s.configure_settings(vec![mikage_protocol::Change {
            key: key.clone(),
            scope: layer,
            value: picked.map(SettingValue::from),
          }]);
        },
      ),
    )
  });

  let empty = s.catalog(&harness).is_empty().then(|| {
    text(format!(
      "{} lists its models once it has been checked.",
      s.label(&harness),
    ))
    .font(typography::UI)
    .color(p.ink_tertiary)
    .px(space::SPACE_4)
  });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(settings::heading(theme, Pane::Threads.setting()))
    .child(settings::group(
      theme,
      [
        settings::setting(
          theme,
          "Applies to",
          "Set defaults for all projects, or override them for one.",
          scope,
        ),
        settings::setting(
          theme,
          "Harness",
          &origin(project, overridden, "New threads start with this harness."),
          harnesses,
        ),
      ]
      .into_iter()
      .chain(options),
    ))
    .children(empty)
    .child(settings::heading(theme, "Settling").pt(space::SPACE_4))
    .child(settings::group(theme, [settling(s, theme, project)]))
    .child(settings::heading(theme, "Text generation").pt(space::SPACE_4))
    .child(settings::group(
      theme,
      [flag(
        s,
        theme,
        project,
        SettingKey::Suggestions,
        settings.suggestions(project),
      )],
    ))
}
