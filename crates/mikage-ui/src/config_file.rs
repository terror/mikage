use super::*;

pub(crate) trait ConfigFile: DeserializeOwned + Serialize {
  const FILE: &'static str;

  const NAME: &'static str;

  fn load(path: &Utf8Path) -> Result<Option<Self>> {
    let json = match std::fs::read_to_string(path) {
      Ok(json) => json,
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
      Err(error) => {
        return Err(error).context(error::ConfigRead {
          name: Self::NAME,
          path,
        });
      }
    };

    serde_json::from_str(&json)
      .map(Some)
      .context(error::ConfigParse {
        name: Self::NAME,
        path,
      })
  }

  fn path() -> Result<Utf8PathBuf> {
    if let Ok(config) = env::var("MIKAGE_CONFIG") {
      return Ok(Utf8PathBuf::from(config).join(Self::FILE));
    }

    Utf8PathBuf::try_from(dirs::config_dir().context(error::ConfigDir)?)
      .context(error::ConfigDirUtf8)
      .map(|config| config.join("mikage").join(Self::FILE))
  }

  fn save(&self, path: &Utf8Path) -> Result {
    if let Some(parent) = path.parent() {
      std::fs::create_dir_all(parent).context(error::ConfigWrite {
        name: Self::NAME,
        path,
      })?;
    }

    let json = serde_json::to_string_pretty(self)
      .context(error::ConfigSerialize { name: Self::NAME })?;

    std::fs::write(path, json + "\n").context(error::ConfigWrite {
      name: Self::NAME,
      path,
    })
  }
}
