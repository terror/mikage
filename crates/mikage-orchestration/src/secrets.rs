use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct Secrets(BTreeMap<HarnessName, BTreeMap<String, String>>);

impl Secrets {
  const PATH: &str = "secrets.json";

  pub(crate) fn get(
    &self,
    harness: &HarnessName,
    variable: &str,
  ) -> Option<&str> {
    self.0.get(harness)?.get(variable).map(String::as_str)
  }

  pub(crate) fn load(data: &Utf8Path) -> Result<Self> {
    let path = data.join(Self::PATH);

    match std::fs::read_to_string(&path) {
      Ok(json) => {
        serde_json::from_str(&json).context(error::SecretsParse { path })
      }
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        Ok(Self::default())
      }
      Err(source) => Err(source).context(error::SecretsIo { path }),
    }
  }

  pub(crate) fn save(&self, data: &Utf8Path) -> Result {
    let path = data.join(Self::PATH);

    let temporary = data.join(format!("{}.tmp", Self::PATH));

    let json =
      serde_json::to_string_pretty(&self.0).context(error::SecretsSerialize)?;

    let write = || -> io::Result<()> {
      let mut file = std::fs::OpenOptions::new()
        .create(true)
        .mode(0o600)
        .truncate(true)
        .write(true)
        .open(&temporary)?;

      file.set_permissions(std::fs::Permissions::from_mode(0o600))?;

      file.write_all(json.as_bytes())?;

      file.sync_all()?;

      std::fs::rename(&temporary, &path)
    };

    write().context(error::SecretsIo { path: &path })
  }

  pub(crate) fn set(
    &mut self,
    harness: &HarnessName,
    variable: &str,
    value: Option<String>,
  ) {
    match value {
      Some(value) => {
        self
          .0
          .entry(harness.clone())
          .or_default()
          .insert(variable.into(), value);
      }
      None => {
        if let Some(variables) = self.0.get_mut(harness) {
          variables.remove(variable);

          if variables.is_empty() {
            self.0.remove(harness);
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn save() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    assert_eq!(Secrets::load(data).unwrap(), Secrets::default());

    let foo = "foo".parse::<HarnessName>().unwrap();

    let mut secrets = Secrets::default();

    secrets.set(&foo, "BAR", Some("baz".into()));

    secrets.set(&foo, "QUX", Some("quux".into()));

    secrets.set(&foo, "QUX", None);

    secrets.save(data).unwrap();

    let path = data.join("secrets.json");

    assert_eq!(
      std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
      0o600,
    );

    assert_eq!(
      std::fs::read_to_string(&path).unwrap(),
      "{\n  \"foo\": {\n    \"BAR\": \"baz\"\n  }\n}",
    );

    assert_eq!(Secrets::load(data).unwrap(), secrets);

    secrets.set(&foo, "BAR", None);

    assert_eq!(secrets, Secrets::default());

    std::fs::remove_file(&path).unwrap();

    std::fs::create_dir(&path).unwrap();

    assert_eq!(
      Secrets::load(data).unwrap_err().to_string(),
      format!("failed to access secrets at `{path}`"),
    );
  }
}
