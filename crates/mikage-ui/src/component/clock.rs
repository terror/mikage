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

pub(crate) fn twelve_hour(hour: u32) -> (u32, &'static str) {
  let meridiem = if hour < 12 { "AM" } else { "PM" };

  let hour = match hour % 12 {
    0 => 12,
    hour => hour,
  };

  (hour, meridiem)
}
