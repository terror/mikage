use super::*;

pub fn fingerprint(path: &Path) -> io::Result<String> {
  Ok(
    std::fs::metadata(path)?
      .modified()?
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_nanos()
      .to_string(),
  )
}
