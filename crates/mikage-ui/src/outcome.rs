use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Outcome {
  bulk: Bulk,
  outstanding: Vec<Command>,
  reason: Option<String>,
  refused: usize,
  total: usize,
}

impl Outcome {
  pub(crate) fn finished(&self) -> bool {
    self.outstanding.is_empty()
  }

  pub(crate) fn new(bulk: Bulk, commands: Vec<Command>) -> Self {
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

    if self.total == 1 {
      return Some(reason.clone());
    }

    Some(format!(
      "Could not {} {} of {} threads: {reason}",
      self.bulk.label().to_lowercase(),
      self.refused,
      self.total,
    ))
  }

  pub(crate) fn settle(
    &mut self,
    command: &Command,
    refusal: Option<&String>,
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
      self.reason.get_or_insert_with(|| refusal.clone());
    }

    true
  }
}
