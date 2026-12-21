use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Change {
  pub(crate) added: usize,
  pub(crate) markdown: String,
  pub(crate) removed: usize,
}

impl Change {
  const CONTEXT: usize = 2;

  pub(crate) fn files(
    content: &[ToolContent],
    worktree: &Utf8Path,
  ) -> Vec<FileDiff> {
    let mut files = Vec::<FileDiff>::new();

    for content in content {
      let ToolContent::Diff { new, old, path } = content else {
        continue;
      };

      let path = path.strip_prefix(worktree).unwrap_or(path).to_string();

      let (start, lines) = Self::hunk(old.as_deref(), new);

      let count = |prefix: char| {
        lines.iter().filter(|line| line.starts_with(prefix)).count()
      };

      let (added, removed) = (count('+'), count('-'));

      let unchanged = lines.len() - added - removed;

      let range = |len: usize| {
        if len == 0 {
          format!("{start},0")
        } else {
          format!("{},{len}", start + 1)
        }
      };

      let hunk = format!(
        "@@ -{} +{} @@\n{}\n",
        range(unchanged + removed),
        range(unchanged + added),
        lines.join("\n"),
      );

      let (additions, deletions) = (added as u64, removed as u64);

      if let Some(file) = files.iter_mut().find(|file| file.path == path) {
        file.additions += additions;
        file.deletions += deletions;
        file.patch.push_str(&hunk);
        continue;
      }

      let source = if old.is_some() {
        format!("a/{path}")
      } else {
        "/dev/null".into()
      };

      files.push(FileDiff {
        additions,
        deletions,
        patch: format!(
          "diff --git a/{path} b/{path}\n--- {source}\n+++ b/{path}\n{hunk}"
        ),
        path,
        truncated: false,
      });
    }

    files
  }

  fn hunk(old: Option<&str>, new: &str) -> (usize, Vec<String>) {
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

    let lines = new[before..prefix]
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
      .collect();

    (before, lines)
  }

  pub(crate) fn new(content: &[ToolContent]) -> Option<Self> {
    let hunks = content
      .iter()
      .filter_map(|content| match content {
        ToolContent::Diff { new, old, .. } => {
          Some(Self::hunk(old.as_deref(), new).1)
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
  fn files() {
    let diff = |old: Option<&str>, new: &str, path: &str| ToolContent::Diff {
      new: new.into(),
      old: old.map(str::to_owned),
      path: path.into(),
    };

    assert_eq!(
      Change::files(
        &[
          diff(
            Some("a\nb\nc\nd\ne\nf\ng"),
            "a\nb\nc\nX\ne\nf\ng",
            "/foo/bar"
          ),
          ToolContent::Text { text: "foo".into() },
          diff(Some("a"), "b", "/foo/bar"),
          diff(None, "foo", "/baz"),
        ],
        Utf8Path::new("/foo"),
      ),
      [
        FileDiff {
          additions: 2,
          deletions: 2,
          patch: "diff --git a/bar b/bar\n--- a/bar\n+++ b/bar\n\
            @@ -2,5 +2,5 @@\n b\n c\n-d\n+X\n e\n f\n\
            @@ -1,1 +1,1 @@\n-a\n+b\n"
            .into(),
          path: "bar".into(),
          truncated: false,
        },
        FileDiff {
          additions: 1,
          deletions: 0,
          patch: "diff --git a//baz b//baz\n--- /dev/null\n+++ b//baz\n\
            @@ -0,0 +1,1 @@\n+foo\n"
            .into(),
          path: "/baz".into(),
          truncated: false,
        },
      ],
    );
  }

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
