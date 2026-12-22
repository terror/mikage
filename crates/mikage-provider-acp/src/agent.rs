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
    spawner: &Spawner,
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    stderr: Stderr,
  ) -> Result<Self> {
    let mut process = spawner
      .spawn(Command::new(program).args(args).envs(env), stderr)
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
    let mut agent = Agent::spawn(
      &Spawner::default(),
      "cat",
      &[],
      &BTreeMap::new(),
      Stderr::Null,
    )
    .unwrap();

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
      Agent::spawn(
        &Spawner::default(),
        "/foo",
        &[],
        &BTreeMap::new(),
        Stderr::Null
      )
      .err()
      .unwrap()
      .to_string(),
      "failed to spawn agent `/foo`",
    );
  }
}
