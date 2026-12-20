use super::*;

#[derive(Clone, Debug, DeserializeFromStr, Eq, PartialEq, SerializeDisplay)]
pub struct Cron(String);

impl Cron {
  fn cron(&self) -> croner::Cron {
    Self::parse(&self.0).unwrap()
  }

  pub fn next<Tz: TimeZone>(
    &self,
    after: Timestamp,
    zone: &Tz,
  ) -> Option<Timestamp> {
    self
      .cron()
      .find_next_occurrence(&after.at(zone)?, false)
      .ok()
      .map(Timestamp::from)
  }

  fn parse(
    expression: &str,
  ) -> Result<croner::Cron, croner::errors::CronError> {
    CronParser::builder()
      .seconds(Seconds::Disallowed)
      .year(Year::Disallowed)
      .build()
      .parse(expression)
  }
}

impl Display for Cron {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for Cron {
  type Err = CronError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let fields = s.split_whitespace().collect::<Vec<&str>>();

    ensure! {
      fields.len() == 5,
      cron_error::Fields { expression: s },
    }

    let expression = fields.join(" ");

    Self::parse(&expression).context(cron_error::Invalid { expression: s })?;

    Ok(Self(expression))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<&str, &str>) {
      assert_eq!(
        s.parse::<Cron>()
          .map(|cron| cron.to_string())
          .map_err(|error| error.to_string()),
        expected.map(str::to_owned).map_err(str::to_owned),
      );
    }

    case(" 0  9 * * 1-5 ", Ok("0 9 * * 1-5"));
    case(
      "* * * *",
      Err("cron expression `* * * *` must have 5 fields"),
    );
    case(
      "0 * * * * *",
      Err("cron expression `0 * * * * *` must have 5 fields"),
    );
    case(
      "60 * * * *",
      Err(
        "invalid cron expression `60 * * * *`: Component error: Number out \
         of bounds.",
      ),
    );
  }

  #[test]
  fn next() {
    #[track_caller]
    fn case(expression: &str, after: &str, expected: Option<&str>) {
      assert_eq!(
        expression
          .parse::<Cron>()
          .unwrap()
          .next(after.parse().unwrap(), &Utc)
          .map(|next| next.to_string()),
        expected.map(str::to_owned),
      );
    }

    case(
      "0 9 * * *",
      "2026-01-01T08:59:00Z",
      Some("2026-01-01T09:00:00Z"),
    );
    case(
      "0 9 * * *",
      "2026-01-01T09:00:00Z",
      Some("2026-01-02T09:00:00Z"),
    );
    case(
      "0 9 * * 1-5",
      "2026-01-02T09:00:00Z",
      Some("2026-01-05T09:00:00Z"),
    );
    case("0 9 30 2 *", "2026-01-01T00:00:00Z", None);
  }
}
