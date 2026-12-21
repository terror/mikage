#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Period {
  Day,
  Month,
  Quarter,
  Week,
}

impl Period {
  pub(crate) const ALL: [Self; 4] =
    [Self::Day, Self::Week, Self::Month, Self::Quarter];

  pub(crate) fn buckets(self) -> i64 {
    match self {
      Self::Day => 24,
      Self::Month => 30,
      Self::Quarter => 90,
      Self::Week => 7,
    }
  }

  pub(crate) fn hourly(self) -> bool {
    self == Self::Day
  }

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Day => "day",
      Self::Month => "month",
      Self::Quarter => "quarter",
      Self::Week => "week",
    }
  }

  pub(crate) fn keys(self) -> &'static [&'static str] {
    match self {
      Self::Day => &["⇧", "⌘", "1"],
      Self::Month => &["⌥", "⌘", "3"],
      Self::Quarter => &["⌥", "⌘", "4"],
      Self::Week => &["⇧", "⌘", "2"],
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Day => "Past 24h",
      Self::Month => "30 days",
      Self::Quarter => "90 days",
      Self::Week => "7 days",
    }
  }
}
