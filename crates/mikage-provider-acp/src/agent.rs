use super::*;

pub struct Agent {
  pub client: Client,
  pub inbox: Inbox,
  process: Process,
}

impl Agent {
  pub async fn kill(&mut self) -> Result {
    self.process.kill().await.context(error::Kill)
  }

  pub fn spawn(
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    stderr: impl Into<Stdio>,
  ) -> Result<Self> {
    let mut process =
      Process::spawn(Command::new(program).args(args).envs(env), stderr)
        .context(error::Spawn { program })?;

    let (stdin, stdout) = process.pipes();

    let (client, inbox) = Client::connect(stdout, stdin);

    Ok(Self {
      client,
      inbox,
      process,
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

  #[tokio::test]
  async fn spawn_error() {
    assert_eq!(
      Agent::spawn("/foo", &[], &BTreeMap::new(), Stdio::null())
        .err()
        .unwrap()
        .to_string(),
      "failed to spawn agent `/foo`",
    );
  }
}
