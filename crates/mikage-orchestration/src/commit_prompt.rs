use super::*;

#[derive(Serialize)]
pub(crate) struct CommitPrompt<'a> {
  pub(crate) branch: Option<&'a str>,
  pub(crate) files: &'a str,
  pub(crate) patch: Option<&'a str>,
  pub(crate) subject_len: usize,
}

impl Template for CommitPrompt<'_> {
  const NAME: &'static str = "commit-prompt.txt";
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn render() {
    assert_eq!(
      CommitPrompt {
        branch: Some("bar"),
        files: " foo | 1 +\n",
        patch: Some("baz\n"),
        subject_len: Reply::SUBJECT_LEN,
      }
      .render(),
      indoc! {"
        You write concise git commit messages.
        Return a JSON object with keys: subject, body.
        Rules:
        - subject must be imperative, <= 72 chars, and no trailing period
        - body can be empty string or short bullet points
        - capture the primary user-visible or developer-visible change

        Branch: bar

        Staged files:
         foo | 1 +

        Staged patch:
        baz"},
    );

    assert_eq!(
      CommitPrompt {
        branch: None,
        files: "foo",
        patch: None,
        subject_len: Reply::SUBJECT_LEN,
      }
      .render()
      .lines()
      .filter(|line| line.starts_with("Branch") || line.starts_with('('))
      .collect::<Vec<&str>>(),
      ["Branch: (detached)", "(not valid UTF-8)"],
    );
  }
}
