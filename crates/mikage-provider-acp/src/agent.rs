use super::*;

pub struct Agent {
  pub client: Client,
  pub inbox: Inbox,
  process: Supervisor,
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
    let (process, stdin, stdout) = spawner
      .spawn(Command::new(program).args(args).envs(env), stderr)
      .context(error::Spawn { program })?
      .supervise();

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
  use {
    super::*, mikage_provider::Process, std::assert_matches,
    tokio::io::AsyncReadExt,
  };

  #[tokio::test]
  async fn exit() {
    let agent = Agent::spawn(
      &Spawner::default(),
      "sh",
      &["-c".into(), "read -r _; sleep 60 & exit".into()],
      &BTreeMap::new(),
      Stderr::Null,
    )
    .unwrap();

    assert_eq!(
      agent
        .client
        .request(v1::InitializeRequest::new(ProtocolVersion::V1))
        .await
        .unwrap_err()
        .to_string(),
      "connection closed before `initialize` response",
    );
  }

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

  #[tokio::test(start_paused = true)]
  async fn stall() {
    async fn case(pause: Duration) -> (Result, Option<Incoming>) {
      let spawner = Spawner::new(move |_, stderr| {
        Ok(Process::memory(
          stderr,
          move |mut stdin, stdout, _| async move {
            let mut buffer = vec![0; 1 << 16];

            for _ in 0..2 {
              tokio::time::sleep(pause).await;
              stdin.read_exact(&mut buffer).await.unwrap();
            }

            tokio::time::sleep(pause).await;

            drop(stdout);

            0
          },
        ))
      });

      let mut agent =
        Agent::spawn(&spawner, "foo", &[], &BTreeMap::new(), Stderr::Null)
          .unwrap();

      let request =
        v1::PromptRequest::new("foo", vec!["foo".repeat(50_000).into()]);

      let sent = agent.client.prompt(request).await;

      (sent, agent.inbox.recv().await)
    }

    assert_matches!(case(Duration::from_secs(119)).await, (Ok(()), None));

    let (sent, incoming) = case(Duration::from_secs(121)).await;

    assert_eq!(
      ErrorChain(&sent.unwrap_err()).to_string(),
      "failed to write to agent: agent stopped reading",
    );

    assert_matches!(incoming, None);
  }
}
