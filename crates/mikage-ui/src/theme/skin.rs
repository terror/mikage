use super::*;

#[derive(Clone)]
pub(crate) struct Skin {
  pub(crate) id: String,
  pub(crate) looks: Vec<&'static Look>,
  pub(crate) name: String,
}

impl Skin {
  pub(crate) fn look(&self, tone: Tone) -> Option<&'static Look> {
    self
      .looks
      .iter()
      .copied()
      .find(|look| look.palette.tone == tone)
  }

  pub(crate) fn new(
    id: impl Into<String>,
    name: impl Into<String>,
    looks: impl IntoIterator<Item = Look>,
  ) -> Self {
    Self {
      id: id.into(),
      looks: looks
        .into_iter()
        .map(|look| &*Box::leak(Box::new(look)))
        .collect(),
      name: name.into(),
    }
  }

  pub(crate) fn sample(&self, tone: Tone) -> Option<&'static Look> {
    self.look(tone).or_else(|| self.looks.first().copied())
  }
}
