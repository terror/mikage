use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct ReviewComment {
  pub(crate) id: ReviewCommentId,
  pub(crate) quote: Quote,
  pub(crate) text: String,
}

impl Display for ReviewComment {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let prompt = ReviewPrompt {
      excerpt: self.quote.excerpt(),
      label: self.quote.label(),
      language: self.quote.language(),
      path: &self.quote.path,
      text: &self.text,
    };

    write!(f, "{}", prompt.render())
  }
}

#[cfg(test)]
pub(crate) mod tests {
  use {super::*, indoc::indoc};

  pub(crate) fn comment(text: &str) -> ReviewComment {
    let files = diff::parse(indoc! {"
      diff --git a/foo.md b/foo.md
      @@ -0,0 +1,2 @@
      +```
      +bar
    "});

    let range = LineRange {
      end: LineRef::new(diff::Side::New, 2),
      file: 0,
      start: LineRef::new(diff::Side::New, 1),
    };

    ReviewComment {
      id: ReviewCommentId::generate(),
      quote: Quote::new(
        &files[0],
        range,
        DiffMode::Unified,
        Some(Scope::Changes),
      )
      .unwrap(),
      text: text.into(),
    }
  }

  #[test]
  fn display() {
    assert_eq!(
      comment("baz").to_string(),
      indoc! {"
        Review comment on `foo.md`, L1 to L2:

        ````diff
        +```
        +bar
        ````

        baz"},
    );

    let file =
      diff::FileDiff::between(None, Some("foo.rs".into()), "", "bar\n");

    let comment = ReviewComment {
      id: ReviewCommentId::generate(),
      quote: Quote::new(
        &file,
        LineRange::line(0, LineRef::new(diff::Side::New, 1)),
        DiffMode::Split,
        None,
      )
      .unwrap(),
      text: "baz".into(),
    };

    assert_eq!(
      comment.to_string(),
      indoc! {"
        Review comment on `foo.rs`, L1:

        ```rs
        bar
        ```

        baz"},
    );
  }
}
