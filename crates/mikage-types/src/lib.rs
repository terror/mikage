use {
  serde::{Deserialize, Serialize},
  snafu::{OptionExt, Snafu},
  std::{
    backtrace::Backtrace,
    fmt::{self, Display, Formatter},
    str::FromStr,
  },
};

#[cfg(feature = "hegeltest")]
use hegel::DefaultGenerator;

pub use {
  error::Error, pane_id::PaneId, session_id::SessionId, size::Size,
  window_id::WindowId,
};

mod error;
mod pane_id;
mod session_id;
mod size;
mod window_id;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn identifier(sigil: char, identifier: &str) -> Result<u32> {
  identifier
    .strip_prefix(sigil)
    .and_then(integer)
    .context(error::Identifier { identifier })
}

fn integer<T: FromStr>(integer: &str) -> Option<T> {
  integer
    .bytes()
    .all(|byte| byte.is_ascii_digit())
    .then(|| integer.parse().ok())?
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn identifiers() {
    assert_eq!("%1".parse::<PaneId>().unwrap(), PaneId(1));
    assert_eq!("$2".parse::<SessionId>().unwrap(), SessionId(2));
    assert_eq!("@3".parse::<WindowId>().unwrap(), WindowId(3));

    assert_eq!(PaneId(1).to_string(), "%1");
    assert_eq!(SessionId(2).to_string(), "$2");
    assert_eq!(WindowId(3).to_string(), "@3");
  }

  #[test]
  fn invalid_identifiers() {
    #[track_caller]
    fn case(identifier: &str) {
      assert_eq!(
        identifier.parse::<PaneId>().unwrap_err().to_string(),
        format!("invalid identifier `{identifier}`"),
      );
    }

    case("");
    case("%");
    case("1");
    case("@1");
    case("%+1");
    case("%1 ");
    case("%4294967296");

    assert_eq!(
      "%1".parse::<SessionId>().unwrap_err().to_string(),
      "invalid identifier `%1`",
    );

    assert_eq!(
      "%1".parse::<WindowId>().unwrap_err().to_string(),
      "invalid identifier `%1`",
    );
  }
}
