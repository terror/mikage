use super::*;

#[cfg(test)]
use self::testing::{point, region, terminal};

mod encode;
mod link;
mod render;
mod selection;
#[cfg(test)]
mod testing;

pub(crate) struct Terminal {
  area: Option<[f32; 2]>,
  pub(crate) id: u32,
  pub(crate) link: Option<TerminalLink>,
  press: Option<Point>,
  pty: Option<Pty>,
  pub(crate) selection: Option<Region>,
  pub(crate) unseen: bool,
  vt: Vt,
  wheel: f32,
}

impl Terminal {
  pub(crate) const CELL_HEIGHT: f32 = 18.0;

  pub(crate) const CELL_WIDTH: f32 = 7.2;

  pub(crate) const PADDING: f32 = 4.0;

  pub(crate) fn bottom(&mut self) {
    self.vt.bottom();
    self.unseen = false;
  }

  pub(crate) fn busy(&self) -> bool {
    self.pty.as_ref().is_some_and(Pty::busy)
  }

  pub(crate) fn canned(id: u32, output: &str) -> Self {
    let mut terminal = Self::new(id);

    terminal.feed(output);

    terminal
  }

  fn cells(length: f32, cell: f32) -> u16 {
    let count = ((length - 2.0 * Self::PADDING) / cell)
      .floor()
      .clamp(1.0, f32::from(u16::MAX));

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = count as u16;

    count
  }

  pub(crate) fn clear(&mut self) {
    self.selection = None;

    self.link = None;

    self.bottom();

    if self.vt.alternate() {
      return;
    }

    let (row, _) = self.vt.cursor();

    let scroll = if row > 0 {
      format!("\x1b[{row}S\x1b[{row}A")
    } else {
      String::new()
    };

    self.process(format!("{scroll}\x1b[3J").as_bytes());
  }

  pub(crate) fn exited(&self) -> bool {
    self.pty.as_ref().is_some_and(Pty::exited)
  }

  pub(crate) fn feed(&mut self, output: &str) {
    self.process(output.as_bytes());
  }

  fn new(id: u32) -> Self {
    Self {
      area: None,
      id,
      link: None,
      press: None,
      pty: None,
      selection: None,
      unseen: false,
      vt: Vt::new(),
      wheel: 0.0,
    }
  }

  fn process(&mut self, bytes: &[u8]) {
    let reply = self.vt.process(bytes);

    if !reply.is_empty() {
      self.write(&reply);
    }

    if self.vt.scrollback() > 0 {
      self.unseen = true;
    }
  }

  pub(crate) fn pump(&mut self) -> bool {
    let Some(pty) = &mut self.pty else {
      return false;
    };

    let output = pty.read();

    if output.is_empty() {
      return false;
    }

    self.process(&output);

    true
  }

  pub(crate) fn refit(&mut self, cell: f32) -> bool {
    self.area.is_some_and(|area| self.resize(area, cell))
  }

  pub(crate) fn resize(&mut self, area: [f32; 2], cell: f32) -> bool {
    self.area = Some(area);

    let [width, height] = area;

    let grid = Grid {
      cols: Self::cells(width, cell),
      rows: Self::cells(height, Self::CELL_HEIGHT),
    };

    if self.vt.size() == grid {
      return false;
    }

    let offset = self.vt.scrollback();

    self.vt.resize(grid, cell);

    self.vt.set_scrollback(offset);

    if let Some(pty) = &self.pty {
      pty.resize(grid);
    }

    true
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn spawn(
    id: u32,
    cwd: &Utf8Path,
    waker: Option<Waker>,
  ) -> Result<Self> {
    let terminal = Self::new(id);

    Ok(Self {
      pty: Some(Pty::spawn(cwd, terminal.vt.size(), waker)?),
      ..terminal
    })
  }

  fn top(&self) -> usize {
    self.vt.top()
  }

  fn write(&mut self, bytes: &[u8]) {
    if let Some(pty) = &mut self.pty {
      pty.write(bytes);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[cfg(not(target_arch = "wasm32"))]
  fn spawned() -> (Terminal, mpsc::Receiver<()>) {
    let (sender, receiver) = mpsc::channel();

    let terminal = Terminal::spawn(
      1,
      Utf8Path::new(env!("CARGO_MANIFEST_DIR")),
      Some(Arc::new(move || {
        sender.send(()).ok();
      })),
    )
    .unwrap();

    (terminal, receiver)
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn wait(
    terminal: &mut Terminal,
    wakes: &mpsc::Receiver<()>,
    done: impl Fn(&Terminal) -> bool,
  ) {
    wakes
      .iter()
      .find(|()| {
        terminal.pump();
        done(terminal)
      })
      .unwrap();
  }

  #[cfg(not(target_arch = "wasm32"))]
  #[test]
  fn busy() {
    let (mut terminal, wakes) = spawned();

    assert!(!terminal.busy());

    terminal.key(&KeyEvent {
      key: Key::Text(
        "sh -c \"printf '%s%s\\n' foo bar; exec sleep 5\"\r".into(),
      ),
      mods: Mods::default(),
    });

    wait(&mut terminal, &wakes, |terminal| {
      terminal
        .render(&Theme::new(true, false), false)
        .0
        .lines()
        .any(|line| line == "foobar")
    });

    assert!(terminal.busy());

    assert!(!Terminal::canned(1, "").busy());
  }

  #[test]
  fn clear() {
    let mut terminal = terminal("foo\r\nbar\r\nbaz");

    terminal.selection = Some(region((0, 0), (0, 2)));

    terminal.clear();

    assert_eq!(
      (
        terminal.render(&Theme::new(true, false), false).0,
        terminal.selection,
        terminal.vt.history(),
        terminal.top(),
      ),
      ("baz \n".into(), None, 0, 2),
    );

    terminal.selection = Some(region((0, 0), (2, 9)));

    assert_eq!(terminal.selected().as_deref(), Some("baz"));

    let mut other = self::terminal("foo");

    other.clear();

    assert_eq!(other.render(&Theme::new(true, false), false).0, "foo \n");
  }

  #[test]
  fn resize() {
    let mut terminal = Terminal::canned(1, "");

    assert!(!terminal.refit(8.0));

    assert!(terminal.resize([80.0, 44.0], 7.2));

    assert!(!terminal.resize([80.0, 44.0], 7.2));

    terminal.feed("foo\r\nbar\r\nbaz");

    terminal.scrolled(Terminal::CELL_HEIGHT);

    assert_eq!(terminal.vt.size(), Grid { cols: 10, rows: 2 });

    assert!(terminal.refit(8.0));

    assert_eq!(
      (terminal.vt.size(), terminal.vt.scrollback()),
      (Grid { cols: 9, rows: 2 }, 1),
    );

    assert!(terminal.resize([0.0, 0.0], 7.2));

    assert_eq!(terminal.vt.size(), Grid { cols: 1, rows: 1 });
  }

  #[cfg(not(target_arch = "wasm32"))]
  #[test]
  fn spawn() {
    let dir = tempfile::tempdir().unwrap();

    let missing = Utf8Path::from_path(dir.path()).unwrap().join("foo");

    assert_eq!(
      Terminal::spawn(1, &missing, None)
        .err()
        .unwrap()
        .to_string(),
      format!("failed to start a shell in `{missing}`: no such directory"),
    );

    let (mut terminal, wakes) = spawned();

    terminal.key(&KeyEvent {
      key: Key::Text("printf 'foo%s\\n' bar; exit\r".into()),
      mods: Mods::default(),
    });

    wait(&mut terminal, &wakes, Terminal::exited);

    let output = terminal.render(&Theme::new(true, false), false).0;

    assert!(output.lines().any(|line| line == "foobar"), "{output}");
  }
}
