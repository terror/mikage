use super::*;

pub(crate) struct CommitPrompt<'a> {
  pub(crate) branch: Option<&'a str>,
  pub(crate) files: &'a str,
  pub(crate) patch: Option<&'a str>,
}

impl CommitPrompt<'_> {
  const FILES_LEN: usize = 6000;

  const PATCH_LEN: usize = 12000;
}

impl Display for CommitPrompt<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(f, "You write concise git commit messages.")?;
    writeln!(f, "Return a JSON object with keys: subject, body.")?;
    writeln!(f, "Rules:")?;
    writeln!(
      f,
      "- subject must be imperative, <= {} chars, and no trailing period",
      Reply::SUBJECT_LEN,
    )?;
    writeln!(f, "- body can be empty string or short bullet points")?;
    writeln!(
      f,
      "- capture the primary user-visible or developer-visible change"
    )?;
    writeln!(f)?;
    writeln!(f, "Branch: {}", self.branch.unwrap_or("(detached)"))?;
    writeln!(f)?;
    writeln!(f, "Staged files:")?;
    writeln!(f, "{}", Excerpt(self.files.trim_end(), Self::FILES_LEN))?;
    writeln!(f)?;
    writeln!(f, "Staged patch:")?;
    write!(
      f,
      "{}",
      Excerpt(
        self.patch.map_or("(not valid UTF-8)", str::trim_end),
        Self::PATCH_LEN
      )
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn display() {
    assert_eq!(
      CommitPrompt {
        branch: Some("bar"),
        files: " foo | 1 +\n",
        patch: Some("baz\n"),
      }
      .to_string(),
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
      }
      .to_string()
      .lines()
      .filter(|line| line.starts_with("Branch") || line.starts_with('('))
      .collect::<Vec<&str>>(),
      ["Branch: (detached)", "(not valid UTF-8)"],
    );
  }
}
