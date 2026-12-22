use super::*;

const HEADING: TextStyle = TextStyle::new(16.0, 600.0).lh(28.0);

const INSET: f32 = 40.0;

const LABEL: f32 = 200.0;

const MAX_WIDTH: f32 = 1280.0;

const NAV: f32 = 240.0;

const NAV_ITEM: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

fn appearance(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let card = |appearance: Appearance| {
    let chosen = s.preferences.appearance == appearance;

    let preview = match appearance {
      Appearance::Dark => preview(true),
      Appearance::Light => preview(false),
      Appearance::System => row()
        .w_full()
        .h_full()
        .child(preview(false).grow(1.0).flex_basis(0.0).min_w(0.0))
        .child(preview(true).grow(1.0).flex_basis(0.0).min_w(0.0)),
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
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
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
}

pub(crate) fn choice(
  theme: &Theme,
  key: String,
  label: &'static str,
  chosen: bool,
) -> El {
  let p = theme.palette;

  el()
    .key(key)
    .h(28.0)
    .px(space::SPACE_2_5)
    .center()
    .radius(radius::MD)
    .fill(if chosen {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(if chosen {
      p.fill_selected
    } else {
      p.fill_hover
    })
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(text(label).font(typography::UI).color(if chosen {
      p.ink
    } else {
      p.ink_secondary
    }))
}

fn general(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let chosen = s.editor();

  let editors = s.editors.iter().enumerate().map(|(index, &editor)| {
    choice(
      theme,
      format!("editor-{index}"),
      editor.name,
      Some(editor) == chosen,
    )
    .on_press(move |s: &mut State| {
      s.preferences.editor = Some(editor.name.into());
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

fn keybindings(theme: &Theme) -> El {
  let p = theme.palette;

  col().w_full().gap(space::SPACE_3).children(
    Area::ALL.into_iter().enumerate().flat_map(|(index, area)| {
      let rows = Action::ALL
        .into_iter()
        .filter(|action| action.area() == area && !action.chords().is_empty())
        .map(|action| {
          row()
            .w_full()
            .px(space::SPACE_4)
            .py(space::SPACE_3)
            .gap(space::SPACE_4)
            .center_y()
            .label(action.title())
            .child(
              text(action.title())
                .font(NAV_ITEM)
                .color(p.ink)
                .grow(1.0)
                .wrap(),
            )
            .children(
              action
                .chords()
                .iter()
                .map(|chord| keycap::keycap(theme, &chord.keys())),
            )
        });

      [
        heading(theme, area.name()).pt(if index == 0 {
          0.0
        } else {
          space::SPACE_4
        }),
        group(theme, rows)
          .key(format!("keybindings-{}", area.name().to_lowercase())),
      ]
    }),
  )
}

pub(crate) fn heading(theme: &Theme, title: &str) -> El {
  text(title.to_owned())
    .font(HEADING)
    .color(theme.palette.ink)
    .px(space::SPACE_4)
}

fn preview(dark: bool) -> El {
  let p = Palette::get(dark);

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
        .child(text(title.to_owned()).font(NAV_ITEM).color(p.ink).wrap())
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

      row()
        .key(format!("settings-{}", item.name().to_lowercase()))
        .w_full()
        .h(32.0)
        .px(space::SPACE_2_5)
        .gap(space::SPACE_2)
        .center_y()
        .radius(radius::MD)
        .fill(if chosen {
          p.fill_selected
        } else {
          Color::TRANSPARENT
        })
        .hover_fill(if chosen {
          p.fill_selected
        } else {
          p.fill_hover
        })
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(icon(item.glyph(), 16.0).color(if chosen {
          p.ink
        } else {
          p.ink_secondary
        }))
        .children((!narrow).then(|| {
          text(item.name()).font(NAV_ITEM).color(if chosen {
            p.ink
          } else {
            p.ink_secondary
          })
        }))
        .label(item.name())
        .on_press(move |s: &mut State| s.modal = Some(Modal::Settings(item)))
    }));

  let header = row()
    .key("settings-header")
    .w_full()
    .h(48.0)
    .pl(space::SPACE_5)
    .pr(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .center_y()
    .child(text("Settings").font(NAV_ITEM).color(p.ink_secondary))
    .child(text("/").font(NAV_ITEM).color(p.ink_tertiary))
    .child(text(pane.name()).font(NAV_ITEM).color(p.ink).grow(1.0))
    .child(
      icon_button::icon_button(
        theme,
        "settings-close",
        &glyph::CROSS,
        28.0,
        "Close",
      )
      .radius(radius::MD)
      .on_press(|s: &mut State| s.modal = None),
    );

  let content = match pane {
    Pane::Appearance => appearance(s, theme),
    Pane::Archive => triage::archive(s, theme),
    Pane::General => general(s, theme),
    Pane::Keybindings => keybindings(theme),
    Pane::Providers => providers::providers(s, theme),
    Pane::Threads => threads::threads(s, theme),
    Pane::Worktrees => worktrees::worktrees(s, theme, now),
  };

  let (inset, corner) = if narrow {
    (0.0, 0.0)
  } else {
    (INSET, radius::XL)
  };

  let card_width = (width - inset * 2.0).clamp(0.0, MAX_WIDTH);

  let card = el()
    .key("settings-dialog")
    .role("dialog")
    .on_press(|_: &mut State| {})
    .w(card_width)
    .h((height - inset * 2.0).max(0.0))
    .radius(corner)
    .fill(p.bg_page)
    .elevate(&shadow::overlay(theme.dark))
    .pin(Some((width - card_width) / 2.0), Some(inset), None, None)
    .child(
      row()
        .w_full()
        .h_full()
        .clip_rounded(corner)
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
            .child(
              col()
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .px(if narrow {
                  space::SPACE_4
                } else {
                  space::SPACE_12
                })
                .py(space::SPACE_6)
                .items_center()
                .child(el().w_full().max_w(848.0).child(
                  content.key(format!("pane-{}", pane.name().to_lowercase())),
                ))
                .scroll(ScrollSpec::default()),
            ),
        ),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .modal_trap()
      .child(
        el()
          .key("settings-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.modal = None),
      )
      .child(card),
  )
}
