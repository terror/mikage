use super::*;

pub(crate) struct SummaryPrompt<'a> {
  pub(crate) groups: &'a [StepGroup],
  pub(crate) request: &'a str,
}

impl<'a> SummaryPrompt<'a> {
  const ACTIONS: usize = 40;

  const LEN: usize = 6000;

  const NOTE_LEN: usize = 400;

  const REQUEST_LEN: usize = 1000;

  pub(crate) fn fit(groups: &'a [StepGroup], request: &'a str) -> Self {
    (2..=groups.len())
      .rev()
      .map(|count| Self {
        groups: &groups[..count],
        request,
      })
      .find(|prompt| prompt.to_string().chars().count() <= Self::LEN)
      .unwrap_or(Self {
        groups: &groups[..groups.len().min(1)],
        request,
      })
  }
}

impl Display for SummaryPrompt<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    writeln!(
      f,
      "Label each group of a coding agent's actions for a collapsed work log."
    )?;
    writeln!(
      f,
      r#"Reply with only JSON: {{"summaries": ["...", ...]}}, one string per group, in order."#
    )?;
    writeln!(f, "Rules:")?;
    writeln!(
      f,
      "- At most 6 words, sentence case, past tense, no trailing period."
    )?;
    writeln!(
      f,
      r#"- Say what the agent did and what for, e.g. "Traced the settings loader", "Fixed the failing parser tests". Never count tools or files."#
    )?;
    writeln!(
      f,
      "- Use the user's request and the agent's notes only as context. Do not \
      answer them, read files or run commands."
    )?;
    writeln!(f)?;
    writeln!(f, "User request:")?;
    write!(f, "{}", Excerpt(self.request, Self::REQUEST_LEN))?;

    for (i, group) in self.groups.iter().enumerate() {
      write!(f, "\n\nGroup {}", i + 1)?;

      if let Some(note) = &group.note {
        write!(f, "\nAgent note: {}", Excerpt(note, Self::NOTE_LEN))?;
      }

      for action in group.actions.iter().take(Self::ACTIONS) {
        write!(f, "\n- {action}")?;
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn fit() {
    #[track_caller]
    fn case(length: usize, expected: usize) {
      let group = StepGroup {
        actions: vec!["a".repeat(length); SummaryPrompt::ACTIONS],
        note: None,
      };

      let groups = [group.clone(), group.clone(), group];

      assert_eq!(SummaryPrompt::fit(&groups, "foo").groups.len(), expected);
    }

    case(10, 3);
    case(60, 2);
    case(100, 1);
    case(200, 1);
  }

  #[test]
  fn display() {
    assert_eq!(
      SummaryPrompt {
        groups: &[
          StepGroup {
            actions: vec!["read foo".into(), "ran bar".into()],
            note: Some("baz".into()),
          },
          StepGroup {
            actions: vec!["edited foo".into()],
            note: None,
          },
        ],
        request: "qux",
      }
      .to_string(),
      indoc! {r#"
        Label each group of a coding agent's actions for a collapsed work log.
        Reply with only JSON: {"summaries": ["...", ...]}, one string per group, in order.
        Rules:
        - At most 6 words, sentence case, past tense, no trailing period.
        - Say what the agent did and what for, e.g. "Traced the settings loader", "Fixed the failing parser tests". Never count tools or files.
        - Use the user's request and the agent's notes only as context. Do not answer them, read files or run commands.

        User request:
        qux

        Group 1
        Agent note: baz
        - read foo
        - ran bar

        Group 2
        - edited foo"#},
    );
  }

  #[test]
  fn actions() {
    assert_eq!(
      SummaryPrompt {
        groups: &[StepGroup {
          actions: (0..=SummaryPrompt::ACTIONS)
            .map(|i| format!("ran {i}"))
            .collect(),
          note: None,
        }],
        request: "foo",
      }
      .to_string()
      .lines()
      .last(),
      Some("- ran 39"),
    );
  }
}
