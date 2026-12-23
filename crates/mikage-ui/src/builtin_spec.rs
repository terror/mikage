use super::*;

pub(crate) struct BuiltinSpec {
  pub(crate) argument: Option<&'static str>,
  pub(crate) description: &'static str,
  pub(crate) name: &'static str,
  pub(crate) rival: Rival,
}

impl BuiltinSpec {
  pub(crate) fn argument(self, argument: &'static str) -> Self {
    Self {
      argument: Some(argument),
      ..self
    }
  }

  pub(crate) fn new(name: &'static str, description: &'static str) -> Self {
    Self {
      argument: None,
      description,
      name,
      rival: Rival::Replaced,
    }
  }

  pub(crate) fn rival(self, rival: Rival) -> Self {
    Self { rival, ..self }
  }
}
