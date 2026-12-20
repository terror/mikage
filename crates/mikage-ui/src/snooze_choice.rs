use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SnoozeChoice {
  pub(crate) label: String,
  pub(crate) until: Timestamp,
  pub(crate) when: String,
}

impl SnoozeChoice {
  const DAY: i64 = 86_400;

  const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
  ];

  pub(crate) fn all(now: i64, offset: i32) -> Vec<Self> {
    let offset = i64::from(offset);

    let local = now.div_euclid(1000) + offset;

    let midnight = local - local.rem_euclid(Self::DAY);

    let weekday = (midnight.div_euclid(Self::DAY) + 4).rem_euclid(7);

    let day = |ms: i64| (ms.div_euclid(1000) + offset).div_euclid(Self::DAY);

    let clock = |ms: i64| {
      let seconds = (ms.div_euclid(1000) + offset).rem_euclid(Self::DAY);

      let (hour, minute) = (seconds / 3600, seconds % 3600 / 60);

      let meridiem = if hour < 12 { "AM" } else { "PM" };

      let hour = match hour % 12 {
        0 => 12,
        hour => hour,
      };

      format!("{hour}:{minute:02} {meridiem}")
    };

    let dated = |ms: i64| {
      if day(ms) == day(now) {
        clock(ms)
      } else {
        let weekday = usize::try_from((day(ms) + 4).rem_euclid(7)).unwrap_or(0);
        format!("{} {}", &Self::WEEKDAYS[weekday][..3], clock(ms))
      }
    };

    let after = |minutes: i64| {
      let until = now + minutes * 60_000;

      let label = match (minutes % 60, minutes / 60) {
        (0, 1) => "In 1 hour".to_owned(),
        (0, hours) => format!("In {hours} hours"),
        _ => format!("In {minutes} minutes"),
      };

      Some(Self {
        label,
        until: Timestamp::from(until),
        when: dated(until),
      })
    };

    let at = |days: i64, hour: i64, monday: bool| {
      let until = (midnight + days * Self::DAY + hour * 3600 - offset) * 1000;

      if until <= now {
        return None;
      }

      let label = match days {
        0 if hour < 12 => "This morning".to_owned(),
        0 if hour < 17 => "This afternoon".to_owned(),
        0 => "This evening".to_owned(),
        1 => "Tomorrow".to_owned(),
        _ if monday => "Next week".to_owned(),
        _ => Self::WEEKDAYS
          [usize::try_from((weekday + days).rem_euclid(7)).unwrap_or(0)]
        .to_owned(),
      };

      let when = if monday && days > 1 {
        dated(until)
      } else {
        clock(until)
      };

      Some(Self {
        label,
        until: Timestamp::from(until),
        when,
      })
    };

    let monday = match (8 - weekday).rem_euclid(7) {
      0 => 7,
      days => days,
    };

    let mut choices = [
      after(60),
      after(180),
      at(0, 18, false),
      at(1, 9, false),
      at(monday, 9, true),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<Self>>();

    let minute = |choice: &Self| i64::from(choice.until).div_euclid(60_000);

    choices.sort_by_key(minute);

    choices.dedup_by_key(|choice| minute(choice));

    choices.push(Self {
      label: "Indefinitely".into(),
      until: Timestamp::INDEFINITE,
      when: String::new(),
    });

    choices
  }

  pub(crate) fn local(now: i64) -> Vec<Self> {
    Self::all(now, LocalTime::at(now).offset)
  }

  pub(crate) fn remaining(until: Timestamp, now: i64) -> String {
    if until == Timestamp::INDEFINITE {
      return "\u{221e}".into();
    }

    let minutes = i64::from(until).div_euclid(60_000) - now.div_euclid(60_000);

    if i64::from(until) <= now {
      "now".into()
    } else if minutes < 60 {
      format!("{}m", minutes.max(1))
    } else if minutes < 1440 {
      format!("{}h", (minutes + 59) / 60)
    } else {
      format!("{}d", (minutes + 1439) / 1440)
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn all() {
    #[track_caller]
    fn case(now: &str, expected: &[(&str, &str)]) {
      let now = i64::from(now.parse::<Timestamp>().unwrap());

      assert_eq!(
        SnoozeChoice::all(now, -5 * 3600)
          .iter()
          .map(|choice| (choice.label.as_str(), choice.when.as_str()))
          .collect::<Vec<(&str, &str)>>(),
        expected,
      );
    }

    case(
      "2026-12-16T10:00:00-05:00",
      &[
        ("In 1 hour", "11:00 AM"),
        ("In 3 hours", "1:00 PM"),
        ("This evening", "6:00 PM"),
        ("Tomorrow", "9:00 AM"),
        ("Next week", "Mon 9:00 AM"),
        ("Indefinitely", ""),
      ],
    );

    case(
      "2026-12-20T22:30:00-05:00",
      &[
        ("In 1 hour", "11:30 PM"),
        ("In 3 hours", "Mon 1:30 AM"),
        ("Tomorrow", "9:00 AM"),
        ("Indefinitely", ""),
      ],
    );
  }

  #[test]
  fn remaining() {
    #[track_caller]
    fn case(until: i64, expected: &str) {
      assert_eq!(
        SnoozeChoice::remaining(Timestamp::from(until), 60_000),
        expected,
      );
    }

    case(0, "now");
    case(90_000, "1m");
    case(60_000 * 61, "1h");
    case(60_000 * 122, "3h");
    case(60_000 * 1500, "2d");
    case(i64::from(Timestamp::INDEFINITE), "\u{221e}");
  }
}
