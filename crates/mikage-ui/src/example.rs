use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Example {
  Ci,
  Commits,
  Dependencies,
}

impl Example {
  pub(crate) const ALL: [Self; 3] =
    all![Self::Commits, Self::Ci, Self::Dependencies];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Ci => &component::glyph::WRENCH,
      Self::Commits => &component::glyph::COMMIT,
      Self::Dependencies => &component::glyph::REFRESH,
    }
  }

  pub(crate) fn schedule(self) -> Schedule {
    match self {
      Self::Ci => Schedule::Interval {
        minutes: NonZeroU32::new(60).unwrap(),
      },
      Self::Commits => Schedule::Cron {
        expression: "0 9 * * 1-5".parse().unwrap(),
      },
      Self::Dependencies => Schedule::Cron {
        expression: "0 9 * * 1".parse().unwrap(),
      },
    }
  }

  pub(crate) fn text(self) -> &'static str {
    match self {
      Self::Ci => "Every hour, check CI on master and fix failures",
      Self::Commits => "Every weekday at 9am, summarise yesterday's commits",
      Self::Dependencies => "Every Monday, update dependencies and open a PR",
    }
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Ci => "Fix failing CI",
      Self::Commits => "Summarise commits",
      Self::Dependencies => "Update dependencies",
    }
  }
}
