use {
  super::*,
  rune::{Env, PopupEntry, Runtime},
};

pub(crate) struct TestApp {
  recording: Recording,
  pub(crate) runtime: Runtime<State>,
}

impl TestApp {
  #[track_caller]
  pub(crate) fn absent(&mut self, key: &str) -> &mut Self {
    assert_eq!(self.runtime.find(key), None, "`{key}` is shown");
    self
  }

  #[track_caller]
  fn capture(&mut self, key: Key, mods: Mods, expected: bool) -> &mut Self {
    let event = KeyEvent { key, mods };

    let mut handled = false;

    self
      .runtime
      .update(|s, tx| handled = view::key(s, &event, tx));

    assert_eq!(handled, expected, "{event:?}");

    self.frame()
  }

  #[track_caller]
  pub(crate) fn center(&self, path: &str) -> (f32, f32) {
    let [x, y, width, height] = self
      .runtime
      .elements()
      .into_iter()
      .find(|element| element.path.ends_with(path))
      .unwrap()
      .rect;

    (x + width / 2.0, y + height / 2.0)
  }

  #[track_caller]
  pub(crate) fn chord(&mut self, chord: Chord) -> &mut Self {
    self.takes(chord.key.key(), chord.mods())
  }

  #[track_caller]
  pub(crate) fn command(&mut self, c: char) -> &mut Self {
    self.chord(Chord::command(c))
  }

  pub(crate) fn composed(&self) -> &str {
    &self.state().composed().text.text
  }

  #[track_caller]
  pub(crate) fn error(&mut self, expected: &str) -> &mut Self {
    assert_eq!(self.runtime.state.error.take().as_deref(), Some(expected));
    self.frame()
  }

  pub(crate) fn event(&mut self, event: Event) -> &mut Self {
    self.update(|s, _| s.deliver(event))
  }

  pub(crate) fn frame(&mut self) -> &mut Self {
    self.runtime.invalidate();
    self.runtime.frame(1.0 / 60.0);
    self
  }

  #[track_caller]
  pub(crate) fn ignores(&mut self, key: Key, mods: Mods) -> &mut Self {
    self.capture(key, mods, false)
  }

  #[track_caller]
  pub(crate) fn in_view(&mut self, scope: &str, key: &str) -> &mut Self {
    let (_, y) = self.runtime.find(key).unwrap();

    let [_, top, _, height] = self.rect(scope);

    assert!(top < y && y < top + height, "{y}");

    self
  }

  #[track_caller]
  pub(crate) fn key(&mut self, key: Key) -> &mut Self {
    self.takes(key, Mods::default())
  }

  #[track_caller]
  pub(crate) fn menu(&mut self, expected: &[&str]) -> &mut Self {
    let menu = self.runtime.popup_menu().expect("no menu is open");

    assert_eq!(
      menu
        .entries()
        .iter()
        .map(|entry| match entry {
          PopupEntry::Item(item) if item.checked => {
            format!("✓ {}", item.title())
          }
          PopupEntry::Item(item) => item.title().to_owned(),
          PopupEntry::Submenu { title, .. } => title.clone(),
          PopupEntry::Separator => "-".into(),
          entry => panic!("unexpected menu entry: {entry:?}"),
        })
        .collect::<Vec<String>>(),
      expected,
    );

    self
  }

  pub(crate) fn message(&mut self, message: Message) -> &mut Self {
    self.update(|s, tx| {
      s.sender.send(message).unwrap();
      s.poll(0.0, tx);
    })
  }

  #[track_caller]
  pub(crate) fn pick(&mut self, id: impl Display) -> &mut Self {
    self.runtime.resolve_popup(Some(&id.to_string())).unwrap();
    self.frame()
  }

  pub(crate) fn poll(&mut self) -> &mut Self {
    self.update(|s, tx| {
      s.poll(0.0, tx);
    })
  }

  #[track_caller]
  pub(crate) fn press(&mut self, key: impl Display) -> &mut Self {
    self.runtime.click(&key.to_string());
    self
  }

  #[track_caller]
  pub(crate) fn project(&self, name: &str) -> ProjectId {
    *self
      .state()
      .model
      .projects()
      .iter()
      .find(|(_, project)| project.name == name)
      .unwrap()
      .0
  }

  #[track_caller]
  pub(crate) fn rect(&self, key: &str) -> [f32; 4] {
    self
      .runtime
      .elements()
      .into_iter()
      .find(|element| element.key.as_deref() == Some(key))
      .unwrap()
      .rect
  }

  pub(crate) fn reply(
    &mut self,
    command: Command,
    result: Result<Response, String>,
  ) -> &mut Self {
    self.update(|s, _| s.receive(Message::Reply { command, result }, 0))
  }

  #[track_caller]
  pub(crate) fn requests(
    &mut self,
    expected: impl IntoIterator<Item = Request>,
  ) -> &mut Self {
    self.recording.requests(expected);
    self
  }

  #[track_caller]
  pub(crate) fn says(&mut self, text: &str) -> &mut Self {
    assert!(
      self
        .runtime
        .elements()
        .iter()
        .any(|element| element.text.as_deref() == Some(text)),
      "`{text}` is not shown",
    );

    self
  }

  pub(crate) fn scene(scene: impl FnOnce(&mut State)) -> Self {
    Self::sized((1100.0, 720.0), scene)
  }

  #[track_caller]
  pub(crate) fn secondary(&mut self, key: impl Display) -> &mut Self {
    let key = key.to_string();

    let Some((x, y)) = self.runtime.find(&key) else {
      panic!("`{key}` is not shown");
    };

    self.runtime.secondary_down(x, y);
    self.runtime.secondary_up(x, y);
    self.frame()
  }

  #[track_caller]
  pub(crate) fn shown(&mut self, key: &str) -> &mut Self {
    assert_ne!(self.runtime.find(key), None, "`{key}` is not shown");
    self
  }

  pub(crate) fn sized(
    size: (f32, f32),
    scene: impl FnOnce(&mut State),
  ) -> Self {
    let mut state = State::staged(scene);

    let recording = Recording::new(&mut state);

    let mut runtime = Runtime::new(
      state,
      view::view,
      size,
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.hooks.on_key_capture = Some(view::key);

    runtime.frame(0.0);

    Self { recording, runtime }
  }

  pub(crate) fn state(&self) -> &State {
    &self.runtime.state
  }

  #[track_caller]
  pub(crate) fn takes(&mut self, key: Key, mods: Mods) -> &mut Self {
    self.capture(key, mods, true)
  }

  pub(crate) fn tap(&mut self, x: f32, y: f32) -> &mut Self {
    self.runtime.pointer_down(x, y);
    self.runtime.pointer_up(x, y);
    self.frame()
  }

  pub(crate) fn texts(&self, path: &str) -> Vec<String> {
    self
      .runtime
      .elements()
      .into_iter()
      .filter(|element| element.path.contains(path))
      .filter_map(|element| element.text)
      .collect()
  }

  pub(crate) fn types(&mut self, key: Key, mods: Mods) -> &mut Self {
    let event = KeyEvent { key, mods };

    self.runtime.key(event.clone());
    self.runtime.key_up(event);

    self.frame()
  }

  pub(crate) fn update(
    &mut self,
    f: impl FnOnce(&mut State, &mut Tx),
  ) -> &mut Self {
    self.runtime.update(f);
    self.frame()
  }

  pub(crate) fn write(&mut self, text: &str) -> &mut Self {
    self.types(Key::Text(text.into()), Mods::default())
  }
}

impl Drop for TestApp {
  fn drop(&mut self) {
    if std::thread::panicking() {
      return;
    }

    assert_eq!(
      self.runtime.state.error, None,
      "the app showed an error the test did not name",
    );
  }
}
