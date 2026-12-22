use super::*;

#[derive(Default)]
pub(crate) struct Recorder(Mutex<Vec<Request>>);

impl Recorder {
  pub(crate) fn take(&self) -> Vec<Request> {
    mem::take(&mut *self.0.lock().unwrap())
  }
}

impl Remote for Recorder {
  fn address(&self) -> String {
    "foo".into()
  }

  fn request(&self, request: Request, _: Outbox) {
    self.0.lock().unwrap().push(request);
  }
}
