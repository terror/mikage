pub fn command_line<'a>(
  env: impl IntoIterator<Item = (&'a str, &'a str)>,
  words: impl IntoIterator<Item = &'a str>,
) -> String {
  env
    .into_iter()
    .map(|(key, value)| format!("{key}={}", quote(value)))
    .chain(words.into_iter().map(quote))
    .collect::<Vec<String>>()
    .join(" ")
}

fn quote(word: &str) -> String {
  if !word.is_empty()
    && word
      .chars()
      .all(|c| c.is_ascii_alphanumeric() || "%+,-./:=@_".contains(c))
  {
    word.into()
  } else {
    format!("'{}'", word.replace('\'', r"'\''"))
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn command_line() {
    #[track_caller]
    fn case(env: &[(&str, &str)], words: &[&str], expected: &str) {
      assert_eq!(
        super::command_line(env.iter().copied(), words.iter().copied()),
        expected,
      );
    }

    case(&[], &["foo", "-b", "bar/baz.qux"], "foo -b bar/baz.qux");
    case(&[], &["foo bar", "it's", ""], r"'foo bar' 'it'\''s' ''");
    case(&[("FOO", "bar baz")], &["qux"], "FOO='bar baz' qux");
  }
}
