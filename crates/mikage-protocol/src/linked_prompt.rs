use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct LinkedPrompt {
  hidden: usize,
  text: String,
}

impl LinkedPrompt {
  const JOINER: char = '\u{200D}';

  pub const MAX: usize = 8_000;

  fn emoji(character: Option<&char>) -> bool {
    character.is_some_and(|character| {
      matches!(
        character,
        '\u{2190}'..='\u{2BFF}' | '\u{FE0F}' | '\u{1F000}'..='\u{1FAFF}'
      )
    })
  }

  #[must_use]
  pub fn hidden(&self) -> usize {
    self.hidden
  }

  fn invisible(character: char) -> bool {
    matches!(
      character,
      '\u{0}'..='\u{8}'
        | '\u{B}'
        | '\u{C}'
        | '\u{E}'..='\u{1F}'
        | '\u{7F}'..='\u{9F}'
        | '\u{AD}'
        | '\u{34F}'
        | '\u{61C}'
        | '\u{115F}'
        | '\u{1160}'
        | '\u{17B4}'
        | '\u{17B5}'
        | '\u{180B}'..='\u{180F}'
        | '\u{200B}'
        | '\u{200C}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2060}'..='\u{206F}'
        | '\u{3164}'
        | '\u{FE00}'..='\u{FE0D}'
        | '\u{FEFF}'
        | '\u{FFA0}'
        | '\u{FFF0}'..='\u{FFFB}'
        | '\u{1BCA0}'..='\u{1BCA3}'
        | '\u{1D173}'..='\u{1D17A}'
        | '\u{E0000}'..='\u{E0FFF}'
    )
  }

  #[must_use]
  pub fn text(&self) -> &str {
    &self.text
  }
}

impl FromStr for LinkedPrompt {
  type Err = LinkError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let length = s.chars().count();

    ensure! {
      length <= Self::MAX,
      link_error::Long { length },
    }

    let lines = s
      .replace("\r\n", "\n")
      .replace(['\r', '\u{2028}', '\u{2029}'], "\n");

    let visible = lines
      .chars()
      .filter(|character| !Self::invisible(*character))
      .collect::<Vec<char>>();

    let text = visible
      .iter()
      .enumerate()
      .filter(|(index, character)| {
        **character != Self::JOINER
          || Self::emoji(
            index.checked_sub(1).and_then(|index| visible.get(index)),
          ) && Self::emoji(visible.get(index + 1))
      })
      .map(|(_, character)| *character)
      .collect::<String>();

    let hidden = lines.chars().count() - text.chars().count();

    let text = text.trim();

    ensure!(!text.is_empty() || hidden == 0, link_error::Hidden);

    ensure!(!text.is_empty(), link_error::Prompt);

    Ok(Self {
      hidden,
      text: text.into(),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<(usize, &str), &str>) {
      assert_eq!(
        s.parse::<LinkedPrompt>()
          .map(|prompt| (prompt.hidden, prompt.text))
          .map_err(|error| error.to_string()),
        expected
          .map(|(hidden, text)| (hidden, text.to_owned()))
          .map_err(str::to_owned),
      );
    }

    case(
      " foo\r\nbar\rbaz\u{2028}qux\t ",
      Ok((0, "foo\nbar\nbaz\nqux")),
    );
    case("foo\u{200B}bar\u{202E}\u{E0041}\u{200D}", Ok((4, "foobar")));
    case(
      "\u{1F468}\u{200D}\u{1F469}\u{FE0F}\u{200D}\u{2764}",
      Ok((0, "\u{1F468}\u{200D}\u{1F469}\u{FE0F}\u{200D}\u{2764}")),
    );
    case(&"a".repeat(8_000), Ok((0, &"a".repeat(8_000))));
    case(
      &"a".repeat(8_001),
      Err("linked prompt is 8001 characters; the limit is 8000"),
    );
    case(
      "\u{200B}\u{200D} ",
      Err("linked prompt has only hidden characters"),
    );
    case(" \n ", Err("link has no prompt"));
  }
}
