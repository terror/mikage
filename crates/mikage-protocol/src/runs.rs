use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Runs {
  runs: BTreeMap<RunId, Run>,
  threads: BTreeMap<ThreadId, BTreeSet<RunId>>,
}

impl Runs {
  pub(crate) fn all(&self) -> &BTreeMap<RunId, Run> {
    &self.runs
  }

  pub(crate) fn get_mut(&mut self, id: RunId) -> Option<&mut Run> {
    self.runs.get_mut(&id)
  }

  pub(crate) fn insert(&mut self, id: RunId, run: Run) {
    self.threads.entry(run.thread).or_default().insert(id);
    self.runs.insert(id, run);
  }

  pub(crate) fn of(
    &self,
    thread: ThreadId,
  ) -> impl DoubleEndedIterator<Item = (RunId, &Run)> {
    self
      .threads
      .get(&thread)
      .into_iter()
      .flatten()
      .map(|id| (*id, &self.runs[id]))
  }

  pub(crate) fn remove(&mut self, thread: ThreadId) {
    for id in self.threads.remove(&thread).unwrap_or_default() {
      self.runs.remove(&id);
    }
  }

  pub(crate) fn rewind(&mut self, thread: ThreadId, from: RunId) {
    let Some(ids) = self.threads.get(&thread) else {
      return;
    };

    for id in ids.range(from..) {
      if let Some(run) = self.runs.get_mut(id) {
        run.rewound = true;
      }
    }
  }
}
