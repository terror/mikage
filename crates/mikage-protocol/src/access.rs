#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[expect(clippy::arbitrary_source_item_ordering)]
pub enum Access {
  Plan,
  Supervised,
  AcceptEdits,
  Auto,
  Full,
}

impl Access {
  #[must_use]
  pub fn of(mode: &str) -> Option<Self> {
    match mode {
      "acceptEdits" | "workspace-write" => Some(Self::AcceptEdits),
      "agent" | "auto" => Some(Self::Auto),
      "agent-full-access" | "build" | "bypassPermissions" | "full-access" => {
        Some(Self::Full)
      }
      "default" | "manual" | "read-only" => Some(Self::Supervised),
      "plan" => Some(Self::Plan),
      _ => None,
    }
  }

  #[must_use]
  pub fn read_only(self) -> bool {
    match self {
      Self::AcceptEdits | Self::Auto | Self::Full | Self::Supervised => false,
      Self::Plan => true,
    }
  }

  #[must_use]
  pub fn within(mode: &str, ceiling: &str) -> bool {
    matches!(
      (Self::of(mode), Self::of(ceiling)),
      (Some(mode), Some(ceiling)) if mode <= ceiling,
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn within() {
    #[track_caller]
    fn case(mode: &str, ceiling: &str, expected: bool) {
      assert_eq!(Access::within(mode, ceiling), expected);
    }

    case("plan", "default", true);
    case("default", "read-only", true);
    case("bypassPermissions", "acceptEdits", false);
    case("foo", "bypassPermissions", false);
    case("plan", "foo", false);
  }
}
