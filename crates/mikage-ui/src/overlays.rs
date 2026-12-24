use super::*;

#[derive(Debug, Default)]
pub(crate) struct Overlays {
  pub(crate) dialog: Option<Dialog>,
  modal: Option<Modal>,
  pub(crate) palette: Option<CommandPalette>,
  pub(crate) popover: Option<Popover>,
}

impl Overlays {
  pub(crate) fn clear(&mut self) {
    self.close_modal();

    self.dialog.take_if(|dialog| !dialog.typed());
    self.palette = None;
    self.popover = None;
  }

  fn close_modal(&mut self) -> bool {
    match self.modal.take() {
      Some(Modal::Settings(_) | Modal::Usage(_)) => true,
      Some(Modal::Viewer(mut viewer)) => {
        viewer.stop();
        true
      }
      None => false,
    }
  }

  pub(crate) fn close_top(&mut self) {
    if self.dialog.take().is_none()
      && self.palette.take().is_none()
      && !self.close_modal()
    {
      self.popover = None;
    }
  }

  pub(crate) fn form_mut<T: DialogForm>(&mut self) -> Option<&mut T> {
    self.dialog.as_mut().and_then(T::of)
  }

  pub(crate) fn front(
    &self,
    sheet: Visibility,
    hosts: impl Fn(Host) -> bool,
  ) -> Option<Layer> {
    let Self {
      dialog,
      modal,
      palette,
      popover,
    } = self;

    if dialog.is_some() {
      return Some(Layer::Dialog);
    }

    if palette.is_some() {
      return Some(Layer::Palette);
    }

    if modal.is_some() {
      return Some(Layer::Modal);
    }

    if sheet == Visibility::Shown {
      return Some(Layer::Sheet);
    }

    popover
      .as_ref()
      .filter(|popover| hosts(popover.host()))
      .map(Popover::layer)
  }

  pub(crate) fn modal(&self) -> Option<&Modal> {
    self.modal.as_ref()
  }

  pub(crate) fn modal_mut(&mut self) -> Option<&mut Modal> {
    self.modal.as_mut()
  }

  pub(crate) fn open(&mut self, modal: Modal) {
    self.close_modal();

    self.modal = Some(modal);
  }
}
