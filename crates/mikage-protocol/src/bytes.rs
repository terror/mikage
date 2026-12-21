use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bytes(pub u64);

impl Display for Bytes {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

    if self.0 < 1000 {
      return write!(f, "{} B", self.0);
    }

    #[expect(clippy::cast_precision_loss)]
    let mut value = self.0 as f64 / 1000.0;

    let mut unit = 0;

    while value >= 999.95 && unit + 1 < UNITS.len() {
      value /= 1000.0;
      unit += 1;
    }

    write!(f, "{value:.1} {}", UNITS[unit])
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(bytes: u64, expected: &str) {
      assert_eq!(Bytes(bytes).to_string(), expected);
    }

    case(0, "0 B");
    case(999, "999 B");
    case(1000, "1.0 KB");
    case(999_949, "999.9 KB");
    case(999_950, "1.0 MB");
    case(1_234_567_890, "1.2 GB");
    case(u64::MAX, "18446744.1 TB");
  }
}
