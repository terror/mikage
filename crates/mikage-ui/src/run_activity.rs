use super::*;

#[derive(Debug, Default)]
pub(crate) struct RunActivity {
  asked: HashMap<ApprovalId, i64>,
  ending: HashSet<SessionId>,
  rewinding: HashSet<RunId>,
  stopping: HashMap<RunId, i64>,
  streams: HashMap<RunId, Transcript>,
  tails: HashMap<ThreadId, Vec<String>>,
  viewing: HashSet<RunId>,
}

impl RunActivity {
  pub(crate) const STOP_TIMEOUT: i64 = 10_000;

  pub(crate) fn ask(&mut self, approval: ApprovalId, at: i64) {
    self.asked.insert(approval, at);
  }

  pub(crate) fn asked(&self, approval: ApprovalId) -> Option<i64> {
    self.asked.get(&approval).copied()
  }

  pub(crate) fn disconnect(&mut self) {
    self.viewing.clear();
  }

  pub(crate) fn end(&mut self, session: SessionId) {
    self.ending.insert(session);
  }

  pub(crate) fn ended(&mut self, session: SessionId) {
    self.ending.remove(&session);
  }

  pub(crate) fn ending(&self, session: SessionId) -> bool {
    self.ending.contains(&session)
  }

  pub(crate) fn forget(&mut self, model: &mikage_protocol::State) {
    let run = |id: &RunId| model.runs().contains_key(id);

    self
      .asked
      .retain(|id, _| model.approvals().contains_key(id));
    self.ending.retain(|id| model.sessions().contains_key(id));
    self.rewinding.retain(run);
    self.stopping.retain(|id, _| run(id));
    self.streams.retain(|id, _| run(id));
    self.tails.retain(|id, _| model.threads().contains_key(id));
    self.viewing.retain(run);
  }

  pub(crate) fn ignored(&self, run: RunId, now: i64) -> bool {
    self
      .stopping
      .get(&run)
      .is_some_and(|at| now - at >= Self::STOP_TIMEOUT)
  }

  pub(crate) fn push(&mut self, run: RunId, event: AgentEvent) {
    self.streams.entry(run).or_default().push(event);
  }

  pub(crate) fn record(&mut self, event: &Event) {
    if let Some(run) = event.ends_run() {
      self.stopped(run);
      self.streams.remove(&run);
    }

    if let Event::SessionEnded { id } = event {
      self.ended(*id);
    }

    if let Event::WorktreeAdded { thread, .. }
    | Event::WorktreeCancelled { thread }
    | Event::WorktreeFailed { thread, .. }
    | Event::WorktreeSetup { thread, .. } = event
    {
      self.tails.remove(thread);
    }
  }

  pub(crate) fn rewind(&mut self, run: RunId) {
    self.rewinding.insert(run);
  }

  pub(crate) fn rewound(&mut self, run: RunId) -> bool {
    self.rewinding.remove(&run)
  }

  pub(crate) fn set_tail(&mut self, thread: ThreadId, lines: Vec<String>) {
    self.tails.insert(thread, lines);
  }

  pub(crate) fn stop(&mut self, run: RunId, now: i64) {
    self.stopping.insert(run, now);
  }

  pub(crate) fn stopped(&mut self, run: RunId) {
    self.stopping.remove(&run);
  }

  pub(crate) fn stopping(&self, run: RunId, now: i64) -> bool {
    self
      .stopping
      .get(&run)
      .is_some_and(|at| now - at < Self::STOP_TIMEOUT)
  }

  pub(crate) fn stream(&mut self, run: RunId, transcript: Transcript) {
    self.streams.insert(run, transcript);
  }

  pub(crate) fn tail(&self, thread: ThreadId) -> Option<&[String]> {
    self.tails.get(&thread).map(Vec::as_slice)
  }

  pub(crate) fn transcript<'a>(
    &'a self,
    id: RunId,
    run: &'a Run,
  ) -> &'a Transcript {
    self.streams.get(&id).unwrap_or(&run.transcript)
  }

  pub(crate) fn unview(&mut self, run: RunId) {
    self.viewing.remove(&run);
  }

  pub(crate) fn view(&mut self, run: RunId) -> bool {
    self.viewing.insert(run)
  }
}
