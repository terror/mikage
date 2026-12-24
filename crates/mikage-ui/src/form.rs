use super::*;

pub(crate) trait Form {
  fn phase_mut(&mut self) -> Option<&mut FormPhase>;

  fn settle(&mut self, command: &Command, refusal: Option<&str>) -> Settled {
    self
      .phase_mut()
      .map_or(Settled::NotMine, |phase| phase.settle(command, refusal))
  }

  fn submission(&self, s: &State) -> Result<Submission, String>;
}
