use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Template {
  Dependencies,
  Flaky,
  Issues,
}

impl Template {
  pub(crate) const ALL: [Self; 3] =
    [Self::Dependencies, Self::Issues, Self::Flaky];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Dependencies => &component::glyph::REFRESH,
      Self::Flaky => &component::glyph::WRENCH,
      Self::Issues => &component::glyph::INBOX,
    }
  }

  pub(crate) fn prompt(self) -> &'static str {
    match self {
      Self::Dependencies => {
        "Update outdated dependencies and open a pull request if the tests pass."
      }
      Self::Flaky => {
        "Rerun the flaky tests and report the ones that failed twice."
      }
      Self::Issues => "Label and summarize the issues opened since yesterday.",
    }
  }

  pub(crate) fn schedule(self) -> Schedule {
    match self {
      Self::Dependencies => Schedule::Cron {
        expression: "0 2 * * *".parse().unwrap(),
      },
      Self::Flaky => Schedule::Interval {
        minutes: NonZeroU32::new(360).unwrap(),
      },
      Self::Issues => Schedule::Cron {
        expression: "30 9 * * 1-5".parse().unwrap(),
      },
    }
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::Dependencies => "Nightly dependency check",
      Self::Flaky => "Watch flaky tests",
      Self::Issues => "Triage new issues",
    }
  }
}
