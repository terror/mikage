use super::*;

pub struct Agent {
  child: Child,
  pub client: Client,
  pub inbox: Inbox,
}

impl Agent {
  pub async fn kill(&mut self) -> Result {
    self.child.kill().await.context(error::Kill)
  }

  pub fn spawn(
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    stderr: impl Into<Stdio>,
  ) -> Result<Self> {
    let mut child = Command::new(program)
      .args(args)
      .envs(env)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(stderr)
      .kill_on_drop(true)
      .spawn()
      .context(error::Spawn { program })?;

    let (client, inbox) = Client::connect(
      child.stdout.take().unwrap(),
      child.stdin.take().unwrap(),
    );

    Ok(Self {
      child,
      client,
      inbox,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn spawn() {
    let mut agent =
      Agent::spawn("cat", &[], &BTreeMap::new(), Stdio::null()).unwrap();

    let error = agent
      .client
      .request(v1::InitializeRequest::new(ProtocolVersion::V1))
      .await
      .unwrap_err();

    assert_eq!(error.to_string(), "agent returned error for `initialize`");

    agent.kill().await.unwrap();
  }

  #[test]
  fn spawn_error() {
    assert_eq!(
      Agent::spawn("/foo", &[], &BTreeMap::new(), Stdio::null())
        .err()
        .unwrap()
        .to_string(),
      "failed to spawn agent `/foo`",
    );
  }
}
