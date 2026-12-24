use super::*;

#[derive(Clone, Debug, DeserializeFromStr, Eq, PartialEq, SerializeDisplay)]
pub struct BranchName(String);

impl BranchName {
  const FORBIDDEN: [char; 8] = [' ', '*', ':', '?', '[', '\\', '^', '~'];
}

impl Display for BranchName {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for BranchName {
  type Err = BranchNameError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    ensure! {
      s != "HEAD"
        && !s.starts_with('-')
        && !s.ends_with('.')
        && !s.contains("..")
        && !s.contains("@{")
        && !s
          .chars()
          .any(|c| c.is_ascii_control() || Self::FORBIDDEN.contains(&c))
        && s.split('/').all(|component| {
          !component.is_empty()
            && !component.starts_with('.')
            && component.strip_suffix(".lock").is_none()
        }),
      branch_name_error::Invalid { name: s },
    }

    Ok(Self(s.into()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, valid: bool) {
      assert_eq!(
        s.parse::<BranchName>().map_err(|error| error.to_string()),
        if valid {
          Ok(BranchName(s.into()))
        } else {
          Err(format!("`{s}` is not a valid branch name"))
        },
      );
    }

    case("foo", true);
    case("foo/bar", true);
    case("foo/-bar", true);
    case("foo-", true);
    case("foo./bar", true);
    case("foo.LOCK", true);
    case("foo.locks", true);
    case("foo/HEAD", true);
    case("@", true);
    case("{foo}", true);
    case("é\u{85}", true);
    case("", false);
    case("-foo", false);
    case("/foo", false);
    case("foo/", false);
    case("foo//bar", false);
    case(".foo", false);
    case("foo/.bar", false);
    case("foo.", false);
    case("foo..bar", false);
    case("foo.lock", false);
    case("foo.lock/bar", false);
    case("foo@{", false);
    case("HEAD", false);
    case("foo\n", false);
    case("foo\x7f", false);

    for c in BranchName::FORBIDDEN {
      case(&format!("foo{c}"), false);
    }
  }
}
