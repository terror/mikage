use super::*;

fn current_dir() -> Result<Utf8PathBuf> {
  Utf8PathBuf::try_from(env::current_dir().context(error::CurrentDir)?)
    .context(error::CurrentDirUtf8)
}

pub(crate) fn json(value: &impl Serialize) {
  println!("{}", serde_json::to_string(value).unwrap());
}

pub(crate) fn repository(path: Option<Utf8PathBuf>) -> Result<Utf8PathBuf> {
  match path {
    Some(path) if path.is_absolute() => Ok(path),
    Some(path) => Ok(current_dir()?.join(path)),
    None => current_dir(),
  }
}
