use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(feature = "hegeltest", derive(DefaultGenerator))]
pub struct Size {
  pub columns: u16,
  pub rows: u16,
}

impl Display for Size {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}x{}", self.columns, self.rows)
  }
}

impl FromStr for Size {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    s.split_once('x')
      .and_then(|(columns, rows)| {
        Some(Self {
          columns: integer(columns)?,
          rows: integer(rows)?,
        })
      })
      .context(error::Size { size: s })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn invalid() {
    #[track_caller]
    fn case(size: &str) {
      assert_eq!(
        size.parse::<Size>().unwrap_err().to_string(),
        format!("invalid size `{size}`"),
      );
    }

    case("");
    case("1");
    case("x");
    case("1x");
    case("x2");
    case("1x+2");
    case("1x2x3");
    case("65536x1");
  }

  #[test]
  fn round_trip() {
    let size = Size {
      columns: 1,
      rows: 2,
    };

    assert_eq!(size.to_string(), "1x2");
    assert_eq!("1x2".parse::<Size>().unwrap(), size);
  }
}
