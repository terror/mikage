use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tally {
  kinds: Vec<(WorkKind, usize, usize)>,
}

impl Tally {
  fn clause(kind: WorkKind, n: usize) -> String {
    match kind {
      WorkKind::Edit => format!("Changed {}", Count::new(n, "file", "files")),
      WorkKind::Fetch => {
        format!("Searched the web {}", Count::new(n, "time", "times"))
      }
      WorkKind::Other => format!("Used {}", Count::new(n, "tool", "tools")),
      WorkKind::Read => format!("Read {}", Count::new(n, "file", "files")),
      WorkKind::Run => format!("Ran {}", Count::new(n, "command", "commands")),
      WorkKind::Search => {
        format!("Searched code {}", Count::new(n, "time", "times"))
      }
    }
  }

  pub(crate) fn icon(&self) -> &'static Icon {
    match self.kinds.as_slice() {
      [(kind, _, _)] => kind.icon(),
      _ => &glyph::WRENCH,
    }
  }

  pub(crate) fn new(calls: &[&Call]) -> Self {
    let mut kinds = Vec::<(WorkKind, usize, BTreeSet<&Utf8Path>, usize)>::new();

    for call in calls {
      let files = match call.kind {
        WorkKind::Edit => call
          .detail
          .content
          .iter()
          .filter_map(|content| match content {
            ToolContent::Diff { path, .. } => Some(path.as_path()),
            ToolContent::Terminal { .. } | ToolContent::Text { .. } => None,
          })
          .collect::<Vec<&Utf8Path>>(),
        WorkKind::Read => call
          .detail
          .locations
          .iter()
          .map(Utf8PathBuf::as_path)
          .collect(),
        WorkKind::Fetch
        | WorkKind::Other
        | WorkKind::Run
        | WorkKind::Search => Vec::new(),
      };

      let index = kinds
        .iter()
        .position(|(kind, ..)| *kind == call.kind)
        .unwrap_or_else(|| {
          kinds.push((call.kind, 0, BTreeSet::new(), 0));
          kinds.len() - 1
        });

      let (_, count, paths, bare) = &mut kinds[index];

      *count += 1;

      if files.is_empty() {
        *bare += 1;
      } else {
        paths.extend(files);
      }
    }

    Self {
      kinds: kinds
        .into_iter()
        .map(|(kind, count, paths, bare)| (kind, count, paths.len() + bare))
        .collect(),
    }
  }

  fn priority(kind: WorkKind) -> u8 {
    match kind {
      WorkKind::Edit | WorkKind::Run => 0,
      WorkKind::Fetch | WorkKind::Read | WorkKind::Search => 1,
      WorkKind::Other => 2,
    }
  }
}

impl Display for Tally {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let mut chosen = self.kinds.iter().enumerate().collect::<Vec<_>>();

    chosen.sort_by_key(|(index, (kind, ..))| (Self::priority(*kind), *index));

    chosen.truncate(2);

    chosen.sort_by_key(|(index, _)| *index);

    let rest = self.kinds.iter().map(|(_, count, _)| count).sum::<usize>()
      - chosen.iter().map(|(_, (_, count, _))| count).sum::<usize>();

    let mut clauses = chosen
      .into_iter()
      .map(|(_, (kind, _, n))| Self::clause(*kind, *n))
      .collect::<Vec<String>>();

    if rest > 0 {
      clauses.push(format!(
        "Performed {}",
        Count::new(rest, "other action", "other actions"),
      ));
    }

    for clause in clauses.iter_mut().skip(1) {
      clause[..1].make_ascii_lowercase();
    }

    match clauses.as_slice() {
      [] => Ok(()),
      [one] => write!(f, "{one}"),
      [first, second] => write!(f, "{first} and {second}"),
      [rest @ .., last] => write!(f, "{}, and {last}", rest.join(", ")),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(calls: &[(WorkKind, &[&str])], expected: &str) {
      let details = calls
        .iter()
        .map(|(kind, paths)| ToolDetail {
          content: if *kind == WorkKind::Edit {
            paths
              .iter()
              .map(|path| ToolContent::Diff {
                new: String::new(),
                old: None,
                path: (*path).into(),
              })
              .collect()
          } else {
            Vec::new()
          },
          locations: if *kind == WorkKind::Read {
            paths.iter().map(|path| (*path).into()).collect()
          } else {
            Vec::new()
          },
          ..ToolDetail::default()
        })
        .collect::<Vec<ToolDetail>>();

      let calls = calls
        .iter()
        .zip(&details)
        .enumerate()
        .map(|(index, ((kind, _), detail))| Call {
          detail,
          index,
          kind: *kind,
          live: false,
          status: ToolCallStatus::Completed,
          title: "foo",
        })
        .collect::<Vec<Call>>();

      assert_eq!(
        Tally::new(&calls.iter().collect::<Vec<&Call>>()).to_string(),
        expected,
      );
    }

    use WorkKind::{Edit, Fetch, Other, Read, Run, Search};

    case(&[(Run, &[])], "Ran 1 command");
    case(
      &[(Read, &["foo"]), (Read, &["foo"]), (Search, &[])],
      "Read 1 file and searched code 1 time",
    );
    case(
      &[
        (Read, &[]),
        (Edit, &["foo", "bar"]),
        (Other, &[]),
        (Run, &[]),
      ],
      "Changed 2 files, ran 1 command, and performed 2 other actions",
    );
    case(
      &[(Fetch, &[]), (Other, &[])],
      "Searched the web 1 time and used 1 tool",
    );
  }
}
