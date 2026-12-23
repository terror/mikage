use super::*;

#[derive(
  Clone,
  Debug,
  DeserializeFromStr,
  Eq,
  Ord,
  PartialEq,
  PartialOrd,
  SerializeDisplay,
)]
pub struct Attachment(Utf8PathBuf);

impl Attachment {
  pub fn image(&self) -> Option<&'static str> {
    match self.0.extension()?.to_ascii_lowercase().as_str() {
      "gif" => Some("image/gif"),
      "jpeg" | "jpg" => Some("image/jpeg"),
      "png" => Some("image/png"),
      "webp" => Some("image/webp"),
      _ => None,
    }
  }

  pub fn name(&self) -> &str {
    self.0.file_name().unwrap()
  }

  pub fn path(&self) -> &Utf8Path {
    &self.0
  }

  pub fn video(&self) -> bool {
    self.0.extension().is_some_and(|extension| {
      matches!(
        extension.to_ascii_lowercase().as_str(),
        "m4v" | "mov" | "mp4",
      )
    })
  }
}

impl Display for Attachment {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for Attachment {
  type Err = AttachmentError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let path = Utf8PathBuf::from(s);

    ensure! {
      path.is_absolute() && path.file_name().is_some(),
      attachment_error::Relative { path },
    }

    Ok(Self(path))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Option<&str>) {
      assert_eq!(
        s.parse::<Attachment>().map_err(|err| err.to_string()),
        expected.map_or_else(
          || Ok(Attachment(s.into())),
          |message| Err(message.into()),
        ),
      );
    }

    case("/foo/bar.png", None);
    case("/foo", None);
    case("foo", Some("attachment `foo` is not an absolute file path"));
    case("/", Some("attachment `/` is not an absolute file path"));
    case(
      "/foo/..",
      Some("attachment `/foo/..` is not an absolute file path"),
    );
  }

  #[test]
  fn image() {
    #[track_caller]
    fn case(path: &str, expected: Option<&str>) {
      assert_eq!(path.parse::<Attachment>().unwrap().image(), expected);
    }

    case("/foo.gif", Some("image/gif"));
    case("/foo.jpeg", Some("image/jpeg"));
    case("/foo.JPG", Some("image/jpeg"));
    case("/foo.png", Some("image/png"));
    case("/foo.webp", Some("image/webp"));
    case("/foo.rs", None);
    case("/foo", None);
  }

  #[test]
  fn video() {
    #[track_caller]
    fn case(path: &str, expected: bool) {
      assert_eq!(path.parse::<Attachment>().unwrap().video(), expected);
    }

    case("/foo.m4v", true);
    case("/foo.mov", true);
    case("/foo.MP4", true);
    case("/foo.webm", false);
    case("/foo.png", false);
    case("/foo", false);
  }
}
