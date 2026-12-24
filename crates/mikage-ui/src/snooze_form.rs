use super::*;

#[derive(Debug)]
pub(crate) struct SnoozeForm {
  pub(crate) date: TextEdit,
  pub(crate) phase: FormPhase,
  pub(crate) threads: Vec<ThreadId>,
  pub(crate) time: TextEdit,
}

impl SnoozeForm {
  const DAY: i64 = 86_400;

  pub(crate) const ERROR: &str = "Choose a valid date and time in the future.";

  pub(crate) const FIELD: &str = "snooze-date";

  const LATER: i64 = 3_600_000;

  fn date(&self) -> Option<(i64, i64, i64)> {
    let mut parts = self
      .date
      .text
      .trim()
      .split('-')
      .map(|part| part.parse::<i64>().ok());

    let date = (parts.next()??, parts.next()??, parts.next()??);

    (parts.next().is_none()
      && (1970..10_000).contains(&date.0)
      && (1..=12).contains(&date.1)
      && (1..=31).contains(&date.2))
    .then_some(date)
  }

  fn days(year: i64, month: i64, day: i64) -> i64 {
    let (year, month) = if month > 2 {
      (year, month - 3)
    } else {
      (year - 1, month + 9)
    };

    let cycle = year.rem_euclid(400);

    year.div_euclid(400) * 146_097 + cycle * 365 + cycle / 4 - cycle / 100
      + (153 * month + 2) / 5
      + day
      - 719_469
  }

  pub(crate) fn new(
    threads: Vec<ThreadId>,
    now: i64,
    offset: impl Fn(i64) -> i32,
  ) -> Self {
    let later = now + Self::LATER;

    let local = LocalTime::at_offset(later, offset(later));

    Self {
      date: TextEdit::new(format!(
        "{:04}-{:02}-{:02}",
        local.year, local.month, local.day,
      )),
      phase: FormPhase::Editing,
      threads,
      time: TextEdit::new(clock::clock(local.hour, local.minute)),
    }
  }

  pub(crate) fn preview(until: Timestamp, offset: i32) -> String {
    let until = i64::from(until);

    let local = LocalTime::at_offset(until, offset);

    let day =
      (until.div_euclid(1000) + i64::from(offset)).div_euclid(Self::DAY);

    let weekday = usize::try_from((day + 4).rem_euclid(7)).unwrap_or(0);

    let month = usize::try_from(local.month.saturating_sub(1)).unwrap_or(0);

    format!(
      "Wakes {}, {} {} at {}",
      clock::WEEKDAYS[weekday],
      clock::MONTHS[month % 12],
      local.day,
      clock::clock(local.hour, local.minute),
    )
  }

  pub(crate) fn submission(&self, s: &State) -> Result<Submission, String> {
    let until = self
      .until(s.clock.now(), s.clock.offset)
      .ok_or(Self::ERROR)?;

    let threads = Bulk::Snooze.targets(s, &self.threads, Some(until));

    Ok(if threads.is_empty() {
      Submission::Nothing
    } else {
      Submission::Snooze { threads, until }
    })
  }

  fn time(&self) -> Option<(i64, i64)> {
    let text = self.time.text.trim().to_ascii_lowercase();

    let (clock, afternoon) = if let Some(clock) = text.strip_suffix("am") {
      (clock, Some(false))
    } else if let Some(clock) = text.strip_suffix("pm") {
      (clock, Some(true))
    } else {
      (text.as_str(), None)
    };

    let (hour, minute) = match clock.trim().split_once(':') {
      Some((hour, minute)) => {
        (hour.parse::<i64>().ok()?, minute.parse::<i64>().ok()?)
      }
      None => (clock.trim().parse::<i64>().ok()?, 0),
    };

    let hour = match afternoon {
      Some(afternoon) if (1..=12).contains(&hour) => {
        hour % 12 + if afternoon { 12 } else { 0 }
      }
      Some(_) => return None,
      None => hour,
    };

    ((0..24).contains(&hour) && (0..60).contains(&minute))
      .then_some((hour, minute))
  }

  pub(crate) fn until(
    &self,
    now: i64,
    offset: impl Fn(i64) -> i32,
  ) -> Option<Timestamp> {
    let (year, month, day) = self.date()?;

    let (hour, minute) = self.time()?;

    let local =
      (Self::days(year, month, day) * Self::DAY + hour * 3600 + minute * 60)
        * 1000;

    let at = |offset: i32| local - i64::from(offset) * 1000;

    let resolve = |guess: i64| {
      let until = at(offset(guess));

      let shown = LocalTime::at_offset(until, offset(until));

      let valid = (
        i64::from(shown.year),
        i64::from(shown.month),
        i64::from(shown.day),
        i64::from(shown.hour),
        i64::from(shown.minute),
      ) == (year, month, day, hour, minute);

      (valid && until > now).then(|| Timestamp::from(until))
    };

    let guess = at(offset(now));

    resolve(guess).or_else(|| resolve(guess + Self::LATER))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(now: &str, expected: (&str, &str, &str)) {
      fn offset(at: i64) -> i32 {
        let summer = ["2027-03-14T07:00:00Z", "2027-11-07T06:00:00Z"]
          .map(|at| i64::from(at.parse::<Timestamp>().unwrap()));

        if (summer[0]..summer[1]).contains(&at) {
          -4 * 3600
        } else {
          -5 * 3600
        }
      }

      let now = i64::from(now.parse::<Timestamp>().unwrap());

      let form = SnoozeForm::new(Vec::new(), now, offset);

      assert_eq!(
        (
          form.date.text.as_str(),
          form.time.text.as_str(),
          form.until(now, offset),
        ),
        (
          expected.0,
          expected.1,
          Some(expected.2.parse::<Timestamp>().unwrap()),
        ),
      );
    }

    case(
      "2027-03-14T01:30:00-05:00",
      ("2027-03-14", "3:30 AM", "2027-03-14T03:30:00-04:00"),
    );
    case(
      "2027-11-07T01:30:00-04:00",
      ("2027-11-07", "1:30 AM", "2027-11-07T01:30:00-05:00"),
    );
  }

  #[test]
  fn until() {
    #[track_caller]
    fn case(date: &str, time: &str, expected: Option<(&str, &str)>) {
      let now =
        i64::from("2026-12-16T10:00:00-05:00".parse::<Timestamp>().unwrap());

      let form = SnoozeForm {
        date: TextEdit::new(date),
        time: TextEdit::new(time),
        ..SnoozeForm::new(vec![ThreadId::generate()], now, |_| -5 * 3600)
      };

      let until = form.until(now, |_| -5 * 3600);

      assert_eq!(
        until.map(|until| (until, SnoozeForm::preview(until, -5 * 3600))),
        expected.map(|(until, preview)| {
          (until.parse::<Timestamp>().unwrap(), preview.to_owned())
        }),
      );
    }

    case(
      "2026-12-16",
      "11:00 AM",
      Some((
        "2026-12-16T11:00:00-05:00",
        "Wakes Wednesday, December 16 at 11:00 AM",
      )),
    );
    case(
      "2027-03-01",
      "18:30",
      Some((
        "2027-03-01T18:30:00-05:00",
        "Wakes Monday, March 1 at 6:30 PM",
      )),
    );
    case(
      "2026-12-17",
      "9pm",
      Some((
        "2026-12-17T21:00:00-05:00",
        "Wakes Thursday, December 17 at 9:00 PM",
      )),
    );
    case("2026-12-16", "9:59 AM", None);
    case("2027-02-30", "9:00 AM", None);
    case("2027-01-9223372036854775807", "9:00 AM", None);
    case("2027-9223372036854775807-01", "9:00 AM", None);
    case("2026-12-17", "13:00 PM", None);
    case("foo", "bar", None);
  }
}
