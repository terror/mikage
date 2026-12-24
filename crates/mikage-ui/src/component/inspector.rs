use super::*;

pub(crate) const BAR: f32 = 28.0;

const COUNT: TextStyle = TextStyle::new(12.0, 400.0)
  .lh(16.0)
  .family(Family::SystemMono)
  .features("'tnum' 1");

const FILE: f32 = 32.0;

pub(crate) const KEY: &str = "inspector";

pub(crate) const STAT: TextStyle = TextStyle::new(11.0, 400.0)
  .lh(16.0)
  .family(Family::SystemMono)
  .features("'tnum' 1");

pub(crate) const MAX_SHARE: f32 = 0.7;

pub(crate) const MIN_WIDTH: f32 = 360.0;

pub(crate) const PEEK: f32 = 48.0;

pub(crate) const ROOM: f32 = 360.0;

const TREE_MAX: f32 = 280.0;

const TREE_MIN: f32 = 160.0;

const TREE_SHARE: f32 = 0.4;

const SURFACES: [(&str, &str, &str, &Icon); 3] = [
  ("terminal", "Terminal", "T", &glyph::TERMINAL),
  ("files", "Files", "F", &glyph::FILE),
  ("diff", "Diff", "D", &glyph::FILE_DIFF),
];

pub(crate) const WIDTH: f32 = 540.0;

fn add(theme: &Theme) -> El {
  icon_button::icon_button(
    theme,
    "inspector-add",
    &glyph::PLUS,
    24.0,
    "Add panel surface",
  )
  .on_press(|_: &mut State, tx: &mut Tx| {
    tx.popup_menu(
      SURFACES.into_iter().fold(
        PopupMenu::new(),
        |menu, (id, name, key, _)| {
          menu.item(
            PopupItem::new(id, name)
              .key_equivalent(key.to_lowercase().parse::<Shortcut>().unwrap()),
          )
        },
      ),
      "inspector-add",
      |s: &mut State, picked, tx| {
        if let Some(picked) = picked {
          launch(s, picked, tx);
        }
      },
    );
  })
}

fn base(s: &State, theme: &Theme, thread: ThreadId) -> El {
  let p = theme.palette;

  let options = s.diff.options.clone();

  let branches = s
    .model
    .threads()
    .get(&thread)
    .and_then(|thread| s.branches.get(&thread.project))
    .and_then(Listing::ready)
    .map_or(&[][..], |branches| branches.names.as_slice());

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

fn file(
  s: &State,
  theme: &Theme,
  file: usize,
  collapsed: bool,
  now: i64,
) -> El {
  let p = theme.palette;

  let Some(diff) = s.diff.state.files().get(file) else {
    return el();
  };

  let path = diff.path().to_owned();

  let (status, color, help) = status(theme, diff.status);

  let chevron = if collapsed {
    &glyph::CHEVRON
  } else {
    &glyph::CHEVRON_DOWN
  };

  let copy = format!("change-{path}/copy");

  let open = s.editor().map_or_else(
    || "Reveal in Finder".into(),
    |editor| format!("Open in {}", editor.name()),
  );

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
    .on_secondary_press({
      let path = path.clone();
      move |s: &mut State, press, tx| options(s, &path, press, tx)
    })
    .child(
      el()
        .size(20.0, 20.0)
        .center()
        .radius(radius::XS)
        .hover_fill(p.fill_hover)
        .child(icon(chevron, 16.0).color(p.ink_tertiary)),
    )
    .child(
      el()
        .key(format!("change-{path}/status"))
        .help(help)
        .child(icon(status, 16.0).color(color)),
    )
    .child(
      row()
        .key(format!("change-{path}/open"))
        .min_w(0.0)
        .shrink()
        .cursor(Cursor::Pointer)
        .hover_group()
        .label(open.clone())
        .help(open)
        .on_press({
          let path = path.clone();
          move |s: &mut State, tx: &mut Tx| {
            if let Some(target) = s.changed(&path) {
              s.open(&target, tx);
            }
          }
        })
        .child(
          text(path.clone())
            .font(typography::CAPTION)
            .color(p.ink)
            .truncate_head()
            .shrink()
            .min_w(0.0),
        )
        .child(
          el()
            .h(1.0)
            .fill(p.ink_tertiary)
            .pin(Some(0.0), None, Some(0.0), Some(0.0))
            .group_opacity(0.0, 1.0),
        ),
    )
    .child(transcript::copy(
      theme,
      copy.clone(),
      &path,
      s.copied(&copy, now),
      "Copy path",
    ))
    .child(el().grow(1.0))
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

fn hidden(theme: &Theme, tests: usize) -> El {
  row()
    .key("inspector-hidden")
    .w_full()
    .grow(1.0)
    .gap(space::SPACE_2)
    .center()
    .child(
      text(format!(
        "{} hidden",
        Count::new(tests, "test file", "test files")
      ))
      .font(typography::CAPTION)
      .color(theme.palette.ink_tertiary),
    )
    .child(
      Button::new("inspector-show-tests", "Show test files")
        .variant(ButtonVariant::Quiet)
        .size(ButtonSize::Sm)
        .build(theme)
        .on_press(|s: &mut State| s.show_test_files(Visibility::Shown)),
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

  let owner = match scope {
    Scope::Changes | Scope::Uncommitted => {
      Some("Every change in your checkout, also ones the agent didn’t make")
    }
    Scope::Latest | Scope::Turn { .. } => Some(
      "Every change in your checkout during the turn, also ones the agent \
       didn’t make",
    ),
    Scope::Tool { .. } => None,
  };

  let owner = owner.filter(|_| s.model.in_checkout(thread)).map(|owner| {
    row()
      .key("inspector-checkout")
      .w_full()
      .px(space::SPACE_3)
      .pb(space::SPACE_1_5)
      .child(
        text(owner)
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
          .wrap()
          .w_full(),
      )
  });

  let surface = s.surface();

  let shown = surface == Some(Surface::Diff);

  let body = if surface.is_none() {
    launcher(theme)
  } else if surface == Some(Surface::File) {
    file_view::file_view(s, theme, thread, now)
  } else if scope == Scope::Latest && s.turns(thread).is_empty() {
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
    match s.diff.tests() {
      0 => note("inspector-empty", "No net changes in this selection."),
      tests => hidden(theme, tests),
    }
  } else {
    let theme = *theme;

    let busy = s.review(thread).busy();

    let tree = (width * TREE_SHARE).clamp(TREE_MIN, TREE_MAX);

    let tree = (s.preferences.file_tree == Visibility::Shown)
      .then(|| self::tree(s, &theme, tree));

    let files = col()
      .key("inspector-patches")
      .grow(1.0)
      .shrink()
      .min_w(0.0)
      .h_full()
      .min_h(0.0)
      .pt(space::SPACE_3)
      .children(finder::finder(s, &theme, Searched::Diff))
      .child(
        DiffView::new(
          |s: &State| &s.diff.state,
          |s: &mut State| &mut s.diff.state,
        )
        .key("inspector-files")
        .header_height(FILE)
        .focusable(true)
        .file_header(move |s: &State, index, collapsed| {
          file(s, &theme, index, collapsed, now)
        })
        .text_highlights(move |s: &State, file, at| marks(s, &theme, file, at))
        .annotation(move |s: &State, note: &Annotation| {
          note
            .id
            .parse::<ReviewCommentId>()
            .map_or_else(|_| el(), |id| comment::note(s, &theme, thread, id))
        })
        .comment_filter(move |_, _| !busy)
        .on_comment(|s: &mut State, lines, tx| s.comment_on(lines, tx))
        .on_select(|s: &mut State, lines, tx| {
          if !tx.key_on_focused() {
            s.select_lines(lines, tx);
          }
        })
        .fold_row(FoldRow::LineInfo)
        .look(look(&theme))
        .syntax_theme(*theme.syntax)
        .build(s, theme.kit),
      );

    row()
      .w_full()
      .grow(1.0)
      .shrink()
      .min_h(0.0)
      .child(files)
      .children(tree)
  };

  let (maximize, maximize_help) = if s.diff.maximized {
    (&glyph::MINIMIZE, "Restore panel size")
  } else {
    (&glyph::MAXIMIZE, "Maximize panel")
  };

  let panel = col().key(KEY);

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
        .children(
          (s.diff.tab == Visibility::Shown)
            .then(|| tab(theme, Surface::Diff, "Diff", shown)),
        )
        .children(
          s.viewed()
            .map(|file| tab(theme, Surface::File, file.name(), !shown)),
        )
        .child(add(theme))
        .child(el().grow(1.0))
        .child(
          icon_button::icon_button(
            theme,
            "inspector-maximize",
            maximize,
            BAR,
            maximize_help,
          )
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
          .fill(p.fill_hover)
          .on_press(|s: &mut State| {
            s.preferences.inspector = Visibility::Hidden;
          }),
        ),
    )
    .children(shown.then(|| toolbar(s, theme, thread, loaded, now)))
    .children(owner.filter(|_| shown))
    .children(error.filter(|_| shown))
    .children(comment::docked(s, theme, thread))
    .child(body)
}

pub(crate) fn launch(s: &mut State, surface: &str, tx: &mut Tx) -> bool {
  match surface {
    "diff" => s.show_diff(),
    "files" => s.open_palette(Some(Page::Files), tx),
    "terminal" => {
      if let Some(id) = s.show_terminal() {
        tx.focus_when_shown(format!("terminal-{id}"), false);
      }
    }
    _ => return false,
  }

  true
}

fn launcher(theme: &Theme) -> El {
  let p = theme.palette;

  col()
    .key("inspector-launcher")
    .w_full()
    .grow(1.0)
    .px(space::SPACE_6)
    .pb(header::HEIGHT)
    .center()
    .child(
      col()
        .w_full()
        .max_w(320.0)
        .gap(space::SPACE_0_5)
        .child(
          text("Open a surface")
            .font(typography::UI_STRONG)
            .color(p.ink)
            .align(Align::Center)
            .w_full()
            .mb(space::SPACE_3),
        )
        .children(SURFACES.into_iter().map(|(id, name, key, glyph)| {
          row()
            .key(format!("inspector-launch-{id}"))
            .w_full()
            .h(32.0)
            .px(space::SPACE_2_5)
            .gap(space::SPACE_2_5)
            .center_y()
            .radius(radius::MD)
            .hover_fill(p.fill_hover)
            .label(name)
            .child(icon(glyph, 16.0).color(p.ink_secondary))
            .child(text(name).font(typography::UI).color(p.ink).grow(1.0))
            .child(keycap::keycap(theme, &[key]))
            .on_press(move |s: &mut State, tx: &mut Tx| {
              launch(s, id, tx);
            })
        })),
    )
}

pub(crate) fn look(theme: &Theme) -> DiffLook {
  let p = theme.palette;

  let word = |color: Color| color.alpha(0.1);

  DiffLook::from_kit(theme.kit)
    .accent(p.primary, p.on_primary)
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
    .selected(p.surface_soft, p.surface_soft)
    .separator(p.surface_recessed)
}

fn marks(
  s: &State,
  theme: &Theme,
  file: usize,
  at: LineRef,
) -> Vec<TextHighlight> {
  let Some(find) = s.find().filter(|find| find.searched == Searched::Diff)
  else {
    return Vec::new();
  };

  let Some(text) = s.diff.state.line_text(file, at) else {
    return Vec::new();
  };

  find.marks(theme, &DiffPanel::site(file, at), text, &(0..text.len()))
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

pub(crate) fn options(
  s: &mut State,
  path: &str,
  at: PointerPress,
  tx: &mut Tx,
) {
  let Some(target) = s.changed(path) else {
    return;
  };

  let editor = s.editor();

  let relative = path.to_owned();

  let menu = editor
    .map_or_else(PopupMenu::new, |editor| {
      PopupMenu::new()
        .item(PopupItem::new("open", format!("Open in {}", editor.name())))
    })
    .item(PopupItem::new("reveal", "Reveal in Finder"))
    .separator()
    .item(PopupItem::new("full", "Copy path"))
    .item(PopupItem::new("relative", "Copy relative path"));

  tx.popup_menu(menu, at, move |_: &mut State, picked, tx| match picked {
    Some("full") => tx.copy(target.path.to_string()),
    Some("open") => {
      if let Some(editor) = editor {
        editor.open(&target);
      }
    }
    Some("relative") => tx.copy(relative.clone()),
    Some("reveal") => {
      tx.reveal_path(&target.path).ok();
    }
    _ => {}
  });
}

fn scope(s: &State, theme: &Theme, thread: ThreadId, now: i64) -> El {
  let p = theme.palette;

  let current = s.diff_scope(thread);

  let turns = s.turns(thread);

  let turn = |n: usize, run: RunId| match s
    .model
    .runs()
    .get(&run)
    .and_then(Run::finished)
  {
    Some(finished) => {
      format!("Turn {n} · {}", Stamp::new(finished.into(), now))
    }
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

pub(crate) fn tool(
  theme: &Theme,
  key: &str,
  glyph: &'static Icon,
  help: &str,
  on: bool,
) -> El {
  let p = theme.palette;

  let (fill, ink) = if on {
    (p.fill_hover, p.ink)
  } else {
    (Color::TRANSPARENT, p.ink_tertiary)
  };

  icon_button::tinted(theme, key, (glyph, 14.0, ink), BAR, help).fill(fill)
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
      .files()
      .iter()
      .fold((0, 0), |(additions, deletions), file| {
        (additions + file.additions(), deletions + file.deletions())
      });

  let ignore_whitespace = s.preferences.ignore_whitespace;

  let collapsed = !loaded || s.diff.collapsed();

  let (expand, expand_help) = if collapsed {
    (&glyph::CHEVRONS_UP_DOWN, "Expand all files")
  } else {
    (&glyph::CHEVRONS_DOWN_UP, "Collapse all files")
  };

  let wrap = s.preferences.wrap;

  let tests = s.diff.tests();

  let test_files = s.preferences.test_files;

  let file_tree = s.preferences.file_tree;

  let layout = |key: &str, glyph: &'static Icon, help: &str, split: bool| {
    let on = s.preferences.split == split;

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
      .on_press(move |s: &mut State| {
        s.preferences.split = split;
        s.diff.configure(&s.preferences);
      })
  };

  let controls = row()
    .h(BAR)
    .grow(1.0)
    .gap(space::SPACE_1)
    .center_y()
    .justify_end()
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
          false,
        ))
        .child(layout(
          "inspector-split",
          &glyph::COLUMNS,
          "Split diff view",
          true,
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
      .on_press(|s: &mut State| s.toggle_wrap()),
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
        s.preferences.ignore_whitespace = !s.preferences.ignore_whitespace;
        s.diff.configure(&s.preferences);
        s.refresh();
      }),
    )
    .children((loaded && tests > 0).then(|| {
      tool(
        theme,
        "inspector-tests",
        &glyph::FLASK_OFF,
        &match test_files {
          Visibility::Hidden => format!(
            "Show {}",
            Count::new(tests, "hidden test file", "hidden test files"),
          ),
          Visibility::Shown => "Hide test files".into(),
        },
        test_files == Visibility::Hidden,
      )
      .on_press(move |s: &mut State| s.show_test_files(test_files.toggle()))
    }))
    .children((loaded && !s.diff.state.files().is_empty()).then(|| {
      tool(
        theme,
        "inspector-tree",
        &glyph::FOLDER_TREE,
        if file_tree == Visibility::Shown {
          "Hide file tree"
        } else {
          "Show file tree"
        },
        file_tree == Visibility::Shown,
      )
      .on_press(|s: &mut State| {
        s.preferences.file_tree = s.preferences.file_tree.toggle();
      })
    }));

  row()
    .key("inspector-toolbar")
    .w_full()
    .min_h(BAR)
    .px(space::SPACE_2)
    .gap(space::SPACE_1)
    .center_y()
    .flex_wrap()
    .child(
      row()
        .h(BAR)
        .gap(space::SPACE_1)
        .center_y()
        .min_w(0.0)
        .shrink()
        .child(scope(s, theme, thread, now))
        .children(
          (s.diff_scope(thread) == Scope::Changes)
            .then(|| base(s, theme, thread)),
        ),
    )
    .child(controls)
}

pub(crate) fn shortcut(s: &mut State, letter: &str, tx: &mut Tx) -> bool {
  SURFACES
    .into_iter()
    .find(|(_, _, key, _)| key.eq_ignore_ascii_case(letter))
    .is_some_and(|(id, ..)| launch(s, id, tx))
}

fn status(
  theme: &Theme,
  status: FileStatus,
) -> (&'static Icon, Color, &'static str) {
  let p = theme.palette;

  match status {
    FileStatus::Added => (&glyph::FILE_PLUS, p.diff_add, "Added"),
    FileStatus::Deleted => (&glyph::FILE_MINUS, p.diff_del, "Deleted"),
    FileStatus::Copied | FileStatus::Modified | FileStatus::Renamed => {
      (&glyph::FILE_DIFF, p.ink_secondary, "Modified")
    }
  }
}

fn tab(theme: &Theme, surface: Surface, name: &str, front: bool) -> El {
  let p = theme.palette;

  let (key, glyph) = match surface {
    Surface::Diff => ("inspector-tab", &glyph::FILE_DIFF),
    Surface::File => ("inspector-tab-file", &glyph::FILE),
  };

  let (fill, ink) = if front {
    (p.fill_hover, p.ink)
  } else {
    (Color::TRANSPARENT, p.ink_secondary)
  };

  let close = format!("Close {name}");

  row()
    .key(key)
    .h(24.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_1)
    .center_y()
    .min_w(0.0)
    .shrink()
    .radius(radius::SM)
    .fill(fill)
    .hover_fill(p.fill_hover)
    .hover_group()
    .label(name.to_owned())
    .on_press(move |s: &mut State| s.show_surface(surface))
    .child(
      el()
        .key(format!("{key}-close"))
        .size(12.0, 12.0)
        .label(close.clone())
        .help(close)
        .child(icon(glyph, 12.0).color(ink).group_opacity(1.0, 0.0))
        .child(
          icon(&glyph::CROSS, 12.0)
            .color(ink)
            .group_opacity(0.0, 1.0)
            .pin(Some(0.0), Some(0.0), None, None),
        )
        .on_press(move |s: &mut State| s.close_surface(surface)),
    )
    .child(
      text(name.to_owned())
        .font(typography::CAPTION)
        .color(ink)
        .truncate_fade()
        .shrink()
        .min_w(0.0)
        .max_w(160.0),
    )
}

fn tree(s: &State, theme: &Theme, width: f32) -> El {
  let p = theme.palette;

  let theme = *theme;

  let (fold, fold_help) = if s.diff.unfolded() {
    (&glyph::CHEVRONS_DOWN_UP, "Collapse all folders")
  } else {
    (&glyph::CHEVRONS_UP_DOWN, "Expand all folders")
  };

  row()
    .key("inspector-tree-pane")
    .h_full()
    .min_h(0.0)
    .child(el().w(1.0).h_full().fill(p.line))
    .child(
      col()
        .w(width)
        .h_full()
        .min_h(0.0)
        .pt(space::SPACE_3)
        .child(
          row()
            .w_full()
            .h(FILE)
            .pl(space::SPACE_3)
            .pr(space::SPACE_2)
            .gap(space::SPACE_1)
            .center_y()
            .child(text("Files").font(typography::LABEL).color(p.ink).grow(1.0))
            .child(
              text(s.diff.state.files().len().to_string())
                .key("inspector-tree-count")
                .font(STAT)
                .color(p.ink_tertiary),
            )
            .children((!s.diff.folders().is_empty()).then(|| {
              icon_button::icon_button(
                &theme,
                "inspector-tree-fold",
                fold,
                24.0,
                fold_help,
              )
              .on_press(|s: &mut State| s.diff.toggle_folders())
            })),
        )
        .child(
          Tree::new(
            |s: &State| &s.diff.tree,
            |s: &mut State| &mut s.diff.tree,
            FileNode::label,
          )
          .row(move |node, row| match node.data {
            Some(status) => {
              let (glyph, color, _) = self::status(&theme, status);

              TreeItem::new(node.name.clone())
                .icon(glyph)
                .icon_color(color)
            }
            None => TreeItem::file(node, row),
          })
          .open_on_click(true)
          .on_open(|s: &mut State, path, tx| s.diff.jump(path, tx))
          .style(
            TreeStyle::from_kit(theme.kit)
              .chevron_only_folders(true)
              .label(typography::CAPTION, p.ink, p.ink),
          )
          .name("Files")
          .build(s, theme.kit)
          .grow(1.0),
        ),
    )
}

pub(crate) fn totals(changes: &[FileChange]) -> (u64, u64) {
  changes
    .iter()
    .fold((0, 0), |(additions, deletions), change| {
      (additions + change.additions, deletions + change.deletions)
    })
}
