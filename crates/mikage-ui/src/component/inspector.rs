use super::*;

const BAR: f32 = 28.0;

const COUNT: TextStyle = TextStyle::new(12.0, 400.0)
  .lh(16.0)
  .family(Family::SystemMono)
  .features("'tnum' 1");

const FILE: f32 = 32.0;

const STAT: TextStyle = TextStyle::new(11.0, 400.0)
  .lh(16.0)
  .family(Family::SystemMono)
  .features("'tnum' 1");

pub(crate) const MAX_SHARE: f32 = 0.7;

pub(crate) const MIN_WIDTH: f32 = 360.0;

pub(crate) const ROOM: f32 = 360.0;

pub(crate) const WIDTH: f32 = 540.0;

fn base(s: &State, theme: &Theme, thread: ThreadId) -> El {
  let p = theme.palette;

  let options = s.diff.options.clone();

  let branches = s
    .model
    .threads()
    .get(&thread)
    .and_then(|thread| s.branches.get(&thread.project))
    .map_or(&[][..], |(branches, _)| branches.as_slice());

  let menu = branches.iter().take(40).fold(
    PopupMenu::new()
      .item(
        PopupItem::new("automatic", "Automatic")
          .checked(options.base.is_none()),
      )
      .separator(),
    |menu, branch| {
      menu.item(
        PopupItem::new(format!("ref-{branch}"), branch)
          .checked(options.base.as_ref() == Some(branch)),
      )
    },
  );

  let label = options.base.clone().unwrap_or_else(|| "Automatic".into());

  row()
    .gap(space::SPACE_1)
    .center_y()
    .min_w(0.0)
    .shrink()
    .child(text("vs").font(typography::CAPTION).color(p.ink_secondary))
    .child(
      menu_button(
        theme,
        "inspector-base",
        &label,
        p.ink_secondary,
        Color::TRANSPARENT,
      )
      .help(format!("Change comparison target. Currently {label}"))
      .on_press(move |_: &mut State, tx: &mut Tx| {
        let options = options.clone();

        tx.popup_menu(
          menu.clone(),
          "inspector-base",
          move |s: &mut State, picked, _| {
            let Some(picked) = picked.map(ToString::to_string) else {
              return;
            };

            s.compare(DiffOptions {
              base: picked.strip_prefix("ref-").map(str::to_owned),
              ..options.clone()
            });
          },
        );
      }),
    )
}

fn file(s: &State, theme: &Theme, file: usize, collapsed: bool) -> El {
  let p = theme.palette;

  let Some(diff) = s.diff.state.files().get(file) else {
    return el();
  };

  let path = diff.path().to_owned();

  let chevron = if collapsed {
    &glyph::CHEVRON
  } else {
    &glyph::CHEVRON_DOWN
  };

  row()
    .key(format!("change-{path}"))
    .w_full()
    .h(FILE)
    .fill(p.bg_page)
    .pl(space::SPACE_1_5)
    .pr(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .label(path.clone())
    .on_press(move |s: &mut State| s.diff.toggle(file))
    .child(
      el()
        .size(20.0, 20.0)
        .center()
        .radius(radius::XS)
        .hover_fill(p.fill_hover)
        .child(icon(chevron, 16.0).color(p.ink_tertiary)),
    )
    .child(icon(&glyph::FILE, 16.0).color(p.ink_tertiary))
    .child(
      text(path)
        .font(typography::CAPTION)
        .color(p.ink)
        .truncate_middle()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(
      text(format!("+{}", diff.additions()))
        .font(COUNT)
        .color(p.diff_add)
        .min_w(30.0)
        .align(Align::End),
    )
    .child(
      text(format!("-{}", diff.deletions()))
        .font(COUNT)
        .color(p.diff_del)
        .min_w(30.0)
        .align(Align::End),
    )
}

pub(crate) fn inspector(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  inset: f32,
  width: f32,
  now: i64,
) -> El {
  let p = theme.palette;

  let loaded = s.diff.thread == Some(thread);

  let scope = s.diff_scope(thread);

  let note = |key: &str, message: &str| {
    col().key(key.to_owned()).w_full().grow(1.0).center().child(
      text(message.to_owned())
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
    )
  };

  let error = s.diff.error.as_ref().filter(|_| loaded).map(|error| {
    row()
      .key("inspector-error")
      .w_full()
      .px(space::SPACE_3)
      .pt(space::SPACE_2)
      .child(
        text(error.clone())
          .font(typography::CAPTION)
          .color(p.danger)
          .wrap(),
      )
  });

  let body = if scope == Scope::Latest && s.turns(thread).is_empty() {
    note("inspector-empty", "No completed turns yet.")
  } else if s.diff.loading(thread) {
    note(
      "inspector-loading",
      match scope {
        Scope::Changes => "Loading changes…",
        Scope::Latest | Scope::Turn { .. } => "Loading checkpoint diff…",
        Scope::Tool { .. } => "Loading tool call diff…",
        Scope::Uncommitted => "Loading uncommitted changes…",
      },
    )
  } else if !loaded || error.is_some() {
    el().grow(1.0)
  } else if s.diff.state.files().is_empty() {
    note("inspector-empty", "No net changes in this selection.")
  } else {
    let theme = *theme;

    col()
      .w_full()
      .grow(1.0)
      .shrink()
      .min_h(0.0)
      .pt(space::SPACE_3)
      .child(
        DiffView::new(
          |s: &State| &s.diff.state,
          |s: &mut State| &mut s.diff.state,
        )
        .key("inspector-files")
        .header_height(FILE)
        .file_header(move |s: &State, index, collapsed| {
          file(s, &theme, index, collapsed)
        })
        .fold_row(FoldRow::LineInfo)
        .look(look(&theme))
        .syntax_theme(syntax::get(theme.dark))
        .build(s, theme.kit),
      )
  };

  let (maximize, maximize_help) = if s.diff.maximized {
    (&glyph::MINIMIZE, "Restore panel size")
  } else {
    (&glyph::MAXIMIZE, "Maximize panel")
  };

  let panel = col().key("inspector");

  let panel = if s.diff.maximized {
    panel.grow(1.0).shrink().min_w(0.0)
  } else {
    panel.w(width)
  };

  panel
    .h_full()
    .min_h(0.0)
    .fill(p.bg_page)
    .child(
      row()
        .w_full()
        .h(header::HEIGHT)
        .pl(space::SPACE_2 + inset)
        .pr(space::SPACE_3)
        .gap(space::SPACE_1)
        .center_y()
        .window_drag()
        .child(
          row()
            .key("inspector-tab")
            .h(24.0)
            .px(space::SPACE_2)
            .gap(space::SPACE_1)
            .center_y()
            .radius(radius::SM)
            .fill(p.fill_hover)
            .child(icon(&glyph::FILE, 12.0).color(p.ink))
            .child(text("Diff").font(typography::CAPTION).color(p.ink)),
        )
        .child(el().grow(1.0))
        .child(
          icon_button::icon_button(
            theme,
            "inspector-maximize",
            maximize,
            BAR,
            maximize_help,
          )
          .radius(radius::MD)
          .on_press(|s: &mut State| s.diff.maximized = !s.diff.maximized),
        )
        .child(header::terminal_toggle(s, theme))
        .child(
          icon_button::icon_button(
            theme,
            "close-inspector",
            &glyph::PANEL,
            BAR,
            "Toggle right panel",
          )
          .radius(radius::MD)
          .fill(p.fill_hover)
          .on_press(|s: &mut State| s.inspector = Visibility::Hidden),
        ),
    )
    .child(toolbar(s, theme, thread, loaded, now))
    .children(error)
    .child(body)
}

fn look(theme: &Theme) -> DiffLook {
  let p = theme.palette;

  let word = |color: Color| color.alpha(0.1);

  DiffLook::from_kit(theme.kit)
    .bg(p.bg_page)
    .text(p.ink)
    .muted(p.ink_tertiary)
    .faint(p.ink_tertiary)
    .border(p.line)
    .header(p.bg_page)
    .hover(p.fill_hover)
    .added(p.diff_add_wash, p.diff_add_wash, word(p.diff_add))
    .added_bar(p.diff_add)
    .added_number(p.diff_add)
    .added_count(p.diff_add)
    .removed(p.diff_del_wash, p.diff_del_wash, word(p.diff_del))
    .removed_bar(p.diff_del)
    .removed_number(p.diff_del)
    .removed_count(p.diff_del)
    .separator(p.surface_recessed)
}

pub(crate) fn menu_button(
  theme: &Theme,
  key: &str,
  label: &str,
  color: Color,
  fill: Color,
) -> El {
  let p = theme.palette;

  row()
    .key(key.to_owned())
    .h(24.0)
    .px(7.0)
    .gap(6.0)
    .center_y()
    .min_w(0.0)
    .shrink()
    .radius(radius::MD)
    .fill(fill)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(label.to_owned())
    .child(
      text(label.to_owned())
        .font(typography::LABEL)
        .color(color)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    )
    .child(icon(&glyph::CHEVRON_DOWN, 14.0).color(color))
}

fn scope(s: &State, theme: &Theme, thread: ThreadId, now: i64) -> El {
  let p = theme.palette;

  let current = s.diff_scope(thread);

  let turns = s.turns(thread);

  let turn = |n: usize, run: RunId| match s
    .timings
    .get(&run)
    .and_then(|timing| timing.ended)
  {
    Some(ended) => format!("Turn {n} · {}", Stamp::new(ended, now)),
    None => format!("Turn {n}"),
  };

  let label = match current {
    Scope::Changes => "Changes".into(),
    Scope::Latest => "Latest turn".into(),
    Scope::Tool { .. } => "Tool call".into(),
    Scope::Turn { run } => format!(
      "Turn {}",
      turns
        .iter()
        .position(|turn| *turn == run)
        .unwrap_or_default()
        + 1,
    ),
    Scope::Uncommitted => "Uncommitted".into(),
  };

  let menu = [
    (Scope::Changes, "changes", "Changes"),
    (Scope::Uncommitted, "uncommitted", "Uncommitted"),
    (Scope::Latest, "latest", "Latest turn"),
  ]
  .into_iter()
  .fold(PopupMenu::new(), |menu, (scope, id, name)| {
    menu.item(PopupItem::new(id, name).checked(current == scope))
  })
  .submenu_enabled(
    "Turn",
    turns
      .iter()
      .enumerate()
      .rev()
      .fold(PopupMenu::new(), |menu, (n, run)| {
        menu.item(
          PopupItem::new(format!("turn-{run}"), turn(n + 1, *run))
            .checked(current == Scope::Turn { run: *run }),
        )
      }),
    !turns.is_empty(),
  );

  menu_button(theme, "inspector-scope", &label, p.ink, p.fill_hover)
    .help(format!("Diff scope: {label}"))
    .on_press(move |_: &mut State, tx: &mut Tx| {
      tx.popup_menu(
        menu.clone(),
        "inspector-scope",
        move |s: &mut State, picked, _| {
          let scope = match picked.map(ToString::to_string).as_deref() {
            Some("changes") => Scope::Changes,
            Some("latest") => Scope::Latest,
            Some("uncommitted") => Scope::Uncommitted,
            Some(picked) => {
              let Some(run) = picked
                .strip_prefix("turn-")
                .and_then(|run| run.parse::<RunId>().ok())
              else {
                return;
              };

              Scope::Turn { run }
            }
            None => return,
          };

          s.open_diff(scope, None);
        },
      );
    })
}

fn tool(
  theme: &Theme,
  key: &str,
  glyph: &'static Icon,
  help: &str,
  on: bool,
) -> El {
  let p = theme.palette;

  el()
    .key(key.to_owned())
    .size(BAR, BAR)
    .center()
    .radius(radius::MD)
    .fill(if on { p.fill_hover } else { Color::TRANSPARENT })
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(help.to_owned())
    .help(help.to_owned())
    .child(icon(glyph, 14.0).color(if on { p.ink } else { p.ink_tertiary }))
}

fn toolbar(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  loaded: bool,
  now: i64,
) -> El {
  let p = theme.palette;

  let (additions, deletions) =
    s.diff
      .state
      .files()
      .iter()
      .fold((0, 0), |(additions, deletions), file| {
        (additions + file.additions(), deletions + file.deletions())
      });

  let ignore_whitespace = s.diff.options.ignore_whitespace;

  let collapsed = !loaded || s.diff.collapsed();

  let (expand, expand_help) = if collapsed {
    (&glyph::CHEVRONS_UP_DOWN, "Expand all files")
  } else {
    (&glyph::CHEVRONS_DOWN_UP, "Collapse all files")
  };

  let mode = s.diff.state.mode();

  let wrap = s.diff.state.wrap();

  let layout =
    |key: &str, glyph: &'static Icon, help: &str, target: DiffMode| {
      let on = mode == target;

      el()
        .key(key.to_owned())
        .size(32.0, 24.0)
        .center()
        .radius(radius::SM)
        .fill(if on {
          p.fill_selected
        } else {
          Color::TRANSPARENT
        })
        .hover_fill(p.fill_hover)
        .label(help.to_owned())
        .help(help.to_owned())
        .child(icon(glyph, 14.0).color(if on { p.ink } else { p.ink_tertiary }))
        .on_press(move |s: &mut State| s.diff.state.set_mode(target))
    };

  row()
    .key("inspector-toolbar")
    .w_full()
    .h(BAR)
    .px(space::SPACE_2)
    .gap(space::SPACE_1)
    .center_y()
    .child(scope(s, theme, thread, now))
    .children(
      (s.diff_scope(thread) == Scope::Changes).then(|| base(s, theme, thread)),
    )
    .child(el().grow(1.0))
    .children(loaded.then(|| {
      row()
        .key("inspector-stat")
        .gap(space::SPACE_1)
        .mr(space::SPACE_1)
        .child(text(format!("+{additions}")).font(STAT).color(p.diff_add))
        .child(text(format!("-{deletions}")).font(STAT).color(p.diff_del))
    }))
    .child(
      tool(
        theme,
        "inspector-refresh",
        &glyph::REFRESH,
        "Refresh diff",
        false,
      )
      .on_press(|s: &mut State| s.refresh()),
    )
    .child(
      tool(theme, "inspector-expand", expand, expand_help, false)
        .on_press(|s: &mut State| s.diff.toggle_all()),
    )
    .child(
      row()
        .key("inspector-layout")
        .h(BAR)
        .px(2.0)
        .gap(2.0)
        .center_y()
        .radius(radius::MD)
        .fill(p.fill_hover)
        .child(layout(
          "inspector-stacked",
          &glyph::ROWS,
          "Stacked diff view",
          DiffMode::Unified,
        ))
        .child(layout(
          "inspector-split",
          &glyph::COLUMNS,
          "Split diff view",
          DiffMode::Split,
        )),
    )
    .child(
      tool(
        theme,
        "inspector-wrap",
        &glyph::WRAP,
        if wrap {
          "Disable diff line wrapping"
        } else {
          "Enable diff line wrapping"
        },
        wrap,
      )
      .on_press(|s: &mut State| {
        let wrap = s.diff.state.wrap();
        s.diff.state.set_wrap(!wrap);
      }),
    )
    .child(
      tool(
        theme,
        "inspector-whitespace",
        &glyph::PILCROW,
        if ignore_whitespace {
          "Show whitespace changes"
        } else {
          "Hide whitespace changes"
        },
        ignore_whitespace,
      )
      .on_press(|s: &mut State| {
        s.compare(DiffOptions {
          ignore_whitespace: !s.diff.options.ignore_whitespace,
          ..s.diff.options.clone()
        });
      }),
    )
}

pub(crate) fn totals(changes: &[FileChange]) -> (u64, u64) {
  changes
    .iter()
    .fold((0, 0), |(additions, deletions), change| {
      (additions + change.additions, deletions + change.deletions)
    })
}
