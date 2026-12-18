#[derive(Debug, Default)]
pub(crate) struct Highlight {
  index: usize,
  text: String,
}

impl Highlight {
  pub(crate) fn get(&self, text: &str) -> usize {
    if self.text == text { self.index } else { 0 }
  }

  pub(crate) fn step(&mut self, text: &str, len: usize, forward: bool) {
    let last = len.saturating_sub(1);

    let current = self.get(text).min(last);

    self.index = if forward {
      (current + 1).min(last)
    } else {
      current.saturating_sub(1)
    };

    self.text = text.into();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn step() {
    #[track_caller]
    fn case(steps: &[(&str, bool)], text: &str, expected: usize) {
      let mut highlight = Highlight::default();

      for (text, forward) in steps {
        highlight.step(text, 3, *forward);
      }

      assert_eq!(highlight.get(text), expected);
    }

    case(&[], "foo", 0);
    case(&[("foo", true)], "foo", 1);
    case(&[("foo", true), ("foo", true), ("foo", true)], "foo", 2);
    case(&[("foo", true), ("foo", false), ("foo", false)], "foo", 0);
    case(&[("foo", true)], "bar", 0);
    case(&[("foo", true), ("bar", true)], "bar", 1);
  }
}
