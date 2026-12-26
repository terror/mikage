use super::*;

pub struct Reply<'a>(pub &'a str);

impl Reply<'_> {
  pub const PULL_REQUEST_TITLE_LEN: usize = 256;

  pub const SUBJECT_LEN: usize = 72;

  pub const TITLE_LEN: usize = 50;

  fn clean(value: &str, max: usize) -> Option<String> {
    let line = value.trim().lines().next()?.trim();

    let line = [('"', '"'), ('\'', '\''), ('`', '`'), ('“', '”')]
      .into_iter()
      .find_map(|(open, close)| line.strip_prefix(open)?.strip_suffix(close))
      .unwrap_or(line);

    let text = line.split_whitespace().collect::<Vec<&str>>().join(" ");

    let text = text.trim_end_matches(['.', '!', '?', ',', ';', ':', '…']);

    (!text.is_empty()
      && !text.eq_ignore_ascii_case("title")
      && !text.eq_ignore_ascii_case("new thread")
      && text.chars().count() <= max)
      .then(|| text.into())
  }

  #[must_use]
  pub fn commit_message(&self) -> String {
    let object = self.object();

    let (subject, body) = match &object {
      Some(object) => (
        object
          .get("subject")
          .and_then(Value::as_str)
          .unwrap_or_default(),
        object
          .get("body")
          .and_then(Value::as_str)
          .unwrap_or_default(),
      ),
      None => self.0.trim().split_once('\n').unwrap_or((self.0, "")),
    };

    let subject = subject
      .lines()
      .next()
      .unwrap_or_default()
      .trim()
      .trim_end_matches('.')
      .trim_end()
      .chars()
      .take(Self::SUBJECT_LEN)
      .collect::<String>();

    let subject = if subject.is_empty() {
      "Update project files".into()
    } else {
      subject
    };

    match body.trim() {
      "" => subject,
      body => format!("{subject}\n\n{body}"),
    }
  }

  fn object(&self) -> Option<serde_json::Map<String, Value>> {
    self.0.match_indices('{').find_map(|(i, _)| {
      match serde_json::Deserializer::from_str(&self.0[i..])
        .into_iter::<Value>()
        .next()?
        .ok()?
      {
        Value::Object(object) if !object.is_empty() => Some(object),
        _ => None,
      }
    })
  }

  #[must_use]
  pub fn pull_request(&self) -> Option<(String, String)> {
    let object = self.object()?;

    let title = object
      .get("title")?
      .as_str()?
      .lines()
      .next()?
      .split_whitespace()
      .collect::<Vec<&str>>()
      .join(" ")
      .chars()
      .take(Self::PULL_REQUEST_TITLE_LEN)
      .collect::<String>();

    let body = object
      .get("body")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .trim()
      .to_owned();

    (!title.is_empty()).then_some((title, body))
  }

  #[must_use]
  pub fn suggestion(&self) -> Option<String> {
    let prompt = self
      .object()?
      .get("prompt")?
      .as_str()?
      .split_whitespace()
      .collect::<Vec<&str>>()
      .join(" ");

    (!prompt.is_empty() && prompt.chars().count() <= Run::SUGGESTION_LEN)
      .then_some(prompt)
  }

  #[must_use]
  pub fn summaries(&self, count: usize) -> Option<Vec<Option<String>>> {
    let summaries = match self.object() {
      Some(object) => object
        .get("summaries")?
        .as_array()?
        .iter()
        .map(|summary| Self::clean(summary.as_str()?, Run::SUMMARY_LEN))
        .collect::<Vec<Option<String>>>(),
      None => vec![Self::clean(self.0, Run::SUMMARY_LEN)],
    };

    (summaries.len() == count && summaries.iter().any(Option::is_some))
      .then_some(summaries)
  }

  #[must_use]
  pub fn title(&self) -> Option<String> {
    match self.object() {
      Some(object) => {
        Self::clean(object.get("title")?.as_str()?, Self::TITLE_LEN)
      }
      None => Self::clean(self.0, Self::TITLE_LEN),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn commit_message() {
    #[track_caller]
    fn case(reply: &str, expected: &str) {
      assert_eq!(Reply(reply).commit_message(), expected);
    }

    case(r#"{"subject":"Add foo.","body":""}"#, "Add foo");
    case(
      r#"{"subject":"Add foo\nbar","body":" - baz\n"}"#,
      "Add foo\n\n- baz",
    );
    case(
      r#"{"subject":"","body":"bar"}"#,
      "Update project files\n\nbar",
    );
    case(r#"{"foo":"bar"}"#, "Update project files");
    case("Add foo\n\nbar", "Add foo\n\nbar");
    case("", "Update project files");
    case(&"é".repeat(Reply::SUBJECT_LEN + 1), &"é".repeat(72));
  }

  #[test]
  fn pull_request() {
    #[track_caller]
    fn case(reply: &str, expected: Option<(&str, &str)>) {
      assert_eq!(
        Reply(reply).pull_request(),
        expected.map(|(title, body)| (title.into(), body.into())),
      );
    }

    case(
      r###"{"title":" Foo  bar\nbaz","body":"## Summary\n"}"###,
      Some(("Foo bar", "## Summary")),
    );
    case(r#"{"title":"Foo"}"#, Some(("Foo", "")));
    case(r#"{"title":" ","body":"bar"}"#, None);
    case(r#"{"body":"bar"}"#, None);
    case("Foo", None);
    case(
      &format!(r#"{{"title":"{}"}}"#, "a".repeat(257)),
      Some((&"a".repeat(256), "")),
    );
  }

  #[test]
  fn suggestion() {
    #[track_caller]
    fn case(reply: &str, expected: Option<&str>) {
      assert_eq!(Reply(reply).suggestion(), expected.map(str::to_owned));
    }

    case(r#"{"prompt":" Foo\n bar? "}"#, Some("Foo bar?"));
    case(r#"{"prompt":" "}"#, None);
    case(r#"{"prompt":1}"#, None);
    case("Foo", None);

    let longest = "é".repeat(Run::SUGGESTION_LEN);

    case(&format!(r#"{{"prompt":"{longest}"}}"#), Some(&longest));
    case(&format!(r#"{{"prompt":"{longest}é"}}"#), None);
  }

  #[test]
  fn summaries() {
    #[track_caller]
    fn case(reply: &str, count: usize, expected: Option<&[Option<&str>]>) {
      assert_eq!(
        Reply(reply).summaries(count),
        expected.map(|expected| {
          expected
            .iter()
            .map(|summary| summary.map(str::to_owned))
            .collect()
        }),
      );
    }

    case(
      r#"{"summaries":["Foo bar","Baz."]}"#,
      2,
      Some(&[Some("Foo bar"), Some("Baz")]),
    );
    case(r#"{"summaries":["Foo bar","Baz"]}"#, 1, None);
    case(r#"{"summaries":["Foo",""]}"#, 2, Some(&[Some("Foo"), None]));
    case(r#"{"summaries":["Foo",1]}"#, 2, Some(&[Some("Foo"), None]));
    case(r#"{"summaries":["",1]}"#, 2, None);
    case(r#"{"summaries":"Foo"}"#, 1, None);
    case(r#"{"foo":["Bar"]}"#, 1, None);
    case("Foo bar", 1, Some(&[Some("Foo bar")]));
    case("Foo bar", 2, None);
    case(
      &"a".repeat(Run::SUMMARY_LEN),
      1,
      Some(&[Some(&"a".repeat(80))]),
    );
    case(&"a".repeat(Run::SUMMARY_LEN + 1), 1, None);
  }

  #[test]
  fn title() {
    #[track_caller]
    fn case(reply: &str, expected: Option<&str>) {
      assert_eq!(Reply(reply).title(), expected.map(str::to_owned));
    }

    case(r#"{"title":"Foo bar"}"#, Some("Foo bar"));
    case(r#"Sure: {"title": "Foo {bar}"} done"#, Some("Foo {bar}"));
    case(r#"{} {"title":"Foo"}"#, Some("Foo"));
    case(r#"{"foo":"bar"}"#, None);
    case(r#"{"title":1}"#, None);
    case("Foo bar", Some("Foo bar"));
    case("  \"Foo  bar.\"  \nbaz", Some("Foo bar"));
    case("`Foo`", Some("Foo"));
    case("'Foo'", Some("Foo"));
    case("“Foo”", Some("Foo"));
    case("\"Foo'", Some("\"Foo'"));
    case("Foo?!", Some("Foo"));
    case("", None);
    case("...", None);
    case("Title", None);
    case("New thread", None);
    case(&"é".repeat(Reply::TITLE_LEN), Some(&"é".repeat(50)));
    case(&"é".repeat(Reply::TITLE_LEN + 1), None);
  }
}
