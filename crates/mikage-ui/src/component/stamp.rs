use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stamp {
  days: i64,
  then: LocalTime,
  year: bool,
}

impl Stamp {
  fn clock(self) -> String {
    clock::clock(self.then.hour, self.then.minute)
  }

  fn day(time: LocalTime) -> i64 {
    let month = i64::from(time.month);

    let year = i64::from(time.year) - i64::from(month <= 2);

    let era = year.div_euclid(400);

    let of_era = year.rem_euclid(400);

    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + i64::from(time.day) - 1;

    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year
  }

  pub(crate) fn long(self) -> String {
    let LocalTime {
      day, month, year, ..
    } = self.then;

    let suffix = match (day % 10, day % 100) {
      (_, 11..=13) => "th",
      (1, _) => "st",
      (2, _) => "nd",
      (3, _) => "rd",
      _ => "th",
    };

    let month = clock::MONTHS[usize::try_from(month - 1).unwrap_or_default()];

    format!("{}, {day}{suffix} {month} {year}", self.clock())
  }

  pub(crate) fn new(at: i64, now: i64) -> Self {
    Self::on(LocalTime::at(at), LocalTime::at(now))
  }

  fn on(then: LocalTime, now: LocalTime) -> Self {
    Self {
      days: Self::day(now) - Self::day(then),
      then,
      year: then.year == now.year,
    }
  }
}

impl Display for Stamp {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let LocalTime {
      day, month, year, ..
    } = self.then;

    let weekday = usize::try_from((Self::day(self.then) + 3).rem_euclid(7))
      .unwrap_or_default();

    match self.days {
      -6..=-1 => {
        write!(f, "{} {}", &clock::WEEKDAYS[weekday][..3], self.clock())
      }
      0 => write!(f, "{}", self.clock()),
      1 => write!(f, "yesterday at {}", self.clock()),
      _ if self.year => write!(f, "{month}/{day} {}", self.clock()),
      _ => write!(f, "{month}/{day}/{year} {}", self.clock()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const DAY: i64 = 86_400_000;

  const HOUR: i64 = 3_600_000;

  fn stamp(at: i64, now: i64) -> Stamp {
    Stamp::on(LocalTime::at_offset(at, 0), LocalTime::at_offset(now, 0))
  }

  #[test]
  fn display() {
    #[track_caller]
    fn case(at: i64, now: i64, expected: &str, long: &str) {
      let stamp = stamp(at, now);

      assert_eq!((&*stamp.to_string(), &*stamp.long()), (expected, long));
    }

    case(0, 0, "12:00 AM", "12:00 AM, 1st January 1970");
    case(
      13 * HOUR + 5 * 60_000,
      20 * HOUR,
      "1:05 PM",
      "1:05 PM, 1st January 1970",
    );
    case(
      12 * HOUR,
      DAY,
      "yesterday at 12:00 PM",
      "12:00 PM, 1st January 1970",
    );
    case(
      9 * HOUR + 4 * DAY,
      12 * HOUR,
      "Mon 9:00 AM",
      "9:00 AM, 5th January 1970",
    );
    case(8 * DAY, 0, "1/9 12:00 AM", "12:00 AM, 9th January 1970");
    case(
      DAY + 23 * HOUR,
      2 * DAY + HOUR,
      "yesterday at 11:00 PM",
      "11:00 PM, 2nd January 1970",
    );
    case(
      10 * DAY,
      12 * DAY,
      "1/11 12:00 AM",
      "12:00 AM, 11th January 1970",
    );
    case(
      22 * DAY,
      400 * DAY,
      "1/23/1970 12:00 AM",
      "12:00 AM, 23rd January 1970",
    );
  }
}
