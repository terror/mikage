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
  pub fn redacted(url: &str) -> Option<String> {
    Self::secret(url).map(|(_, url)| url)
  }

  fn secret(url: &str) -> Option<(CloneUrlError, String)> {
    let (scheme, rest) = url.split_once("://")?;

    let (authority, path) =
      rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));

    let (userinfo, host) = authority.rsplit_once('@')?;

    match scheme {
      "git" | "ssh" => {
        let (user, _) = userinfo.split_once(':')?;

        Some((
          CloneUrlError::Password,
          format!("{scheme}://{user}@{host}{path}"),
        ))
      }
      _ => Some((
        CloneUrlError::Credentials,
        format!("{scheme}://{host}{path}"),
      )),
    }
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
    if let Some((error, _)) = Self::secret(s) {
      return Err(error);
    }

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
    fn case(s: &str, error: Option<&str>) {
      assert_eq!(
        s.parse::<CloneUrl>().map_err(|error| error.to_string()),
        match error {
          Some(error) => Err(error.into()),
          None => Ok(CloneUrl(s.into())),
        },
      );
    }

    case("https://foo/bar", None);
    case("foo@bar:baz", None);
    case("git@foo:bar.git", None);
    case("ssh://git@foo/bar.git", None);
    case("https://foo/bar:baz@qux", None);
    case("", Some("invalid clone URL ``"));
    case("-foo", Some("invalid clone URL `-foo`"));
    case(
      "--upload-pack=foo",
      Some("invalid clone URL `--upload-pack=foo`"),
    );
    case(
      "https://foo/bar baz",
      Some("invalid clone URL `https://foo/bar baz`"),
    );
    case(
      "https://foo/bar\n",
      Some("invalid clone URL `https://foo/bar\n`"),
    );
    let credentials = "Remove the credentials from the clone URL and use a \
                       Git credential helper instead.";

    case("https://foo@bar/baz.git", Some(credentials));
    case("https://foo:bar@baz/qux.git", Some(credentials));
    case(
      "ssh://foo:bar@baz/qux",
      Some(
        "Remove the password from the clone URL and use a Git credential \
         helper instead.",
      ),
    );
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
