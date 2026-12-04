use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Style(BTreeMap<Attribute, String>);

impl Style {
  pub(crate) fn apply(&mut self, params: &Params) {
    let mut params = params.iter();

    while let Some(param) = params.next() {
      match param {
        [0, ..] => self.0.clear(),
        [4, 0] => {
          self.0.remove(&Attribute::Underline);
        }
        [38 | 48 | 58] => {
          let Some(color) = Self::color(param[0], &mut params) else {
            return;
          };

          self.0.insert(Self::set(param[0]).unwrap(), color);
        }
        [code, ..] => {
          for attribute in Self::cleared(*code) {
            self.0.remove(attribute);
          }

          if let Some(attribute) = Self::set(*code) {
            self.0.insert(attribute, Self::join(param, ":"));
          }
        }
        [] => {}
      }
    }
  }

  fn cleared(code: u16) -> &'static [Attribute] {
    match code {
      22 => &[Attribute::Bold, Attribute::Dim],
      23 => &[Attribute::Italic],
      24 => &[Attribute::Underline],
      25 => &[Attribute::Blink],
      27 => &[Attribute::Reverse],
      28 => &[Attribute::Conceal],
      29 => &[Attribute::Strikethrough],
      39 => &[Attribute::Foreground],
      49 => &[Attribute::Background],
      55 => &[Attribute::Overline],
      59 => &[Attribute::UnderlineColor],
      _ => &[],
    }
  }

  fn color<'a>(
    code: u16,
    params: &mut impl Iterator<Item = &'a [u16]>,
  ) -> Option<String> {
    let (mode, count) = match params.next()? {
      [2] => (2, 3),
      [5] => (5, 1),
      _ => return None,
    };

    let mut color = vec![code, mode];

    for _ in 0..count {
      color.push(*params.next()?.first()?);
    }

    Some(Self::join(&color, ";"))
  }

  fn join(values: &[u16], separator: &str) -> String {
    values
      .iter()
      .map(u16::to_string)
      .collect::<Vec<String>>()
      .join(separator)
  }

  pub(crate) fn sequence(&self) -> Vec<u8> {
    if self.0.is_empty() {
      return Vec::new();
    }

    format!(
      "\x1b[0;{}m",
      self
        .0
        .values()
        .map(String::as_str)
        .collect::<Vec<&str>>()
        .join(";"),
    )
    .into_bytes()
  }

  fn set(code: u16) -> Option<Attribute> {
    match code {
      1 => Some(Attribute::Bold),
      2 => Some(Attribute::Dim),
      3 => Some(Attribute::Italic),
      4 | 21 => Some(Attribute::Underline),
      5 | 6 => Some(Attribute::Blink),
      7 => Some(Attribute::Reverse),
      8 => Some(Attribute::Conceal),
      9 => Some(Attribute::Strikethrough),
      30..=38 | 90..=97 => Some(Attribute::Foreground),
      40..=48 | 100..=107 => Some(Attribute::Background),
      53 => Some(Attribute::Overline),
      58 => Some(Attribute::UnderlineColor),
      _ => None,
    }
  }
}
