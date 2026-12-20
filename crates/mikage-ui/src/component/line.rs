pub(crate) fn flatten(text: &str) -> String {
  text.split_whitespace().collect::<Vec<&str>>().join(" ")
}

#[cfg(test)]
mod tests {
  #[test]
  fn flatten() {
    #[track_caller]
    fn case(text: &str, expected: &str) {
      assert_eq!(super::flatten(text), expected);
    }

    case("foo", "foo");
    case(" foo\n\tbar \r\n\nbaz\n", "foo bar baz");
  }
}
