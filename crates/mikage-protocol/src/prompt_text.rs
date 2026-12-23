use super::*;

#[derive(Clone, Debug, DeserializeFromStr, Eq, PartialEq, SerializeDisplay)]
pub struct PromptText(String);

impl PromptText {
  pub const MAX: usize = 120_000;

  pub const TITLE_LEN: usize = 60;

  #[must_use]
  pub fn title(prompt: &str, attachments: &[Attachment]) -> String {
    let images = attachments
      .iter()
      .filter(|attachment| attachment.image().is_some())
      .count();

    let title = match (prompt.trim(), attachments, images) {
      ("", [_, ..], 1) => "Attached image".into(),
      ("", [_, ..], 2..) => "Attached images".into(),
      ("", [file, ..], 0) => format!("File: {}", file.name()),
      _ => prompt.lines().next().unwrap_or_default().into(),
    };

    title.chars().take(Self::TITLE_LEN).collect()
  }
}

impl Display for PromptText {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for PromptText {
  type Err = PromptTextError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let length = s.chars().count();

    ensure! {
      length <= Self::MAX,
      prompt_text_error::TooLong { length },
    }

    Ok(Self(s.into()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<(), &str>) {
      assert_eq!(
        s.parse::<PromptText>()
          .map(|text| assert_eq!(text.to_string(), s))
          .map_err(|error| error.to_string()),
        expected.map_err(str::to_owned),
      );
    }

    case(&"a".repeat(PromptText::MAX), Ok(()));
    case(&"é".repeat(PromptText::MAX), Ok(()));
    case(
      &"a".repeat(PromptText::MAX + 1),
      Err("prompt is 120001 characters; the limit is 120000"),
    );
  }

  #[test]
  fn title() {
    #[track_caller]
    fn case(prompt: &str, attachments: &[&str], expected: &str) {
      let attachments = attachments
        .iter()
        .map(|attachment| attachment.parse().unwrap())
        .collect::<Vec<Attachment>>();

      assert_eq!(PromptText::title(prompt, &attachments), expected);
    }

    case("", &[], "");
    case("foo\nbar", &["/foo.png"], "foo");
    case("", &["/foo.rs", "/bar.png"], "Attached image");
    case("", &["/foo.png", "/bar.png"], "Attached images");
    case("", &["/foo.rs", "/bar.rs"], "File: foo.rs");
    case(
      &"é".repeat(PromptText::TITLE_LEN + 1),
      &[],
      &"é".repeat(PromptText::TITLE_LEN),
    );
  }
}
