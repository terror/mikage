use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Change {
  pub(crate) added: usize,
  pub(crate) markdown: String,
  pub(crate) removed: usize,
}

impl Change {
  const CONTEXT: usize = 2;

  fn hunk(old: Option<&str>, new: &str) -> Vec<String> {
    let old = old.unwrap_or_default().lines().collect::<Vec<&str>>();

    let new = new.lines().collect::<Vec<&str>>();

    let prefix = old
      .iter()
      .zip(&new)
      .take_while(|(old, new)| old == new)
      .count();

    let suffix = old[prefix..]
      .iter()
      .rev()
      .zip(new[prefix..].iter().rev())
      .take_while(|(old, new)| old == new)
      .count();

    let before = prefix.saturating_sub(Self::CONTEXT);

    let after = (new.len() - suffix + Self::CONTEXT).min(new.len());

    new[before..prefix]
      .iter()
      .map(|line| format!(" {line}"))
      .chain(
        old[prefix..old.len() - suffix]
          .iter()
          .map(|line| format!("-{line}")),
      )
      .chain(
        new[prefix..new.len() - suffix]
          .iter()
          .map(|line| format!("+{line}")),
      )
      .chain(
        new[new.len() - suffix..after]
          .iter()
          .map(|line| format!(" {line}")),
      )
      .collect()
  }

  pub(crate) fn new(content: &[ToolContent]) -> Option<Self> {
    let hunks = content
      .iter()
      .filter_map(|content| match content {
        ToolContent::Diff { new, old, .. } => {
          Some(Self::hunk(old.as_deref(), new))
        }
        ToolContent::Terminal { .. } | ToolContent::Text { .. } => None,
      })
      .collect::<Vec<Vec<String>>>();

    if hunks.is_empty() {
      return None;
    }

    let count = |prefix: char| {
      hunks
        .iter()
        .flatten()
        .filter(|line| line.starts_with(prefix))
        .count()
    };

    Some(Self {
      added: count('+'),
      markdown: hunks
        .iter()
        .map(|hunk| format!("```diff\n{}\n```", hunk.join("\n")))
        .collect::<Vec<String>>()
        .join("\n\n"),
      removed: count('-'),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(content: &[ToolContent], expected: Option<&Change>) {
      assert_eq!(Change::new(content).as_ref(), expected);
    }

    let diff = |old: Option<&str>, new: &str| ToolContent::Diff {
      new: new.into(),
      old: old.map(str::to_owned),
      path: "/foo".into(),
    };

    case(&[ToolContent::Text { text: "foo".into() }], None);

    case(
      &[diff(Some("a\nb\nc\nd\ne\nf\ng"), "a\nb\nc\nX\ne\nf\ng")],
      Some(&Change {
        added: 1,
        markdown: "```diff\n b\n c\n-d\n+X\n e\n f\n```".into(),
        removed: 1,
      }),
    );

    case(
      &[diff(None, "foo"), diff(Some("bar"), "")],
      Some(&Change {
        added: 1,
        markdown: "```diff\n+foo\n```\n\n```diff\n-bar\n```".into(),
        removed: 1,
      }),
    );
  }
}
