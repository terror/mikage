use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Outcome {
  bulk: Option<Bulk>,
  outstanding: Vec<Command>,
  reason: Option<String>,
  refused: usize,
  total: usize,
}

impl Outcome {
  pub(crate) fn command(&self) -> Option<&Command> {
    self.outstanding.first()
  }

  pub(crate) fn finished(&self) -> bool {
    self.outstanding.is_empty()
  }

  pub(crate) fn new(bulk: Option<Bulk>, commands: Vec<Command>) -> Self {
    Self {
      bulk,
      reason: None,
      refused: 0,
      total: commands.len(),
      outstanding: commands,
    }
  }

  pub(crate) fn report(&self) -> Option<String> {
    let reason = self.reason.as_ref()?;

    let Some(bulk) = self.bulk.filter(|_| self.total > 1) else {
      return Some(reason.clone());
    };

    Some(format!(
      "Could not {} {} of {} threads: {reason}",
      bulk.label().to_lowercase(),
      self.refused,
      self.total,
    ))
  }

  pub(crate) fn settle(
    &mut self,
    command: &Command,
    refusal: Option<&str>,
  ) -> bool {
    let Some(index) = self
      .outstanding
      .iter()
      .position(|outstanding| outstanding == command)
    else {
      return false;
    };

    self.outstanding.remove(index);

    if let Some(refusal) = refusal {
      self.refused += 1;
      self.reason.get_or_insert_with(|| refusal.into());
    }

    true
  }
}

impl From<Command> for Outcome {
  fn from(command: Command) -> Self {
    Self::new(None, vec![command])
  }
}
