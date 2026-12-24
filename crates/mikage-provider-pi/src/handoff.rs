use super::*;

pub(crate) struct Handoff {
  _dir: TempDir,
  path: Utf8PathBuf,
}

impl Handoff {
  const VARIABLE: &'static str = "MIKAGE_HANDOFF";

  pub(crate) fn env(&self) -> BTreeMap<String, String> {
    [(Self::VARIABLE.into(), self.path.to_string())].into()
  }

  pub(crate) fn new(mcp: Option<&Mcp>, servers: &[McpServer]) -> Result<Self> {
    let dir = tempfile::Builder::new()
      .permissions(Permissions::from_mode(0o700))
      .tempdir()
      .context(error::TempDir)?;

    let path = Utf8PathBuf::try_from(dir.path().join("handoff.json"))
      .map_err(FromPathBufError::into_io_error)
      .context(error::TempDir)?;

    let servers = servers
      .iter()
      .map(|server| match server {
        McpServer::Http { headers, name, url } => (
          name.to_string(),
          serde_json::json!({"headers": headers, "url": url}),
        ),
        McpServer::Stdio {
          args,
          command,
          env,
          name,
        } => (
          name.to_string(),
          serde_json::json!({"args": args, "command": command, "env": env}),
        ),
      })
      .collect::<serde_json::Map<String, Value>>();

    let contents = serde_json::json!({
      "instructions": mcp.map(|mcp| &mcp.instructions),
      "servers": servers,
      "token": mcp.map(|mcp| &mcp.token),
      "url": mcp.map(|mcp| &mcp.url),
    });

    File::options()
      .create_new(true)
      .mode(0o600)
      .write(true)
      .open(&path)
      .and_then(|mut file| file.write_all(contents.to_string().as_bytes()))
      .context(error::HandoffWrite { path: path.clone() })?;

    Ok(Self { _dir: dir, path })
  }
}
