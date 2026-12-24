use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct OldLog {
  pub bytes: u64,
  pub path: Utf8PathBuf,
}

impl OldLog {
  const EXTENSIONS: [&str; 2] = ["log", "ts"];

  pub fn find(
    state: &State,
    data: &Utf8Path,
    now: Timestamp,
  ) -> Result<Vec<Self>> {
    let Some(days) = state.settings().delete_logs() else {
      return Ok(Vec::new());
    };

    let directory = data.join(Orchestrator::LOGS);

    let entries = match directory.read_dir_utf8() {
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        return Ok(Vec::new());
      }
      entries => entries.context(error::FolderRead { path: &directory })?,
    };

    let mut old = Vec::new();

    for entry in entries {
      let entry = entry.context(error::FolderRead { path: &directory })?;

      let path = entry.path();

      let session = path
        .file_stem()
        .filter(|_| {
          path
            .extension()
            .is_some_and(|extension| Self::EXTENSIONS.contains(&extension))
        })
        .and_then(|stem| stem.parse::<SessionId>().ok());

      let Some(session) = session else {
        continue;
      };

      let ended =
        match state.sessions().get(&session).map(|session| session.state) {
          Some(SessionState::Ended { at }) => at,
          Some(SessionState::Running) => continue,
          None => None,
        };

      let metadata = entry.metadata().context(error::FolderRead { path })?;

      let ended = match ended {
        Some(ended) => ended,
        None => DateTime::<Utc>::from(
          metadata.modified().context(error::FolderRead { path })?,
        )
        .into(),
      };

      if now.saturating_duration_since(ended) > Duration::from_hours(days * 24)
      {
        old.push(Self {
          bytes: metadata.len(),
          path: path.into(),
        });
      }
    }

    old.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(old)
  }
}
