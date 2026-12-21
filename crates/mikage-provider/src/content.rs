use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
  File(Attachment),
  Image { data: String, mime: &'static str },
}

impl Content {
  pub fn read(attachment: &Attachment, images: bool) -> Result<Self> {
    let Some(mime) = attachment.image().filter(|_| images) else {
      return Ok(Self::File(attachment.clone()));
    };

    let bytes = fs::read(attachment.path()).context(error::ReadAttachment {
      attachment: attachment.clone(),
    })?;

    Ok(Self::Image {
      data: BASE64_STANDARD.encode(bytes),
      mime,
    })
  }

  pub fn read_all(
    attachments: &[Attachment],
    images: bool,
  ) -> Result<Vec<Self>> {
    attachments
      .iter()
      .map(|attachment| Self::read(attachment, images))
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::ErrorChain, tempfile::TempDir};

  #[test]
  fn read() {
    let dir = TempDir::new().unwrap();

    let attachment = |name: &str| {
      let path = dir.path().join(name);

      fs::write(&path, "foo").unwrap();

      path.to_str().unwrap().parse::<Attachment>().unwrap()
    };

    let image = attachment("bar.png");

    let file = attachment("bar.rs");

    assert_eq!(
      Content::read(&image, true).unwrap(),
      Content::Image {
        data: "Zm9v".into(),
        mime: "image/png",
      },
    );

    assert_eq!(
      Content::read(&image, false).unwrap(),
      Content::File(image.clone()),
    );

    assert_eq!(
      Content::read_all(std::slice::from_ref(&file), true).unwrap(),
      vec![Content::File(file.clone())],
    );

    assert_eq!(Content::read(&file, true).unwrap(), Content::File(file));

    assert_eq!(
      ErrorChain(
        &Content::read(&"/foo/bar.png".parse().unwrap(), true).unwrap_err(),
      )
      .to_string(),
      "failed to read attachment `/foo/bar.png`: No such file or directory (os error 2)",
    );
  }
}
