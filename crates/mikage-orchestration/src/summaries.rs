use super::*;

#[derive(Default)]
pub(crate) struct Summaries(Mutex<HashMap<RunId, Summarizing>>);

impl Summaries {
  pub(crate) fn dequeue(&self, run: RunId) {
    self.0.lock().unwrap().entry(run).or_default().dequeue();
  }

  pub(crate) fn enqueue(&self, run: RunId) -> bool {
    self.0.lock().unwrap().entry(run).or_default().enqueue()
  }

  pub(crate) fn request(&self, run: RunId) -> bool {
    self.0.lock().unwrap().entry(run).or_default().request()
  }
}
