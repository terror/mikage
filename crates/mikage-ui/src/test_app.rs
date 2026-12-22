use {
  super::*,
  rune::{Env, Runtime},
};

pub(crate) struct TestApp {
  requests: Arc<Mutex<Vec<Request>>>,
  runtime: Runtime<State>,
}

impl TestApp {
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

  fn frame(&mut self) -> &mut Self {
    self.runtime.invalidate();
    self.runtime.frame(1.0 / 60.0);
    self
  }

  #[track_caller]
  pub(crate) fn ignores(&mut self, key: Key, mods: Mods) -> &mut Self {
    self.capture(key, mods, false)
  }

  pub(crate) fn new(mut state: State) -> Self {
    let requests = state::tests::recorded(&mut state);

    let mut runtime = Runtime::new(
      state,
      view::view,
      (1100.0, 720.0),
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.frame(0.0);

    Self { requests, runtime }
  }

  #[track_caller]
  pub(crate) fn requests(
    &mut self,
    expected: impl IntoIterator<Item = Request>,
  ) -> &mut Self {
    assert_eq!(
      mem::take(&mut *self.requests.lock().unwrap()),
      expected.into_iter().collect::<Vec<Request>>(),
    );
    self
  }

  pub(crate) fn scene(scene: fn(&mut State)) -> Self {
    let mut state = State::new();

    scene(&mut state);

    Self::new(state)
  }

  pub(crate) fn state(&self) -> &State {
    &self.runtime.state
  }

  #[track_caller]
  pub(crate) fn takes(&mut self, key: Key, mods: Mods) -> &mut Self {
    self.capture(key, mods, true)
  }
}

impl Drop for TestApp {
  fn drop(&mut self) {
    if std::thread::panicking() {
      return;
    }

    assert_eq!(
      *self.requests.lock().unwrap(),
      [],
      "the app sent requests the test did not name",
    );

    assert_eq!(
      self.runtime.state.error, None,
      "the app showed an error the test did not name",
    );
  }
}
