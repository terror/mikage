use super::*;

const HEADING: TextStyle = TextStyle::new(16.0, 600.0).lh(28.0);

const LABEL: f32 = 200.0;

const NAV: f32 = 240.0;

fn appearance(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let [light, dark] = Tone::ALL.map(|tone| &s.look(tone).palette);

  let card = |appearance: Appearance| {
    let chosen = s.preferences.appearance == appearance;

    let preview = match appearance {
      Appearance::Dark => preview(dark),
      Appearance::Light => preview(light),
      Appearance::System => row()
        .w_full()
        .h_full()
        .child(preview(light).grow(1.0).flex_basis(0.0).min_w(0.0))
        .child(preview(dark).grow(1.0).flex_basis(0.0).min_w(0.0)),
    };

    col()
      .key(format!("appearance-{}", appearance.name().to_lowercase()))
      .grow(1.0)
      .flex_basis(0.0)
      .min_w(0.0)
      .px(space::SPACE_2)
      .py(space::SPACE_2)
      .gap(space::SPACE_2)
      .radius(radius::LG)
      .box_shadow(if chosen {
        Shadow {
          spread: 2.0,
          ..shadow::ring(p.focus)
        }
      } else {
        shadow::ring(p.line)
      })
      .hover_fill(p.fill_hover)
      .label(appearance.name())
      .child(
        el()
          .w_full()
          .h(136.0)
          .clip_rounded(radius::MD)
          .child(preview),
      )
      .child(
        text(appearance.name())
          .font(typography::UI)
          .color(if chosen { p.ink } else { p.ink_secondary })
          .w_full()
          .align(Align::Center),
      )
      .on_press(move |s: &mut State| s.preferences.appearance = appearance)
  };

  let size = s.preferences.text_size;

  let sizes = threads::select(
    theme,
    "text-size",
    &size.name(),
    None,
    TextSize::ALL
      .into_iter()
      .map(|item| (item.name(), item.name(), item == size))
      .collect(),
    |s: &mut State, picked| {
      if let Some(size) = TextSize::ALL
        .into_iter()
        .find(|size| Some(size.name()) == picked)
      {
        s.preferences.text_size = size;
      }
    },
  );

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(heading(theme, Pane::Appearance.setting()))
    .child(
      row()
        .w_full()
        .gap(space::SPACE_3)
        .children(Appearance::ALL.into_iter().map(card)),
    )
    .child(heading(theme, "Text").pt(space::SPACE_4))
    .child(group(
      theme,
      [setting(
        theme,
        "Text size",
        "Makes everything in the window larger or smaller. Applies to this device.",
        sizes,
      )],
    ))
    .child(themes::themes(s, theme))
}

pub(crate) fn choice(
  theme: &Theme,
  key: String,
  label: &'static str,
  chosen: bool,
) -> El {
  let p = theme.palette;

  selectable::selectable(
    el()
      .key(key)
      .h(28.0)
      .px(space::SPACE_2_5)
      .center()
      .radius(radius::MD),
    p,
    chosen,
  )
  .child(text(label).font(typography::UI).color(if chosen {
    p.ink
  } else {
    p.ink_secondary
  }))
}

fn general(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let logs = SettingKey::DeleteLogs.definition();

  let chosen = s.editor();

  let editors = s.editors.iter().enumerate().map(|(index, &editor)| {
    choice(
      theme,
      format!("editor-{index}"),
      editor.name(),
      Some(editor) == chosen,
    )
    .on_press(move |s: &mut State| {
      s.preferences.editor = Some(editor.name().into());
    })
  });

  let empty = s.editors.is_empty().then(|| {
    text("No editors found.")
      .font(typography::UI)
      .color(p.ink_tertiary)
  });

  let groupings = Grouping::ALL.into_iter().map(|grouping| {
    choice(
      theme,
      format!("grouping-{}", grouping.key()),
      grouping.name(),
      grouping == s.preferences.grouping,
    )
    .on_press(move |s: &mut State| s.preferences.grouping = grouping)
  });

  let keys = SendKey::ALL.into_iter().enumerate().map(|(index, key)| {
    choice(
      theme,
      format!("send-key-{index}"),
      key.send(),
      key == s.preferences.send_key,
    )
    .on_press(move |s: &mut State| s.preferences.send_key = key)
  });

  let follow_ups =
    FollowUp::ALL.into_iter().enumerate().map(|(index, mode)| {
      choice(
        theme,
        format!("follow-up-{index}"),
        mode.name(),
        mode == s.preferences.follow_up,
      )
      .on_press(move |s: &mut State| s.preferences.follow_up = mode)
    });

  let mode = s.preferences.notifications;

  let notifications = threads::select(
    theme,
    "notifications",
    mode.name(),
    None,
    NotificationMode::ALL
      .into_iter()
      .map(|item| (item.key().into(), item.name().into(), item == mode))
      .collect(),
    |s: &mut State, picked| {
      if let Some(mode) = NotificationMode::ALL
        .into_iter()
        .find(|mode| Some(mode.key()) == picked.as_deref())
      {
        s.notify_by(mode);
      }
    },
  );

  let alerts = match s.consent {
    Consent::Refused(rune_notify::Permission::Unavailable) => {
      "Notifications are unavailable on this system. Sound only is still available."
    }
    Consent::Refused(_) => {
      "Allow notifications in your system settings, then choose this option again. Sound only is still available."
    }
    Consent::Asked(_) | Consent::Unasked => {
      "System alerts when a thread finishes, fails, or needs input or approval. Applies to this device while mikage is open."
    }
  };

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(heading(theme, Pane::General.setting()))
    .child(group(
      theme,
      [setting(
        theme,
        "Open in",
        "Thread details and file links open the worktree here.",
        row().gap(space::SPACE_1).children(editors).children(empty),
      )],
    ))
    .child(heading(theme, "Notifications").pt(space::SPACE_4))
    .child(group(
      theme,
      [setting(theme, "Thread notifications", alerts, notifications)],
    ))
    .child(heading(theme, "Composer").pt(space::SPACE_4))
    .child(group(
      theme,
      [
        setting(
          theme,
          "Send shortcut",
          "Choose whether Enter sends a prompt or starts a new line.",
          row().gap(space::SPACE_1).children(keys),
        ),
        setting(
          theme,
          "Follow-up behavior",
          "Steer the running agent or queue follow-ups for after it finishes. The alternate send shortcut does the opposite for one message.",
          row().gap(space::SPACE_1).children(follow_ups),
        ),
      ],
    ))
    .child(heading(theme, "Sidebar").pt(space::SPACE_4))
    .child(group(
      theme,
      [setting(
        theme,
        "Group threads",
        "List open threads under their project. Pinned threads stay on top.",
        row().gap(space::SPACE_1).children(groupings),
      )],
    ))
    .child(heading(theme, "Maintenance").pt(space::SPACE_4))
    .child(group(
      theme,
      [
        worktrees::toggle(
          theme,
          mikage_protocol::Scope::Global,
          SettingKey::KeepAwake,
          s.model.settings().keep_awake(),
        ),
        setting(
          theme,
          logs.label,
          logs.description,
          days::days(
            s,
            theme,
            mikage_protocol::Scope::Global,
            SettingKey::DeleteLogs,
            s.model.settings().delete_logs(),
          ),
        ),
      ],
    ))
}

pub(crate) fn group(theme: &Theme, rows: impl IntoIterator<Item = El>) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .radius(radius::LG)
    .box_shadow(shadow::ring(p.line))
    .children(rows.into_iter().enumerate().flat_map(|(index, row)| {
      (index > 0)
        .then(|| el().w_full().h(1.0).fill(p.line))
        .into_iter()
        .chain([row])
    }))
}

fn keybindings(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  #[cfg(not(target_arch = "wasm32"))]
  let path = s.keymap_saved.as_ref().map(Saved::path);

  #[cfg(target_arch = "wasm32")]
  let path = None::<&Utf8Path>;

  let notice = (!s.keymap.problems.is_empty()).then(|| {
    col()
      .key("keybindings-notice")
      .w_full()
      .px(space::SPACE_4)
      .py(space::SPACE_3)
      .gap(space::SPACE_1)
      .radius(radius::LG)
      .fill(p.danger_wash)
      .child(
        text("Some keybindings could not be used. Their defaults apply.")
          .font(typography::ROW_STRONG)
          .color(p.ink)
          .wrap(),
      )
      .children(path.map(|path| {
        text(path.to_string())
          .font(typography::MONO_SM)
          .color(p.ink_secondary)
          .wrap()
      }))
      .children(s.keymap.problems.iter().map(|problem| {
        text(problem.clone())
          .font(typography::CAPTION)
          .color(p.danger)
          .wrap()
      }))
  });

  let saved = path.map_or_else(
    || "Click a shortcut, then press the new keys.".into(),
    |path| {
      format!("Click a shortcut, then press the new keys. Saved in {path}.")
    },
  );

  let intro = row()
    .w_full()
    .min_h(28.0)
    .px(space::SPACE_4)
    .gap(space::SPACE_4)
    .center_y()
    .child(
      text(saved)
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .flex_basis(0.0)
        .grow(1.0)
        .wrap(),
    )
    .children((!s.keymap.is_default()).then(|| {
      Button::new("keybindings-reset-all", "Reset all")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(|s: &mut State| {
          s.keymap = Keymap::default();
          s.rebind = None;
        })
    }));

  let groups = Area::ALL.into_iter().flat_map(|area| {
    let rows = Action::ALL
      .into_iter()
      .filter(|action| action.spec().area == area)
      .map(|action| keybinding(s, theme, action));

    [
      heading(theme, area.name()).pt(space::SPACE_4),
      group(theme, rows)
        .key(format!("keybindings-{}", area.name().to_lowercase())),
    ]
  });

  col()
    .w_full()
    .gap(space::SPACE_3)
    .children(notice)
    .child(intro)
    .children(groups)
}

fn keybinding(s: &State, theme: &Theme, action: Action) -> El {
  let p = theme.palette;

  let id = action.id();

  let title = action.spec().title;

  let rebind = s.rebind.filter(|rebind| rebind.action() == action);

  let chords = match rebind {
    Some(Rebind::Conflict { binding, .. }) => binding.chords(action),
    Some(Rebind::Listening(_) | Rebind::Refused { .. }) | None => {
      s.keymap.chords(action)
    }
  };

  let quiet = |label: &str| {
    text(label.to_owned())
      .font(typography::UI)
      .color(p.ink_tertiary)
  };

  let keys = match rebind {
    Some(Rebind::Listening(_) | Rebind::Refused { .. }) => quiet("Press keys…"),
    Some(Rebind::Conflict { .. }) | None if chords.is_empty() => {
      quiet("Unassigned")
    }
    Some(Rebind::Conflict { .. }) | None => row().gap(space::SPACE_2).children(
      chords
        .iter()
        .map(|chord| keycap::keycap(theme, &chord.keys())),
    ),
  };

  let chip = row()
    .key(format!("keybinding-key-{id}"))
    .h(28.0)
    .px(space::SPACE_2)
    .center()
    .radius(radius::MD)
    .box_shadow(if rebind.is_some() {
      Shadow {
        spread: 2.0,
        ..shadow::ring(p.focus)
      }
    } else {
      shadow::ring(Color::TRANSPARENT)
    })
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .label(format!("Edit shortcut for {title}"))
    .child(keys)
    .on_press(move |s: &mut State| {
      s.rebind = Some(Rebind::Listening(action));
    });

  let changed = s.keymap.binding(action) != Binding::Default;

  let menu = [
    changed.then(|| PopupItem::new("reset", "Reset to default")),
    (!s.keymap.chords(action).is_empty())
      .then(|| PopupItem::new("unassign", "Unassign").destructive(true)),
  ]
  .into_iter()
  .flatten()
  .fold(None::<PopupMenu>, |menu, item| {
    Some(menu.unwrap_or_default().item(item))
  });

  let more = match menu {
    Some(menu) => {
      let anchor = format!("keybinding-more-{id}");

      icon_button::icon_button(
        theme,
        anchor.clone(),
        &glyph::MORE,
        28.0,
        &format!("Actions for {title}"),
      )
      .on_press(move |_: &mut State, tx: &mut Tx| {
        tx.popup_menu(
          menu.clone(),
          &anchor,
          move |s: &mut State, picked, _| match picked {
            Some("reset") => s.bind(action, Binding::Default),
            Some("unassign") => s.bind(action, Binding::Unassigned),
            _ => {}
          },
        );
      })
    }
    None => el().size(28.0, 28.0),
  };

  let problem = match rebind {
    Some(Rebind::Conflict { holder, .. }) => Some(
      row()
        .w_full()
        .gap(space::SPACE_3)
        .center_y()
        .child(
          text(format!("Conflicts with {}.", holder.spec().title))
            .font(typography::CAPTION)
            .color(p.danger)
            .flex_basis(0.0)
            .grow(1.0)
            .wrap(),
        )
        .child(
          Button::new("keybinding-replace", "Replace")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Outline)
            .build(theme)
            .on_press(State::take_over),
        )
        .child(
          Button::new("keybinding-cancel", "Cancel")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Quiet)
            .build(theme)
            .on_press(|s: &mut State| s.rebind = None),
        ),
    ),
    Some(Rebind::Refused { refusal, .. }) => Some(
      text(refusal.to_string())
        .font(typography::CAPTION)
        .color(p.danger)
        .w_full()
        .wrap(),
    ),
    Some(Rebind::Listening(_)) | None => None,
  };

  col()
    .key(format!("keybinding-{id}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_2)
    .gap(space::SPACE_2)
    .label(title)
    .child(
      row()
        .w_full()
        .gap(space::SPACE_2)
        .center_y()
        .child(
          text(title)
            .font(typography::ROW_STRONG)
            .color(p.ink)
            .flex_basis(0.0)
            .grow(1.0)
            .wrap()
            .help(id),
        )
        .children(changed.then(|| {
          text("Custom")
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
        }))
        .child(chip)
        .child(more),
    )
    .children(problem)
}

pub(crate) fn heading(theme: &Theme, title: &str) -> El {
  text(title.to_owned())
    .font(HEADING)
    .color(theme.palette.ink)
    .px(space::SPACE_4)
}

fn preview(p: &Palette) -> El {
  let bar = |width: f32| {
    el()
      .w(width)
      .h(6.0)
      .radius(radius::FULL)
      .fill(p.fill_selected)
  };

  row()
    .w_full()
    .h_full()
    .fill(p.bg_page)
    .child(
      col()
        .w(44.0)
        .h_full()
        .px(space::SPACE_2)
        .py(space::SPACE_2)
        .gap(space::SPACE_1_5)
        .fill(p.bg_sidebar)
        .child(bar(28.0))
        .child(bar(20.0)),
    )
    .child(el().w(1.0).h_full().fill(p.line))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .px(space::SPACE_3)
        .py(space::SPACE_3)
        .gap(space::SPACE_1_5)
        .child(bar(64.0))
        .child(bar(40.0))
        .child(el().grow(1.0))
        .child(
          el()
            .w_full()
            .h(20.0)
            .radius(radius::SM)
            .fill(p.surface_float)
            .box_shadow(shadow::ring(p.line_strong)),
        ),
    )
}

pub(crate) fn setting(
  theme: &Theme,
  title: &str,
  description: &str,
  control: El,
) -> El {
  let p = theme.palette;

  row()
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_4)
    .center_y()
    .flex_wrap()
    .child(
      col()
        .flex_basis(0.0)
        .grow(1.0)
        .min_w(LABEL)
        .gap(space::SPACE_1)
        .child(
          text(title.to_owned())
            .font(typography::ROW_STRONG)
            .color(p.ink)
            .wrap(),
        )
        .child(
          text(description.to_owned())
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .wrap(),
        ),
    )
    .child(control.max_w_full())
}

pub(crate) fn settings(
  s: &State,
  theme: &Theme,
  width: f32,
  height: f32,
  band: f32,
  now: i64,
) -> Option<El> {
  let Some(Modal::Settings(pane)) = s.modal else {
    return None;
  };

  let p = theme.palette;

  let narrow = width < sidebar::NARROW;

  let nav = col()
    .key("settings-nav")
    .w(if narrow {
      space::SPACE_2 * 2.0 + 32.0
    } else {
      NAV
    })
    .h_full()
    .px(space::SPACE_2)
    .py(space::SPACE_2)
    .pt(space::SPACE_3)
    .gap(space::SPACE_1)
    .fill(p.bg_sidebar)
    .children(Pane::ALL.into_iter().map(|item| {
      let chosen = item == pane;

      selectable::selectable(
        row()
          .key(format!("settings-{}", item.name().to_lowercase()))
          .w_full()
          .h(32.0)
          .px(space::SPACE_2_5)
          .gap(space::SPACE_2)
          .center_y()
          .radius(radius::MD),
        p,
        chosen,
      )
      .child(icon(item.glyph(), 16.0).color(if chosen {
        p.ink
      } else {
        p.ink_secondary
      }))
      .children((!narrow).then(|| {
        text(item.name())
          .font(typography::ROW_STRONG)
          .color(if chosen { p.ink } else { p.ink_secondary })
      }))
      .label(item.name())
      .on_press(move |s: &mut State| s.modal = Some(Modal::Settings(item)))
    }));

  let header = modal::header(
    theme,
    "settings",
    "Settings",
    [text(pane.name())
      .font(typography::ROW_STRONG)
      .color(p.ink)
      .grow(1.0)],
  );

  let content = match pane {
    Pane::About => about::about(s, theme),
    Pane::Appearance => appearance(s, theme),
    Pane::Archive => triage::archive(s, theme),
    Pane::General => general(s, theme),
    Pane::Keybindings => keybindings(s, theme),
    Pane::Providers => providers::providers(s, theme),
    Pane::Threads => threads::threads(s, theme),
    Pane::Tools => mcp_servers::mcp_servers(s, theme),
    Pane::Worktrees => worktrees::worktrees(s, theme, now),
  };

  let content = el()
    .w_full()
    .max_w(848.0)
    .child(content.key(format!("pane-{}", pane.name().to_lowercase())));

  Some(modal::page(
    theme,
    "settings",
    [width, height],
    band,
    row()
      .child(nav)
      .child(el().w(1.0).h_full().fill(p.line))
      .child(
        col()
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .h_full()
          .child(header)
          .child(hairline(p.line))
          .children(
            banner::banner(s, theme).map(|banner| banner.pt(space::SPACE_3)),
          )
          .child(modal::body(narrow, space::SPACE_6, content)),
      ),
  ))
}
