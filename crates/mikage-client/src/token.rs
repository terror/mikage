use super::*;

pub fn token(data: &Utf8Path) -> Result<String> {
  let path = data.join(TOKEN_FILE);

  match std::fs::read_to_string(&path) {
    Ok(token) => Ok(token.trim().into()),
    Err(source) if source.kind() == io::ErrorKind::NotFound => {
      Err(source).context(error::TokenMissing { path })
    }
    Err(source) => Err(source).context(error::TokenRead { path }),
  }
}
