use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Period {
  Day,
  Month,
  Quarter,
  Week,
}

impl Period {
  pub(crate) const ALL: [Self; 4] =
    all![Self::Day, Self::Week, Self::Month, Self::Quarter];

  pub(crate) fn buckets(self) -> i64 {
    match self {
      Self::Day => 24,
      Self::Month => 30,
      Self::Quarter => 90,
      Self::Week => 7,
    }
  }

  pub(crate) fn chord(self) -> Chord {
    match self {
      Self::Day => Chord::command('1').shift(),
      Self::Month => Chord::command('3').alt(),
      Self::Quarter => Chord::command('4').alt(),
      Self::Week => Chord::command('2').shift(),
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

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Day => "Past 24h",
      Self::Month => "30 days",
      Self::Quarter => "90 days",
      Self::Week => "7 days",
    }
  }
}
