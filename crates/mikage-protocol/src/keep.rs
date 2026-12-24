use super::*;

#[derive(Clone, Copy, Debug, EnumIter, Eq, PartialEq)]
pub enum Keep {
  Any,
  Tracked,
  Uncommitted,
}

impl Keep {
  pub const ALL: [Self; 3] = [Self::Uncommitted, Self::Tracked, Self::Any];

  #[must_use]
  pub fn description(self) -> &'static str {
    match self {
      Self::Any => "Includes ignored files, except node_modules.",
      Self::Tracked => "Deletes untracked and ignored files, including .env.",
      Self::Uncommitted => {
        "Keeps edits and untracked files. Deletes ignored files, including .env."
      }
    }
  }

  #[must_use]
  pub fn find(key: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|keep| keep.to_string() == key)
  }

  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Any => "Any local files",
      Self::Tracked => "Edited tracked files",
      Self::Uncommitted => "Uncommitted changes",
    }
  }
}

impl Display for Keep {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Any => write!(f, "any"),
      Self::Tracked => write!(f, "tracked"),
      Self::Uncommitted => write!(f, "uncommitted"),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn all() {
    assert!(Keep::iter().all(|keep| Keep::ALL.contains(&keep)));
  }
}
