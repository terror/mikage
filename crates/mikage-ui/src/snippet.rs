use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snippet {
  pub(crate) matches: Vec<Range<usize>>,
  pub(crate) text: String,
}

impl Snippet {
  const LEAD: usize = 24;

  const LEN: usize = 240;

  pub(crate) fn new(source: &str, query: &str) -> Option<Self> {
    let found = Fold::default().find(source, query);

    let first = found.first()?;

    let start = Self::start(&source[..first.start]);

    let end = source[start..]
      .char_indices()
      .nth(Self::LEN)
      .map_or(source.len(), |(offset, _)| start + offset)
      .max(first.end);

    let mut matches = Vec::new();

    let mut text = if start > 0 { "…" } else { "" }.to_owned();

    let mut at = start;

    for range in found.into_iter().filter(|range| range.end <= end) {
      Self::push(&mut text, &source[at..range.start]);

      let from = text.len();

      Self::push(&mut text, &source[range.clone()]);

      matches.push(from..text.len());

      at = range.end;
    }

    Self::push(&mut text, &source[at..end]);

    if end < source.len() {
      text.push('…');
    }

    Some(Self { matches, text })
  }

  fn push(text: &mut String, piece: &str) {
    for c in piece.chars() {
      if !c.is_whitespace() {
        text.push(c);
      } else if !text.is_empty() && !text.ends_with(' ') {
        text.push(' ');
      }
    }
  }

  fn start(before: &str) -> usize {
    let Some((cut, _)) = before.char_indices().rev().nth(Self::LEAD) else {
      return 0;
    };

    before[cut..]
      .find(char::is_whitespace)
      .map_or(cut, |space| {
        before.len() - before[cut + space..].trim_start().len()
      })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(source: &str, expected: Option<(&str, &[&str])>) {
      let snippet = Snippet::new(source, "foo bar");

      assert_eq!(
        snippet.as_ref().map(|snippet| (
          snippet.text.as_str(),
          snippet
            .matches
            .iter()
            .map(|range| &snippet.text[range.clone()])
            .collect::<Vec<&str>>(),
        )),
        expected.map(|(text, matches)| (text, matches.to_vec())),
      );
    }

    case("foo baz bar", None);
    case(
      "baz\n\n  Foo bar, foo bar\n",
      Some(("baz Foo bar, foo bar ", &["Foo bar", "foo bar"])),
    );
    case(
      "qux qux qux qux qux qux qux qux foo bar",
      Some(("…qux qux qux qux qux qux foo bar", &["foo bar"])),
    );
    case(
      &format!("{}foo bar", "é".repeat(40)),
      Some((&format!("…{}foo bar", "é".repeat(25)), &["foo bar"])),
    );
    case(
      &format!("foo bar {}", "b".repeat(300)),
      Some((&format!("foo bar {}…", "b".repeat(232)), &["foo bar"])),
    );
  }
}
