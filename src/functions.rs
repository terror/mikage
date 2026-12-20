use super::*;

pub(crate) fn current_dir() -> Result<Utf8PathBuf> {
  Utf8PathBuf::try_from(env::current_dir().context(error::CurrentDir)?)
    .context(error::CurrentDirUtf8)
}

pub(crate) fn json(value: &impl Serialize) {
  println!("{}", serde_json::to_string(value).unwrap());
}
