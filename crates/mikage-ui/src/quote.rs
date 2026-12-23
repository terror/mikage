use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Quote {
  before: bool,
  lines: Vec<QuotedLine>,
  pub(crate) path: String,
  scope: Option<Scope>,
}

impl Quote {
  pub(crate) fn excerpt(&self) -> String {
    self
      .lines
      .iter()
      .map(|line| match self.scope {
        Some(_) => line.to_string(),
        None => line.text().to_owned(),
      })
      .collect::<Vec<String>>()
      .join("\n")
  }

  fn find(&self, file: &diff::FileDiff) -> Option<Vec<QuotedLine>> {
    let side = self.side();

    let first = |lines: &[QuotedLine]| {
      lines
        .iter()
        .find_map(|line| line.number(side))
        .unwrap_or_default()
    };

    let removed = self
      .lines
      .iter()
      .any(|line| matches!(line, QuotedLine::Removed { .. }));

    QuotedLine::of(file, (self.before || !removed).then_some(side))
      .windows(self.lines.len())
      .filter(|lines| {
        lines
          .iter()
          .zip(&self.lines)
          .all(|(line, quoted)| line.matches(quoted))
      })
      .min_by_key(|lines| first(lines).abs_diff(first(&self.lines)))
      .map(<[QuotedLine]>::to_vec)
  }

  pub(crate) fn label(&self) -> String {
    let (first, last) = self.span();

    let lines = if first == last {
      format!("L{first}")
    } else {
      format!("L{first} to L{last}")
    };

    if self.before {
      format!("{lines} (before)")
    } else {
      lines
    }
  }

  pub(crate) fn language(&self) -> &str {
    match self.scope {
      Some(_) => "diff",
      None => Utf8Path::new(&self.path).extension().unwrap_or("text"),
    }
  }

  pub(crate) fn line(&self) -> u32 {
    self.span().0
  }

  pub(crate) fn name(&self) -> &str {
    Utf8Path::new(&self.path).file_name().unwrap_or(&self.path)
  }

  pub(crate) fn new(
    file: &diff::FileDiff,
    range: LineRange,
    mode: DiffMode,
    scope: Option<Scope>,
  ) -> Option<Self> {
    let LineRange { end, start, .. } = range;

    let side =
      (mode == DiffMode::Split && start.side == end.side).then_some(start.side);

    let lines = QuotedLine::of(file, side);

    let position = |at: LineRef| {
      lines
        .iter()
        .position(|line| line.number(at.side) == Some(at.line))
    };

    let (start, last) = (position(start)?, position(end)?);

    let lines = lines[start.min(last)..=start.max(last)].to_vec();

    let added = lines
      .iter()
      .any(|line| matches!(line, QuotedLine::Added { .. }));

    let removed = lines
      .iter()
      .any(|line| matches!(line, QuotedLine::Removed { .. }));

    Some(Self {
      before: !added && (removed || end.side == diff::Side::Old),
      lines,
      path: file.path().to_owned(),
      scope,
    })
  }

  pub(crate) fn place(
    &mut self,
    files: &[diff::FileDiff],
    scope: Option<Scope>,
  ) -> Option<LineRange> {
    if self.scope != scope {
      return None;
    }

    let (index, file) = files.iter().enumerate().find(|(_, file)| {
      file.path() == self.path || file.old_path.as_ref() == Some(&self.path)
    })?;

    self.lines = self.find(file)?;

    self.path = file.path().to_owned();

    let side = self.side();

    Some(LineRange {
      end: self.lines.last()?.at(side)?,
      file: index,
      start: self.lines.first()?.at(side)?,
    })
  }

  pub(crate) fn scope(&self) -> Option<Scope> {
    self.scope
  }

  fn side(&self) -> diff::Side {
    if self.before {
      diff::Side::Old
    } else {
      diff::Side::New
    }
  }

  fn span(&self) -> (u32, u32) {
    let mut numbers = self
      .lines
      .iter()
      .filter_map(|line| line.number(self.side()));

    let first = numbers.next().unwrap_or_default();

    (first, numbers.next_back().unwrap_or(first))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  const NEW: diff::Side = diff::Side::New;

  const OLD: diff::Side = diff::Side::Old;

  const PATCH: &str = indoc! {"
    @@ -1,3 +1,4 @@
     foo
    -bar
    +baz
    +qux
     quux
    @@ -20 +21,2 @@
     corge
    +grault
  "};

  fn files(patch: &str) -> Vec<diff::FileDiff> {
    diff::parse(&format!("diff --git a/foo b/foo\n{patch}"))
  }

  fn quote(
    mode: DiffMode,
    start: (diff::Side, u32),
    end: (diff::Side, u32),
  ) -> Quote {
    let range = LineRange {
      end: LineRef::new(end.0, end.1),
      file: 0,
      start: LineRef::new(start.0, start.1),
    };

    Quote::new(&files(PATCH)[0], range, mode, Some(Scope::Changes)).unwrap()
  }

  #[test]
  fn new() {
    #[track_caller]
    fn case(
      mode: DiffMode,
      start: (diff::Side, u32),
      end: (diff::Side, u32),
      label: &str,
      diff: &str,
    ) {
      let quote = quote(mode, start, end);

      assert_eq!(
        (quote.label().as_str(), quote.excerpt().as_str()),
        (label, diff)
      );
    }

    let (split, unified) = (DiffMode::Split, DiffMode::Unified);

    case(unified, (NEW, 2), (NEW, 3), "L2 to L3", "+baz\n+qux");
    case(unified, (NEW, 3), (NEW, 2), "L2 to L3", "+baz\n+qux");
    case(unified, (OLD, 2), (OLD, 2), "L2 (before)", "-bar");
    case(
      unified,
      (NEW, 1),
      (OLD, 2),
      "L1 to L2 (before)",
      " foo\n-bar",
    );
    case(unified, (OLD, 2), (NEW, 2), "L2", "-bar\n+baz");
    case(
      unified,
      (NEW, 4),
      (NEW, 21),
      "L4 to L21",
      " quux\n…\n corge",
    );
    case(
      split,
      (OLD, 2),
      (OLD, 3),
      "L2 to L3 (before)",
      "-bar\n quux",
    );
    case(split, (NEW, 1), (NEW, 2), "L1 to L2", " foo\n+baz");
  }

  #[test]
  fn place() {
    #[track_caller]
    fn case(quote: &Quote, patch: &str, expected: Option<(&str, LineRange)>) {
      let mut placed = quote.clone();

      let range = placed.place(&files(patch), Some(Scope::Changes));

      assert_eq!(range.map(|range| (placed.label(), range)), {
        expected.map(|(label, range)| (label.to_owned(), range))
      });

      if range.is_none() {
        assert_eq!(placed, *quote);
      }
    }

    let range = |side, start, end| LineRange {
      end: LineRef::new(side, end),
      file: 0,
      start: LineRef::new(side, start),
    };

    let added = || quote(DiffMode::Unified, (NEW, 2), (NEW, 3));

    let removed = || quote(DiffMode::Unified, (OLD, 2), (OLD, 2));

    case(
      &added(),
      "@@ -9,0 +10,2 @@\n+baz\n+qux\n@@ -30,0 +33,2 @@\n+baz\n+qux\n",
      Some(("L10 to L11", range(NEW, 10, 11))),
    );

    case(
      &added(),
      "@@ -7,3 +7,2 @@\n baz\n-foo\n qux\n",
      Some(("L7 to L8", range(NEW, 7, 8))),
    );

    case(&added(), "@@ -0,0 +1,3 @@\n+baz\n+foo\n+qux\n", None);

    case(
      &removed(),
      "@@ -5 +5 @@\n-bar\n+bar\n",
      Some(("L5 (before)", range(OLD, 5, 5))),
    );

    case(&removed(), "@@ -2 +2,2 @@\n bar\n+foo\n", None);
  }
}
