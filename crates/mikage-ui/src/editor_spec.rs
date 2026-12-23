use super::*;

pub(crate) struct EditorSpec {
  pub(crate) apps: &'static [&'static str],
  pub(crate) arguments: &'static [&'static str],
  pub(crate) jump: Jump,
  pub(crate) name: &'static str,
}

impl EditorSpec {
  pub(crate) fn arguments(self, arguments: &'static [&'static str]) -> Self {
    Self { arguments, ..self }
  }

  pub(crate) fn new(
    name: &'static str,
    apps: &'static [&'static str],
    jump: Jump,
  ) -> Self {
    Self {
      apps,
      arguments: &[],
      jump,
      name,
    }
  }
}
