use super::*;

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectFile {
  #[serde(default)]
  pub(crate) clone: Vec<ClonePath>,
  #[serde(default)]
  pub(crate) setup: Vec<SetupCommand>,
}

impl ProjectFile {
  const PATH: &str = "mikage.toml";

  pub(crate) async fn load(worktree: &Utf8Path) -> Result<Self> {
    let path = worktree.join(Self::PATH);

    let text = match tokio::fs::read_to_string(&path).await {
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        return Ok(Self::default());
      }
      result => result.context(error::ProjectFileRead { path: &path })?,
    };

    toml::from_str(&text).context(error::ProjectFileParse { path })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[tokio::test]
  async fn load() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap();

    assert_eq!(
      ProjectFile::load(path).await.unwrap(),
      ProjectFile::default(),
    );

    std::fs::write(
      path.join("mikage.toml"),
      "clone = [\"foo\"]\nsetup = [\"bar\"]",
    )
    .unwrap();

    assert_eq!(
      ProjectFile::load(path).await.unwrap(),
      ProjectFile {
        clone: vec!["foo".parse().unwrap()],
        setup: vec![SetupCommand("bar".into())],
      },
    );

    std::fs::write(path.join("mikage.toml"), "baz = 1").unwrap();

    assert_eq!(
      ProjectFile::load(path).await.unwrap_err().to_string(),
      format!("failed to parse `{path}/mikage.toml`"),
    );
  }
}
