use super::*;

#[derive(Default)]
pub(crate) struct Styles {
  alternate: bool,
  pub(crate) current: Style,
  saved: [Style; 2],
}

impl Styles {
  fn restore(&mut self) {
    self.current = self.saved[usize::from(self.alternate)].clone();
  }

  fn save(&mut self) {
    self.saved[usize::from(self.alternate)] = self.current.clone();
  }

  pub(crate) fn saved(&self) -> &Style {
    &self.saved[0]
  }
}

impl Perform for Styles {
  fn csi_dispatch(
    &mut self,
    params: &Params,
    intermediates: &[u8],
    _ignore: bool,
    action: char,
  ) {
    match (intermediates, action) {
      ([], 'm') => self.current.apply(params),
      ([], 's') => self.save(),
      ([], 'u') => self.restore(),
      ([b'!'], 'p') => {
        self.current = Style::default();
        self.saved[usize::from(self.alternate)] = Style::default();
      }
      ([b'?'], 'h') => {
        for param in params {
          match param {
            [47 | 1047] => self.alternate = true,
            [1048] => self.save(),
            [1049] => {
              self.alternate = false;
              self.save();
              self.alternate = true;
            }
            _ => {}
          }
        }
      }
      ([b'?'], 'l') => {
        for param in params {
          match param {
            [47 | 1047] => self.alternate = false,
            [1048] => self.restore(),
            [1049] => {
              self.alternate = false;
              self.restore();
            }
            _ => {}
          }
        }
      }
      _ => {}
    }
  }

  fn esc_dispatch(&mut self, intermediates: &[u8], _ignore: bool, byte: u8) {
    match (intermediates, byte) {
      ([], b'7') => self.save(),
      ([], b'8') => self.restore(),
      ([], b'c') => *self = Self::default(),
      _ => {}
    }
  }
}
