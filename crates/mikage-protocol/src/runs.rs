use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Runs {
  runs: BTreeMap<RunId, Run>,
  threads: BTreeMap<ThreadId, Vec<RunId>>,
}

impl Runs {
  pub(crate) fn all(&self) -> &BTreeMap<RunId, Run> {
    &self.runs
  }

  pub(crate) fn get_mut(&mut self, id: RunId) -> Option<&mut Run> {
    self.runs.get_mut(&id)
  }

  pub(crate) fn insert(&mut self, id: RunId, run: Run) {
    self.threads.entry(run.thread).or_default().push(id);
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

  pub(crate) fn place(
    &mut self,
    thread: ThreadId,
    id: RunId,
    before: Option<RunId>,
  ) {
    let Some(ids) = self.threads.get_mut(&thread) else {
      return;
    };

    ids.retain(|run| *run != id);

    let index = before
      .and_then(|before| ids.iter().position(|run| *run == before))
      .unwrap_or(ids.len());

    ids.insert(index, id);
  }

  pub(crate) fn position(&self, thread: ThreadId, id: RunId) -> Option<usize> {
    self.threads.get(&thread)?.iter().position(|run| *run == id)
  }

  pub(crate) fn remove(&mut self, thread: ThreadId) {
    for id in self.threads.remove(&thread).unwrap_or_default() {
      self.runs.remove(&id);
    }
  }

  pub(crate) fn rewind(&mut self, thread: ThreadId, from: RunId) {
    let later = self
      .threads
      .get(&thread)
      .into_iter()
      .flatten()
      .skip_while(|id| **id != from);

    for id in later {
      if let Some(run) = self.runs.get_mut(id) {
        run.rewound = true;
      }
    }
  }

  pub(crate) fn start(&mut self, thread: ThreadId, id: RunId) {
    let Some(ids) = self.threads.get_mut(&thread) else {
      return;
    };

    let queued = ids
      .iter()
      .position(|other| self.runs[other].state == RunState::Queued);

    let position = ids.iter().position(|other| *other == id);

    if let Some((queued, position)) = queued.zip(position) {
      ids[queued..=position].rotate_right(1);
    }
  }
}
