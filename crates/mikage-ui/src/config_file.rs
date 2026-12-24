use super::*;

pub(crate) trait ConfigFile: DeserializeOwned + Serialize {
  const FILE: &'static str;

  const NAME: &'static str;

  fn directory() -> Result<Utf8PathBuf> {
    if let Ok(config) = env::var("MIKAGE_CONFIG") {
      return Ok(config.into());
    }

    Utf8PathBuf::try_from(dirs::config_dir().context(error::ConfigDir)?)
      .context(error::ConfigDirUtf8)
      .map(|config| config.join("mikage"))
  }

  fn load(path: &Utf8Path, base: &Self) -> Result<Option<Self>> {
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

    let context = error::ConfigParse {
      name: Self::NAME,
      path,
    };

    let base = serde_json::to_value(base)
      .and_then(serde_json::from_value::<Map<String, Value>>)
      .context(context)?;

    let file =
      serde_json::from_str::<Map<String, Value>>(&json).context(context)?;

    serde_json::from_value(Value::Object(
      base.into_iter().chain(file).collect(),
    ))
    .map(Some)
    .context(context)
  }

  fn path() -> Result<Utf8PathBuf> {
    Ok(Self::directory()?.join(Self::FILE))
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

    path
      .replace(|file| writeln!(file, "{json}"))
      .context(error::ConfigWrite {
        name: Self::NAME,
        path,
      })
  }
}
