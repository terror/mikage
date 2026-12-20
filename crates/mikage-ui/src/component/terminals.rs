use super::*;

const ACTION: f32 = 21.0;

const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

const DIALOG: f32 = 448.0;

const FONT: TextStyle = TextStyle::new(12.0, 400.0)
  .lh(Terminal::CELL_HEIGHT)
  .family(Family::SystemMono);

const GROUP: TextStyle = TextStyle::new(11.0, 400.0).lh(14.0);

const LIST: f32 = 144.0;

const PROBE: usize = 100;

const ROW: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);

const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

fn action(theme: &Theme, key: &str, glyph: &'static Icon, help: &str) -> El {
  let p = theme.palette;

  el()
    .key(key)
    .size(ACTION, ACTION)
    .center()
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(help.to_owned())
    .help(help.to_owned())
    .child(icon(glyph, 13.0).color(p.ink.alpha(0.9)))
}

fn actions(theme: &Theme, drawer: &Drawer) -> Vec<El> {
  let splittable = drawer.splittable();

  let split =
    |key: &str, glyph: &'static Icon, name: &str, keys: &str, split: Split| {
      let help = if splittable {
        format!("{name}  {keys}")
      } else {
        format!("{name} (max {} per group)", Drawer::MAX_SPLIT)
      };

      action(theme, key, glyph, &help).on_press(
        move |s: &mut State, tx: &mut Tx| {
          if let Some(id) = s.open_terminal(Some(split)) {
            focus(tx, id);
          }
        },
      )
    };

  let active = drawer.active;

  vec![
    split(
      "terminal-split",
      &glyph::SPLIT_SIDE,
      "Split terminal horizontally",
      "⌘D",
      Split::SideBySide,
    ),
    split(
      "terminal-split-stacked",
      &glyph::SPLIT_STACKED,
      "Split terminal vertically",
      "⇧⌘D",
      Split::Stacked,
    ),
    action(theme, "terminal-new", &glyph::PLUS, "New terminal  ⌘N").on_press(
      |s: &mut State, tx: &mut Tx| {
        if let Some(id) = s.open_terminal(None) {
          focus(tx, id);
        }
      },
    ),
    action(theme, "terminal-close", &glyph::TRASH, "Close terminal  ⌘W")
      .on_press(move |s: &mut State, tx: &mut Tx| {
        if let Some(id) = s.close_terminal(active) {
          focus(tx, id);
        }
      }),
    action(theme, "terminal-hide", &glyph::CROSS, "Hide terminal  ⌘J")
      .on_press(|s: &mut State| {
        s.toggle_terminal();
      }),
  ]
}

pub(crate) fn chord(event: &KeyEvent) -> bool {
  event.mods.cmd
    && !event.mods.alt
    && matches!(event.key, Key::Command('c' | 'd' | 'n' | 'w'))
}

pub(crate) fn confirm(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let id = s.closing?;

  s.drawer()?.terminal(id)?;

  let p = theme.palette;

  let card = el()
    .key("close-terminal-dialog")
    .w(DIALOG.min(width - space::SPACE_8))
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .child(
      col()
        .w_full()
        .clip_rounded(radius::XL)
        .child(
          col()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_6)
            .gap(space::SPACE_2)
            .child(
              text(format!("Close terminal \u{201c}Terminal {id}\u{201d}?"))
                .font(TITLE)
                .color(p.ink),
            )
            .child(
              text("This stops the running process and clears its history.")
                .font(BODY)
                .color(p.ink_secondary)
                .wrap()
                .w_full(),
            ),
        )
        .child(hairline(p.line))
        .child(
          row()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_4)
            .gap(space::SPACE_2)
            .justify_end()
            .fill(p.ink.alpha(0.022))
            .child(
              Button::new("close-terminal-cancel", "Cancel")
                .variant(ButtonVariant::Outline)
                .build(theme)
                .on_press(|s: &mut State| s.closing = None),
            )
            .child(
              Button::new("close-terminal-confirm", "Confirm")
                .variant(ButtonVariant::Danger)
                .build(theme)
                .on_press(|s: &mut State, tx: &mut Tx| {
                  if let Some(id) = s.confirm_close() {
                    focus(tx, id);
                  }
                }),
            ),
        ),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("close-terminal-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.closing = None),
      )
      .child(card),
  )
}

pub(crate) fn drawer(
  s: &State,
  theme: &Theme,
  drawer: &Drawer,
  window: f32,
) -> El {
  let p = theme.palette;

  let max = (window * 0.75).max(Drawer::MIN_HEIGHT);

  let height = drawer.height.clamp(Drawer::MIN_HEIGHT, max);

  let listed = drawer.count() > 1;

  let panes = drawer.group().map(|group| {
    let stacked = group.split == Split::Stacked;

    let panes = group.terminals.iter().enumerate().map(|(index, terminal)| {
      let pane = pane(theme, terminal, s.terminal == Some(terminal.id));

      let pane = if index == 0 {
        pane
      } else if stacked {
        pane.border_sides([1.0, 0.0, 0.0, 0.0], p.line)
      } else {
        pane.border_sides([0.0, 0.0, 0.0, 1.0], p.line)
      };

      pane
        .grow(1.0)
        .shrink()
        .flex_basis(0.0)
        .min_w(0.0)
        .min_h(0.0)
    });

    if stacked {
      col().children(panes)
    } else {
      row().children(panes)
    }
    .key("terminal-panes")
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .h_full()
  });

  let body = row()
    .w_full()
    .grow(1.0)
    .shrink()
    .min_h(0.0)
    .gap(if listed { space::SPACE_1_5 } else { 0.0 })
    .children(panes)
    .children(listed.then(|| list(theme, drawer)));

  let handle = el()
    .key("terminal-resize")
    .w_full()
    .h(6.0)
    .pin(Some(0.0), Some(0.0), Some(0.0), None)
    .cursor(Cursor::ResizeRow)
    .on_drag(move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
      if drag.phase == Phase::Down {
        drag.data = height;
      }

      s.resize_drawer((drag.data - drag.dy).clamp(Drawer::MIN_HEIGHT, max));
    });

  let probe = text("0".repeat(PROBE))
    .key("terminal-probe")
    .font(FONT)
    .nowrap()
    .opacity(0.0)
    .pin(Some(0.0), Some(0.0), None, None)
    .on_layout(|s: &mut State, [_, _, width, _]: [f32; 4]| {
      #[expect(clippy::cast_precision_loss)]
      s.measure_terminals(width / PROBE as f32);
    });

  col()
    .key("terminal-drawer")
    .w_full()
    .h(height)
    .fill(p.bg_page)
    .border_sides([1.0, 0.0, 0.0, 0.0], p.line_strong)
    .clip_rounded(0.0)
    .child(probe)
    .child(body)
    .children((!listed).then(|| toolbar(theme, drawer)))
    .child(handle)
    .on_key(key)
}

fn focus(tx: &mut Tx, id: u32) {
  tx.focus_when_shown(format!("terminal-{id}"), false);
}

fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  if !chord(event) {
    return false;
  }

  let id = match (&event.key, event.mods.shift) {
    (Key::Command('c'), false) => {
      let Some(active) = s.drawer().map(|drawer| drawer.active) else {
        return false;
      };

      return s.copy_terminal(active, tx);
    }
    (Key::Command('d'), false) => s.open_terminal(Some(Split::SideBySide)),
    (Key::Command('d'), true) => s.open_terminal(Some(Split::Stacked)),
    (Key::Command('n'), false) => s.open_terminal(None),
    (Key::Command('w'), false) => {
      let Some(active) = s.drawer().map(|drawer| drawer.active) else {
        return false;
      };

      s.close_terminal(active)
    }
    _ => return false,
  };

  if let Some(id) = id {
    focus(tx, id);
  }

  true
}

fn list(theme: &Theme, drawer: &Drawer) -> El {
  let p = theme.palette;

  let headers = drawer.groups.len() > 1
    || drawer.groups.iter().any(|group| group.terminals.len() > 1);

  let actions =
    actions(theme, drawer)
      .into_iter()
      .enumerate()
      .map(|(index, action)| {
        let action = action.h(22.0).w(22.0);

        if index == 0 {
          action
        } else {
          action.border_sides([0.0, 0.0, 0.0, 1.0], p.line)
        }
      });

  let groups = drawer.groups.iter().map(|group| {
    let active = group
      .terminals
      .iter()
      .any(|terminal| terminal.id == drawer.active);

    let glyph = match (group.terminals.len() > 1, group.split) {
      (false, _) => &glyph::TERMINAL,
      (true, Split::SideBySide) => &glyph::SPLIT_SIDE,
      (true, Split::Stacked) => &glyph::SPLIT_STACKED,
    };

    let header = headers.then(|| {
      let first = group.terminals[0].id;

      row()
        .key(format!("terminal-group-{first}"))
        .w_full()
        .h(22.0)
        .px(space::SPACE_1_5)
        .gap(space::SPACE_1)
        .center_y()
        .radius(radius::XS)
        .fill(if active {
          p.fill_hover
        } else {
          Color::TRANSPARENT
        })
        .hover_fill(p.fill_hover)
        .child(icon(glyph, 12.0).color(if active {
          p.ink
        } else {
          p.ink_secondary
        }))
        .child(
          text(group.label())
            .font(GROUP)
            .color(if active { p.ink } else { p.ink_secondary })
            .grow(1.0)
            .truncate(),
        )
        .child(
          text(group.terminals.len().to_string())
            .font(GROUP)
            .color(p.ink_secondary.alpha(0.7)),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
          s.activate_terminal(first);
          focus(tx, first);
        })
    });

    let rows = group.terminals.iter().map(|terminal| {
      let id = terminal.id;

      let current = id == drawer.active;

      let ink = if current { p.ink } else { p.ink_secondary };

      row()
        .key(format!("terminal-tab-{id}"))
        .w_full()
        .h(24.0)
        .pl(space::SPACE_1_5)
        .gap(space::SPACE_0_5)
        .center_y()
        .radius(radius::SM)
        .fill(if current {
          p.fill_hover
        } else {
          Color::TRANSPARENT
        })
        .hover_fill(p.fill_hover)
        .child(
          el()
            .key(format!("terminal-tab-close-{id}"))
            .size(16.0, 16.0)
            .center()
            .radius(radius::XS)
            .hover_fill(p.fill_press)
            .label(format!("Close Terminal {id}"))
            .help(format!("Close Terminal {id}"))
            .child(icon(&glyph::TERMINAL_SQUARE, 12.0).color(ink))
            .on_press(move |s: &mut State, tx: &mut Tx| {
              if let Some(id) = s.close_terminal(id) {
                focus(tx, id);
              }
            }),
        )
        .child(
          text(format!("Terminal {id}"))
            .font(ROW)
            .color(ink)
            .grow(1.0)
            .truncate(),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| {
          s.activate_terminal(id);
          focus(tx, id);
        })
    });

    col()
      .w_full()
      .pb(space::SPACE_0_5)
      .children(header)
      .child(col().w_full().gap(space::SPACE_0_5).children(rows))
  });

  col()
    .key("terminal-list")
    .w(LIST)
    .min_w(LIST)
    .h_full()
    .fill(p.fill_hover.alpha(0.1))
    .border(1.0, p.line)
    .child(
      row()
        .w_full()
        .h(22.0)
        .justify_end()
        .border_sides([0.0, 0.0, 1.0, 0.0], p.line)
        .children(actions),
    )
    .child(
      col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(space::SPACE_1)
        .scroll(ScrollSpec::default())
        .children(groups),
    )
}

fn jump(theme: &Theme, id: u32) -> El {
  let p = theme.palette;

  row()
    .key(format!("terminal-jump-{id}"))
    .pin(None, None, Some(space::SPACE_2), Some(space::SPACE_2))
    .h(24.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_1)
    .center_y()
    .radius(radius::FULL)
    .fill(p.surface_float)
    .border(1.0, p.line)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .label("Jump to bottom")
    .child(icon(&glyph::ARROW_DOWN, 12.0).color(p.ink))
    .child(text("Jump to bottom").font(ROW).color(p.ink))
    .on_press(move |s: &mut State| {
      if let Some(terminal) = s.terminal_mut(id) {
        terminal.bottom();
      }
    })
}

fn menu(s: &mut State, id: u32, press: PointerPress, tx: &mut Tx) {
  let selected = s
    .terminal_mut(id)
    .is_some_and(|terminal| terminal.selection.is_some());

  let shortcut = |key: &str| key.parse::<Shortcut>().unwrap();

  tx.popup_menu(
    PopupMenu::new()
      .item(
        PopupItem::new("copy", "Copy")
          .enabled(selected)
          .key_equivalent(shortcut("mod+c")),
      )
      .item(PopupItem::new("paste", "Paste").key_equivalent(shortcut("mod+v")))
      .separator()
      .item(PopupItem::new("clear", "Clear")),
    press,
    move |s: &mut State, picked, tx| match picked {
      Some("clear") => s.clear_terminal(id),
      Some("copy") => {
        s.copy_terminal(id, tx);
      }
      Some("paste") => {
        tx.read_clipboard(move |s: &mut State, content, _| {
          s.paste_terminal(id, content.text());
        });
      }
      _ => {}
    },
  );
}

fn pane(theme: &Theme, terminal: &Terminal, focused: bool) -> El {
  let p = theme.palette;

  let id = terminal.id;

  let (content, spans) = terminal.render(theme, focused);

  el()
    .key(format!("terminal-{id}"))
    .padding(Terminal::PADDING)
    .clip_rounded(0.0)
    .focusable(true)
    .no_focus_ring()
    .label(format!("Terminal {id}"))
    .cursor(if terminal.link.is_some() {
      Cursor::Pointer
    } else {
      Cursor::Text
    })
    .on_wheel(move |s: &mut State, event: WheelEvent, _: &mut Tx| {
      s.terminal_mut(id)
        .map(|terminal| terminal.scroll(event.dy))
        .is_some()
    })
    .on_drag(move |s: &mut State, drag: &mut Drag, tx: &mut Tx| {
      s.drag_terminal(id, drag, tx);
    })
    .on_pointer_move_local(
      move |s: &mut State, event: PointerEvent, _: &mut Tx| {
        s.hover_terminal(id, Some([event.x, event.y]));
      },
    )
    .on_hover_change(move |s: &mut State, hovered: bool, _: &mut Tx| {
      if !hovered {
        s.hover_terminal(id, None);
      }
    })
    .on_secondary_press(move |s: &mut State, press, tx| {
      menu(s, id, press, tx);
    })
    .on_key(move |s: &mut State, event: &KeyEvent, _: &mut Tx| {
      s.input(id, event)
    })
    .on_focus_change(move |s: &mut State, focused: bool, _: &mut Tx| {
      s.focus_terminal(id, focused);
    })
    .on_layout(move |s: &mut State, [_, _, width, height]: [f32; 4]| {
      s.resize_terminal(id, width, height);
    })
    .child(rich(content, spans).font(FONT).color(p.ink).nowrap())
    .children(terminal.unseen.then(|| jump(theme, id)))
}

fn toolbar(theme: &Theme, drawer: &Drawer) -> El {
  let p = theme.palette;

  let children = actions(theme, drawer).into_iter().enumerate().flat_map(
    |(index, action)| {
      (index > 0)
        .then(|| el().w(1.0).h(16.0).fill(p.line))
        .into_iter()
        .chain([action])
    },
  );

  row()
    .key("terminal-toolbar")
    .pin(None, Some(space::SPACE_2), Some(space::SPACE_2), None)
    .center_y()
    .radius(radius::SM)
    .fill(p.bg_page)
    .border(1.0, p.line)
    .clip_rounded(radius::SM)
    .children(children)
}
