use super::*;

pub(crate) fn terminal(s: &mut State) {
  demo(s);

  s.mode = Mode::Scene;

  let id = s.toggle_terminal().unwrap();

  let thread = s.thread().unwrap();

  let prompt = format!(
    "{} % ",
    s.model.threads()[&thread].worktree.file_name().unwrap()
  );

  s.drawers
    .get_mut(&thread)
    .unwrap()
    .terminal_mut(id)
    .unwrap()
    .feed(&format!(
      "cargo test -p mikage-ui\r\n\
       \x1b[1;32m   Compiling\x1b[0m mikage-ui v0.1.0\r\n\
       \x1b[1;32m    Finished\x1b[0m `test` profile [unoptimized + debuginfo] \
       target(s) in 4.21s\r\n\
       \x1b[1;32m     Running\x1b[0m unittests src/lib.rs\r\n\r\n\
       running 128 tests\r\n\
       test result: \x1b[32mok\x1b[0m. 128 passed; 0 failed; 0 ignored\r\n\r\n\
       {prompt}git status --short\r\n\
       \x1b[31m M\x1b[0m src/reconnect.rs\r\n\
       \x1b[31m M\x1b[0m tests/reconnect.rs\r\n\
       {prompt}"
    ));
}

pub(crate) fn terminal_close(s: &mut State) {
  terminal(s);

  s.overlays.dialog = s.thread().zip(s.drawer()).map(|(thread, drawer)| {
    Dialog::Confirm(Confirm::CloseTerminal {
      id: drawer.active,
      thread,
    })
  });
}

pub(crate) fn terminal_find(s: &mut State) {
  terminal_scrollback(s);

  let id = s.drawer().unwrap().active;

  s.find_text(Searched::Terminal(id), "error");

  let hit = s.hits().into_iter().next().unwrap();

  let terminal = s.terminal_mut(id).unwrap();

  terminal.selection = None;

  terminal.link = None;

  terminal.seek(&hit);

  s.find_mut().unwrap().current = Some(hit.spot);
}

pub(crate) fn terminal_scrollback(s: &mut State) {
  demo(s);

  s.mode = Mode::Scene;

  let id = s.toggle_terminal().unwrap();

  let thread = s.thread().unwrap();

  let prompt = format!(
    "{} % ",
    s.model.threads()[&thread].worktree.file_name().unwrap()
  );

  let earlier = [
    "cargo build".into(),
    "   Compiling mikage-ui v0.1.0".into(),
    "error[E0599]: no method named `rank` found for enum `Status`".into(),
    "   --> crates/mikage-ui/src/component/sidebar.rs:121:39".into(),
    "    |".into(),
    "121 |   rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));"
      .into(),
    "    |                                       ^^^^ method not found".into(),
    String::new(),
    "error: could not compile `mikage-ui` (lib) due to 1 previous error".into(),
    format!("{prompt}npm run dev --prefix www"),
    String::new(),
    "  VITE v6.0.3  ready in 412 ms".into(),
    String::new(),
    "  ➜  Local:   http://localhost:5173/".into(),
    "  ➜  Network: use --host to expose".into(),
  ];

  let later = (1..=24)
    .map(|n| format!("  [vite] hmr update /src/App.tsx (x{n})"))
    .collect::<Vec<String>>();

  let local = earlier
    .iter()
    .position(|line| line.contains("Local:"))
    .unwrap();

  let error = earlier
    .iter()
    .position(|line| line.starts_with("error[E0599]"))
    .unwrap();

  let link = Hyperlink::detect(&earlier[local])
    .into_iter()
    .next()
    .unwrap();

  let terminal = s
    .drawers
    .get_mut(&thread)
    .unwrap()
    .terminal_mut(id)
    .unwrap();

  terminal.resize([1200.0, Drawer::HEIGHT - 1.0], Terminal::CELL_WIDTH);

  terminal.feed(&format!("{}\r\n", earlier.join("\r\n")));

  terminal.feed(&format!("{}\r\n", later[..12].join("\r\n")));

  terminal.scroll(Terminal::CELL_HEIGHT * 14.0);

  terminal.feed(&format!("{}\r\n{prompt}", later[12..].join("\r\n")));

  terminal.selection = Some(Region {
    anchor: Point {
      col: 0,
      line: error,
    },
    head: Point {
      col: 56,
      line: error + 1,
    },
  });

  terminal.link = Some(TerminalLink {
    hyperlink: link,
    line: local,
  });
}

pub(crate) fn terminal_split(s: &mut State) {
  terminal(s);

  s.open_terminal(Some(Split::SideBySide)).unwrap();
}
