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
  pub const FILE: u64 = 2 << 30;

  pub const IMAGE: u64 = 10 << 20;

  pub const IMAGES: u64 = 80 << 20;

  pub const LIMIT: usize = 100;

  pub fn admit<'a>(
    attachments: impl IntoIterator<Item = (&'a Self, u64)>,
  ) -> Result<(), AttachmentRefusal> {
    let mut images = 0;

    for (index, (attachment, size)) in attachments.into_iter().enumerate() {
      let name = attachment.name();

      ensure!(index < Self::LIMIT, attachment_refusal::Count);

      ensure!(!attachment.unsupported(), attachment_refusal::Type { name });

      ensure!(size > 0, attachment_refusal::Empty { name });

      let limit = if attachment.image().is_some() {
        images += size;
        Self::IMAGE
      } else {
        Self::FILE
      };

      ensure!(size <= limit, attachment_refusal::Size { limit, name });

      ensure!(images <= Self::IMAGES, attachment_refusal::Total);
    }

    Ok(())
  }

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

  fn unsupported(&self) -> bool {
    self.0.extension().is_some_and(|extension| {
      matches!(
        extension.to_ascii_lowercase().as_str(),
        "arw"
          | "cr2"
          | "cr3"
          | "icns"
          | "jp2"
          | "jxl"
          | "nef"
          | "orf"
          | "psd"
          | "raf"
          | "rw2"
          | "tga"
          | "xbm",
      )
    })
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
  fn admit() {
    #[track_caller]
    fn case(attachments: &[(&str, u64)], expected: Option<&str>) {
      let attachments = attachments
        .iter()
        .map(|(path, size)| (path.parse::<Attachment>().unwrap(), *size))
        .collect::<Vec<(Attachment, u64)>>();

      assert_eq!(
        Attachment::admit(
          attachments
            .iter()
            .map(|(attachment, size)| (attachment, *size)),
        )
        .map_err(|refusal| refusal.to_string()),
        expected.map_or(Ok(()), |message| Err(message.into())),
      );
    }

    case(&[], None);

    case(
      &[
        ("/foo.png", Attachment::IMAGE),
        ("/bar", Attachment::FILE),
        ("/baz.heic", Attachment::IMAGE + 1),
      ],
      None,
    );

    case(&[("/foo.png", Attachment::IMAGE); 8], None);
    case(&[("/foo", 1); Attachment::LIMIT], None);

    case(
      &[("/foo", 1); Attachment::LIMIT + 1],
      Some("You can attach up to 100 files per message."),
    );

    case(
      &[("/foo", 1), ("/bar/baz.rs", 0)],
      Some("'baz.rs' is empty or could not be read."),
    );

    case(
      &[("/foo.JPG", Attachment::IMAGE + 1)],
      Some("'foo.JPG' exceeds the 10 MB attachment limit."),
    );

    case(
      &[("/foo", Attachment::FILE + 1)],
      Some("'foo' exceeds the 2 GB attachment limit."),
    );

    case(
      &[("/foo.png", Attachment::IMAGE); 9],
      Some(
        "Images can total up to 80 MiB per message. Use smaller images or \
         send fewer at once.",
      ),
    );

    case(
      &[("/foo.PSD", 1)],
      Some(
        "'foo.PSD' is not a supported image type. Attach GIF, JPEG, PNG, or \
         WebP images.",
      ),
    );
  }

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
