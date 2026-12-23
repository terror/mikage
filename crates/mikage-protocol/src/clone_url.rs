use super::*;

#[derive(Clone, Debug, DeserializeFromStr, PartialEq, SerializeDisplay)]
pub struct CloneUrl(String);

impl CloneUrl {
  #[must_use]
  pub fn name(&self) -> Option<&str> {
    let path = self.0.trim_end_matches('/');

    let name = path
      .strip_suffix(".git")
      .unwrap_or(path)
      .rsplit(['/', ':'])
      .next()?;

    (!matches!(name, "" | "." | "..")).then_some(name)
  }

  #[must_use]
  pub fn transport(&self) -> Option<Transport> {
    if let Some((scheme, _)) = self.0.split_once("://") {
      return match scheme {
        "file" => Some(Transport::File),
        "git" => Some(Transport::Git),
        "https" => Some(Transport::Https),
        "ssh" => Some(Transport::Ssh),
        _ => None,
      };
    }

    if let Some((helper, _)) = self.0.split_once("::")
      && !helper.is_empty()
      && helper.chars().all(|c| c.is_ascii_alphanumeric())
    {
      return None;
    }

    let slash = self.0.find('/').unwrap_or(self.0.len());

    if self.0.find(':').is_some_and(|colon| colon < slash) {
      Some(Transport::Ssh)
    } else {
      Some(Transport::File)
    }
  }
}

impl Display for CloneUrl {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for CloneUrl {
  type Err = CloneUrlError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    ensure! {
      !s.is_empty()
        && !s.starts_with('-')
        && !s.chars().any(|c| c.is_whitespace() || c.is_control()),
      clone_url_error::Invalid { url: s },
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
        s.parse::<CloneUrl>().map_err(|error| error.to_string()),
        if valid {
          Ok(CloneUrl(s.into()))
        } else {
          Err(format!("invalid clone URL `{s}`"))
        },
      );
    }

    case("https://foo/bar", true);
    case("foo@bar:baz", true);
    case("", false);
    case("-foo", false);
    case("--upload-pack=foo", false);
    case("https://foo/bar baz", false);
    case("https://foo/bar\n", false);
  }

  #[test]
  fn name() {
    #[track_caller]
    fn case(s: &str, expected: Option<&str>) {
      assert_eq!(s.parse::<CloneUrl>().unwrap().name(), expected);
    }

    case("https://foo/bar/baz.git", Some("baz"));
    case("https://foo/bar/baz/", Some("baz"));
    case("foo@bar:baz.git", Some("baz"));
    case("https://", None);
    case("https://foo/..", None);
  }

  #[test]
  fn transport() {
    #[track_caller]
    fn case(s: &str, expected: Option<Transport>) {
      assert_eq!(s.parse::<CloneUrl>().unwrap().transport(), expected);
    }

    case("https://foo/bar", Some(Transport::Https));
    case("ssh://foo/bar", Some(Transport::Ssh));
    case("foo@bar:baz", Some(Transport::Ssh));
    case("git://foo/bar", Some(Transport::Git));
    case("file:///foo", Some(Transport::File));
    case("/foo:bar", Some(Transport::File));
    case("foo/bar", Some(Transport::File));
    case("http://foo/bar", None);
    case("HTTPS://foo/bar", None);
    case("ext::foo", None);
    case("fd::3", None);
  }
}
