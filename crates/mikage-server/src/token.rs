use super::*;

#[derive(Debug, PartialEq)]
pub struct Token(String);

impl Token {
  const FILE: &str = "token";

  pub fn load_or_generate(data: &Utf8Path) -> Result<Self> {
    let path = data.join(Self::FILE);

    match std::fs::read_to_string(&path) {
      Ok(token) => Ok(Self(token.trim().into())),
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        let token = Uuid::new_v4().simple().to_string();

        let temporary =
          data.join(format!("{}.{}", Self::FILE, Uuid::new_v4().simple()));

        std::fs::create_dir_all(data)
          .and_then(|()| {
            std::fs::OpenOptions::new()
              .create_new(true)
              .mode(0o600)
              .write(true)
              .open(&temporary)
          })
          .and_then(|mut file| file.write_all(token.as_bytes()))
          .context(error::TokenWrite { path: &temporary })?;

        let linked = std::fs::hard_link(&temporary, &path);

        std::fs::remove_file(&temporary)
          .context(error::TokenWrite { path: &temporary })?;

        match linked {
          Ok(()) => Ok(Self(token)),
          Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            Self::load_or_generate(data)
          }
          Err(source) => Err(source).context(error::TokenWrite { path }),
        }
      }
      Err(source) => Err(source).context(error::TokenRead { path }),
    }
  }
}

impl Display for Token {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::os::unix::fs::PermissionsExt, tempfile::TempDir};

  #[test]
  fn load_or_generate() {
    let dir = TempDir::new().unwrap();

    let data = Utf8PathBuf::try_from(dir.path().join("foo")).unwrap();

    let token = Token::load_or_generate(&data).unwrap();

    assert_eq!(token.to_string().len(), 32);

    assert_eq!(
      std::fs::metadata(data.join("token"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777,
      0o600,
    );

    assert_eq!(Token::load_or_generate(&data).unwrap(), token);

    assert_eq!(
      std::fs::read_dir(&data)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>(),
      ["token"],
    );
  }
}
