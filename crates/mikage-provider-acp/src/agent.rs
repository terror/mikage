use super::*;

pub struct Agent {
  child: Child,
  pub client: Client,
  group: ProcessGroup,
  pub inbox: Inbox,
}

impl Agent {
  pub async fn kill(&mut self) -> Result {
    self.group.kill().await.context(error::Kill)?;
    self.child.kill().await.context(error::Kill)
  }

  pub fn spawn(
    program: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    stderr: impl Into<Stdio>,
  ) -> Result<Self> {
    let group = ProcessGroup::new().context(error::ProcessGroup)?;

    let mut command = Command::new(program);

    command
      .args(args)
      .envs(env)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(stderr)
      .process_group(group.id())
      .kill_on_drop(true);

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
      group,
      inbox,
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::os::unix::process::ExitStatusExt};

  #[tokio::test]
  async fn group() {
    let Agent {
      mut child, group, ..
    } = Agent::spawn("sleep", &["60".into()], &BTreeMap::new(), Stdio::null())
      .unwrap();

    drop(group);

    assert_eq!(child.wait().await.unwrap().signal(), Some(9));
  }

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

    assert_eq!(agent.child.try_wait().unwrap().unwrap().signal(), Some(9),);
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
