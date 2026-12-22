#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Layer {
  Dialog,
  Inspector,
  Modal,
  Page,
  Palette,
  Picker,
  Popover,
  Sheet,
}
