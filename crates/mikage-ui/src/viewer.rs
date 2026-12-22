use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Viewer {
  pub(crate) images: Vec<Attachment>,
  pub(crate) index: usize,
}

impl Viewer {
  pub(crate) fn image(&self) -> &Attachment {
    &self.images[self.index]
  }

  pub(crate) fn step(&mut self, forward: bool) {
    let len = self.images.len();

    let offset = if forward { 1 } else { len - 1 };

    self.index = (self.index + offset) % len;
  }
}
