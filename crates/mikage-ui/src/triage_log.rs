use super::*;

#[derive(Debug, Default)]
pub(crate) struct TriageLog {
  outcome: Option<Outcome>,
  undo: Option<Timed<Undo>>,
}

impl TriageLog {
  pub(crate) fn begin(&mut self, outcome: Outcome) {
    self.outcome = Some(outcome);
  }

  pub(crate) fn expire(&mut self, now: i64, tx: &mut Tx) -> bool {
    Timed::expire(&mut self.undo, now, tx)
  }

  pub(crate) fn offer(&mut self, undo: Undo, now: i64) {
    self.undo = Some(Timed::new(undo, now, Undo::DURATION));
  }

  pub(crate) fn settle(
    &mut self,
    command: &Command,
    refusal: Option<&str>,
  ) -> Option<String> {
    if refusal.is_some()
      && let Command::ArchiveThread { thread, .. }
      | Command::PinThread { thread, .. }
      | Command::SnoozeThread { thread, .. } = command
    {
      self.undo = self
        .undo
        .take()
        .and_then(|undo| undo.and_then(|undo| undo.without(*thread)));
    }

    let outcome = self.outcome.as_mut()?;

    let report = outcome
      .settle(command, refusal)
      .then(|| outcome.report())
      .flatten();

    self.outcome.take_if(|outcome| outcome.finished());

    report
  }

  pub(crate) fn undo(&mut self, now: i64) -> Option<Undo> {
    self
      .undo
      .take_if(|undo| undo.get(now).is_some())
      .map(Timed::into_value)
  }

  pub(crate) fn undoing(&self, now: i64) -> Option<&Undo> {
    self.undo.as_ref().and_then(|undo| undo.get(now))
  }
}
