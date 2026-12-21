use super::*;

pub fn data_dir() -> Result<Utf8PathBuf> {
  match env::var(DATA_ENV) {
    Ok(data) => return Ok(data.into()),
    Err(env::VarError::NotPresent) => {}
    Err(source) => {
      return Err(source).context(error::Variable { name: DATA_ENV });
    }
  }

  Utf8PathBuf::try_from(dirs::data_dir().context(error::DataDir)?)
    .context(error::DataDirUtf8)
    .map(|data| data.join("mikage"))
}
