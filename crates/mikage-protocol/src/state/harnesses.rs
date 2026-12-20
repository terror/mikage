use super::*;

impl State {
  pub(super) fn harness_probed(
    &mut self,
    harness: &HarnessName,
    probe: &Probe,
  ) {
    self.harnesses.insert(harness.clone(), probe.clone());
  }
}
