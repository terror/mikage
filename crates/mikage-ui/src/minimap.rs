use super::*;

#[derive(Debug, Default)]
pub(crate) struct Minimap {
  pub(crate) jumped: Option<RunId>,
  pub(crate) peek: Option<Peek>,
  tops: HashMap<RunId, f32>,
  viewport: Range<f32>,
}

impl Minimap {
  pub(crate) const LEAD: f32 = space::SPACE_10;

  pub(crate) fn passed(&self, run: RunId) -> bool {
    self
      .tops
      .get(&run)
      .is_some_and(|top| *top <= self.viewport.start + Self::LEAD + 1.0)
  }

  pub(crate) fn place(&mut self, run: RunId, top: f32) -> bool {
    let before = (self.passed(run), self.shown(run));

    self.tops.insert(run, top);

    before != (self.passed(run), self.shown(run))
  }

  pub(crate) fn resize(&mut self, viewport: Range<f32>) {
    self.viewport = viewport;
  }

  pub(crate) fn shown(&self, run: RunId) -> bool {
    self
      .tops
      .get(&run)
      .is_some_and(|top| self.viewport.contains(top))
  }
}
