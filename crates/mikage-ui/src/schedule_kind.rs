#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum ScheduleKind {
  Cron,
  #[default]
  Daily,
  Interval,
  Once,
}

impl ScheduleKind {
  pub(crate) const ALL: [Self; 4] =
    [Self::Daily, Self::Once, Self::Interval, Self::Cron];

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Cron => "Cron",
      Self::Daily => "At a time",
      Self::Interval => "Every interval",
      Self::Once => "Once",
    }
  }

  pub(crate) fn slug(self) -> &'static str {
    match self {
      Self::Cron => "cron",
      Self::Daily => "daily",
      Self::Interval => "interval",
      Self::Once => "once",
    }
  }
}
