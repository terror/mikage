use super::*;

pub(crate) fn absolute(path: Utf8PathBuf) -> Result<Utf8PathBuf> {
  if path.is_absolute() {
    Ok(path)
  } else {
    Ok(current_dir()?.join(path))
  }
}

fn current_dir() -> Result<Utf8PathBuf> {
  Utf8PathBuf::try_from(env::current_dir().context(error::CurrentDir)?)
    .context(error::CurrentDirUtf8)
}

pub(crate) fn json(value: &impl Serialize) {
  println!("{}", serde_json::to_string(value).unwrap());
}

pub(crate) fn repository(path: Option<Utf8PathBuf>) -> Result<Utf8PathBuf> {
  path.map_or_else(current_dir, absolute)
}
