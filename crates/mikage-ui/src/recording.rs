use super::*;

#[derive(Default)]
pub(crate) struct Recording(Arc<Recorder>);

impl Recording {
  pub(crate) fn new(state: &mut State) -> Self {
    let recording = Self::default();

    state.connection = Connection::Live(recording.remote());

    recording
  }

  pub(crate) fn remote(&self) -> Arc<Recorder> {
    self.0.clone()
  }

  #[track_caller]
  pub(crate) fn requests(&self, expected: impl IntoIterator<Item = Request>) {
    assert_eq!(
      self.0.take(),
      expected.into_iter().collect::<Vec<Request>>(),
    );
  }
}

impl Drop for Recording {
  fn drop(&mut self) {
    if !std::thread::panicking() {
      assert_eq!(
        self.0.take(),
        [],
        "the app sent requests the test did not name",
      );
    }
  }
}
