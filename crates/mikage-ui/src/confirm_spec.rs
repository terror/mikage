use {super::*, component::dialog::CONFIRM};

pub(crate) struct ConfirmSpec {
  pub(crate) action: &'static str,
  pub(crate) body: String,
  pub(crate) dismiss: &'static str,
  pub(crate) key: &'static str,
  pub(crate) title: String,
  pub(crate) variant: ButtonVariant,
  pub(crate) width: f32,
}

impl ConfirmSpec {
  pub(crate) fn dismiss(self, dismiss: &'static str) -> Self {
    Self { dismiss, ..self }
  }

  pub(crate) fn new(
    key: &'static str,
    title: String,
    body: impl Into<String>,
    action: &'static str,
  ) -> Self {
    Self {
      action,
      body: body.into(),
      dismiss: "Cancel",
      key,
      title,
      variant: ButtonVariant::Danger,
      width: CONFIRM,
    }
  }

  pub(crate) fn primary(self) -> Self {
    Self {
      variant: ButtonVariant::Primary,
      ..self
    }
  }

  pub(crate) fn width(self, width: f32) -> Self {
    Self { width, ..self }
  }
}
