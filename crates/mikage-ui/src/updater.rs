use super::*;

pub(crate) trait Updater {
  fn cancel(&mut self);

  fn download(&mut self, version: Version);

  fn leaving(&mut self) -> bool;

  fn poll(&mut self) -> Option<Updates>;

  #[cfg_attr(target_arch = "wasm32", expect(dead_code))]
  fn quit(&mut self);

  fn restart(&mut self);
}
