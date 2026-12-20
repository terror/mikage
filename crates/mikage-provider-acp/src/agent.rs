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
    group: Option<&ProcessGroup>,
  ) -> Result<Self> {
    let mut command = Command::new(program);

    command
      .args(args)
      .envs(env)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(stderr)
      .kill_on_drop(true);

    if let Some(group) = group {
      command.process_group(group.id());
    }

    let mut child = command
      .spawn_exclusive()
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
  use {super::*, std::os::unix::process::ExitStatusExt};

  #[tokio::test]
  async fn group() {
    let group = ProcessGroup::new().unwrap();

    let mut agent = Agent::spawn(
      "sleep",
      &["60".into()],
      &BTreeMap::new(),
      Stdio::null(),
      Some(&group),
    )
    .unwrap();

    drop(group);

    assert_eq!(agent.child.wait().await.unwrap().signal(), Some(9));
  }

  #[tokio::test]
  async fn spawn() {
    let mut agent =
      Agent::spawn("cat", &[], &BTreeMap::new(), Stdio::null(), None).unwrap();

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
      Agent::spawn("/foo", &[], &BTreeMap::new(), Stdio::null(), None)
        .err()
        .unwrap()
        .to_string(),
      "failed to spawn agent `/foo`",
    );
  }
}
