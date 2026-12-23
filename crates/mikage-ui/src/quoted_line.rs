use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub(crate) enum QuotedLine {
  Added { line: u32, text: String },
  Context { new: u32, old: u32, text: String },
  Gap,
  Removed { line: u32, text: String },
}

impl QuotedLine {
  pub(crate) fn at(&self, side: diff::Side) -> Option<LineRef> {
    [side, diff::Side::New, diff::Side::Old]
      .into_iter()
      .find_map(|side| Some(LineRef::new(side, self.number(side)?)))
  }

  pub(crate) fn matches(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Gap, Self::Gap) => true,
      (Self::Removed { text, .. }, Self::Removed { text: other, .. })
      | (
        Self::Added { text, .. } | Self::Context { text, .. },
        Self::Added { text: other, .. } | Self::Context { text: other, .. },
      ) => text == other,
      _ => false,
    }
  }

  pub(crate) fn number(&self, side: diff::Side) -> Option<u32> {
    match (self, side) {
      (
        Self::Added { line, .. } | Self::Context { new: line, .. },
        diff::Side::New,
      )
      | (
        Self::Context { old: line, .. } | Self::Removed { line, .. },
        diff::Side::Old,
      ) => Some(*line),
      _ => None,
    }
  }

  pub(crate) fn of(
    file: &diff::FileDiff,
    side: Option<diff::Side>,
  ) -> Vec<Self> {
    file
      .hunks
      .iter()
      .enumerate()
      .flat_map(|(index, hunk)| {
        (index > 0).then_some(Self::Gap).into_iter().chain(
          hunk
            .lines
            .iter()
            .filter_map(Self::read)
            .filter(move |line| {
              side.is_none_or(|side| line.number(side).is_some())
            }),
        )
      })
      .collect()
  }

  fn read(line: &Line) -> Option<Self> {
    let text = line.text.clone();

    Some(match line.kind {
      LineKind::Added => Self::Added {
        line: line.new?,
        text,
      },
      LineKind::Context => Self::Context {
        new: line.new?,
        old: line.old?,
        text,
      },
      LineKind::Removed => Self::Removed {
        line: line.old?,
        text,
      },
    })
  }

  pub(crate) fn text(&self) -> &str {
    match self {
      Self::Added { text, .. }
      | Self::Context { text, .. }
      | Self::Removed { text, .. } => text,
      Self::Gap => "…",
    }
  }
}

impl Display for QuotedLine {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Added { text, .. } => write!(f, "+{text}"),
      Self::Context { text, .. } => write!(f, " {text}"),
      Self::Gap => write!(f, "…"),
      Self::Removed { text, .. } => write!(f, "-{text}"),
    }
  }
}
