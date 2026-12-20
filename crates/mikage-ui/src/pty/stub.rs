use super::*;

pub(crate) enum Pty {}

impl Pty {
  pub(crate) fn busy(&self) -> bool {
    match *self {}
  }

  pub(crate) fn exited(&self) -> bool {
    match *self {}
  }

  pub(crate) fn read(&mut self) -> Vec<u8> {
    match *self {}
  }

  pub(crate) fn resize(&self, _: Grid) {
    match *self {}
  }

  pub(crate) fn write(&mut self, _: &[u8]) {
    match *self {}
  }
}
