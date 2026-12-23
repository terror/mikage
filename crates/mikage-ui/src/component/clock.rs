pub(crate) const MONTHS: [&str; 12] = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

pub(crate) const WEEKDAYS: [&str; 7] = [
  "Sunday",
  "Monday",
  "Tuesday",
  "Wednesday",
  "Thursday",
  "Friday",
  "Saturday",
];

pub(crate) fn clock(hour: u32, minute: u32) -> String {
  let (hour, meridiem) = twelve_hour(hour);

  format!("{hour}:{minute:02} {meridiem}")
}

pub(crate) fn timecode(seconds: f64) -> String {
  #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
  let seconds = seconds.max(0.0) as u64;

  let (hours, minutes, seconds) =
    (seconds / 3600, seconds / 60 % 60, seconds % 60);

  if hours > 0 {
    format!("{hours}:{minutes:02}:{seconds:02}")
  } else {
    format!("{minutes}:{seconds:02}")
  }
}

pub(crate) fn twelve_hour(hour: u32) -> (u32, &'static str) {
  let meridiem = if hour < 12 { "AM" } else { "PM" };

  let hour = match hour % 12 {
    0 => 12,
    hour => hour,
  };

  (hour, meridiem)
}

#[cfg(test)]
mod tests {
  #[test]
  fn timecode() {
    #[track_caller]
    fn case(seconds: f64, expected: &str) {
      assert_eq!(super::timecode(seconds), expected);
    }

    case(0.0, "0:00");
    case(3.9, "0:03");
    case(72.0, "1:12");
    case(3723.0, "1:02:03");
  }
}
