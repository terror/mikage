use super::*;

pub struct Reply<'a>(pub &'a str);

impl Reply<'_> {
  pub const SUMMARY_LEN: usize = 60;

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
  pub fn summaries(&self, count: usize) -> Option<Vec<String>> {
    let summaries = match self.object() {
      Some(object) => object
        .get("summaries")?
        .as_array()?
        .iter()
        .map(|summary| Self::clean(summary.as_str()?, Self::SUMMARY_LEN))
        .collect::<Option<Vec<String>>>()?,
      None => vec![Self::clean(self.0, Self::SUMMARY_LEN)?],
    };

    (summaries.len() == count).then_some(summaries)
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
  fn summaries() {
    #[track_caller]
    fn case(reply: &str, count: usize, expected: Option<&[&str]>) {
      assert_eq!(
        Reply(reply).summaries(count),
        expected.map(|expected| {
          expected.iter().map(|summary| (*summary).into()).collect()
        }),
      );
    }

    case(
      r#"{"summaries":["Foo bar","Baz."]}"#,
      2,
      Some(&["Foo bar", "Baz"]),
    );
    case(r#"{"summaries":["Foo bar","Baz"]}"#, 1, None);
    case(r#"{"summaries":["Foo",""]}"#, 2, None);
    case(r#"{"summaries":["Foo",1]}"#, 2, None);
    case(r#"{"summaries":"Foo"}"#, 1, None);
    case(r#"{"foo":["Bar"]}"#, 1, None);
    case("Foo bar", 1, Some(&["Foo bar"]));
    case("Foo bar", 2, None);
    case(&"a".repeat(Reply::SUMMARY_LEN), 1, Some(&[&"a".repeat(60)]));
    case(&"a".repeat(Reply::SUMMARY_LEN + 1), 1, None);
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
