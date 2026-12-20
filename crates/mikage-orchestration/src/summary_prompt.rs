use super::*;

#[derive(Serialize)]
pub(crate) struct SummaryPrompt<'a> {
  pub(crate) groups: &'a [StepGroup],
  pub(crate) request: &'a str,
}

impl<'a> SummaryPrompt<'a> {
  const LEN: usize = 6000;

  pub(crate) fn fit(groups: &'a [StepGroup], request: &'a str) -> Self {
    (2..=groups.len())
      .rev()
      .map(|count| Self {
        groups: &groups[..count],
        request,
      })
      .find(|prompt| prompt.render().chars().count() <= Self::LEN)
      .unwrap_or(Self {
        groups: &groups[..groups.len().min(1)],
        request,
      })
  }
}

impl Template for SummaryPrompt<'_> {
  const NAME: &'static str = "summary-prompt.txt";
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn fit() {
    #[track_caller]
    fn case(length: usize, expected: usize) {
      let group = StepGroup {
        actions: vec!["a".repeat(length); 40],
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
  fn render() {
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
      .render(),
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
          actions: (0..=40).map(|i| format!("ran {i}")).collect(),
          note: None,
        }],
        request: "foo",
      }
      .render()
      .lines()
      .last(),
      Some("- ran 39"),
    );
  }
}
