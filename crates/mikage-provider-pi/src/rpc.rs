use super::*;

type Pending = Arc<Mutex<HashMap<String, oneshot::Sender<Response>>>>;

pub(crate) struct Rpc {
  child: tokio::sync::Mutex<Child>,
  group: tokio::sync::Mutex<ProcessGroup>,
  next: AtomicU64,
  pending: Pending,
  stdin: tokio::sync::Mutex<ChildStdin>,
}

impl Rpc {
  pub(crate) async fn kill(&self) {
    self.group.lock().await.kill().await.ok();
    self.child.lock().await.kill().await.ok();
  }

  async fn read(
    stdout: ChildStdout,
    pending: Pending,
    records: mpsc::UnboundedSender<Record>,
  ) {
    let mut reader = BufReader::new(stdout);

    let mut line = Vec::new();

    loop {
      line.clear();

      match reader.read_until(b'\n', &mut line).await {
        Ok(0) | Err(_) => break,
        Ok(_) => {}
      }

      let Ok(record) = serde_json::from_slice::<Record>(&line) else {
        continue;
      };

      let record = match record {
        Record::Response(response) => {
          let sender = response
            .id
            .as_ref()
            .and_then(|id| pending.lock().unwrap().remove(id));

          match sender {
            Some(sender) => {
              sender.send(response).ok();
              continue;
            }
            None => Record::Response(response),
          }
        }
        record => record,
      };

      records.send(record).ok();
    }

    pending.lock().unwrap().clear();
  }

  pub(crate) async fn request<C: PiCommand>(
    &self,
    command: C,
  ) -> Result<C::Response> {
    let id = self.next.fetch_add(1, Ordering::Relaxed).to_string();

    let (sender, receiver) = oneshot::channel();

    self.pending.lock().unwrap().insert(id.clone(), sender);

    self
      .write(Envelope {
        command,
        id: Some(id),
        kind: C::NAME,
      })
      .await?;

    let response = receiver
      .await
      .ok()
      .context(error::ConnectionClosed { command: C::NAME })?;

    ensure! {
      response.success,
      error::Command {
        command: C::NAME,
        message: response.error.unwrap_or_default(),
      },
    }

    serde_json::from_value(response.data.unwrap_or(Value::Null))
      .context(error::Deserialize { command: C::NAME })
  }

  pub(crate) async fn send<C: PiCommand>(&self, command: C) -> Result {
    self
      .write(Envelope {
        command,
        id: None,
        kind: C::NAME,
      })
      .await
  }

  pub(crate) fn spawn(
    Spawn {
      args,
      cwd,
      env,
      harness,
      stderr,
    }: Spawn,
  ) -> Result<(Self, mpsc::UnboundedReceiver<Record>)> {
    let group = ProcessGroup::new().context(error::ProcessGroup)?;

    let mut command = Command::new(&harness.program);

    command
      .args(&harness.args)
      .args(args)
      .envs(&harness.env)
      .envs(env)
      .current_dir(cwd)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(stderr)
      .process_group(group.id())
      .kill_on_drop(true);

    let mut child = command.spawn_exclusive().context(error::Spawn {
      program: harness.program.clone(),
    })?;

    let pending = Pending::default();

    let (records, receiver) = mpsc::unbounded_channel();

    tokio::spawn(Self::read(
      child.stdout.take().unwrap(),
      pending.clone(),
      records,
    ));

    let stdin = child.stdin.take().unwrap();

    Ok((
      Self {
        child: tokio::sync::Mutex::new(child),
        group: tokio::sync::Mutex::new(group),
        next: AtomicU64::new(0),
        pending,
        stdin: tokio::sync::Mutex::new(stdin),
      },
      receiver,
    ))
  }

  async fn write<C: PiCommand>(&self, envelope: Envelope<C>) -> Result {
    let mut line = serde_json::to_vec(&envelope).context(error::Serialize {
      command: envelope.kind,
    })?;

    line.push(b'\n');

    let mut stdin = self.stdin.lock().await;

    stdin.write_all(&line).await.context(error::Write)?;

    stdin.flush().await.context(error::Write)
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::Exposure,
    mikage_provider::{DriverKind, Instructions, Versions},
    std::os::unix::process::ExitStatusExt,
  };

  fn sleep() -> Rpc {
    Rpc::spawn(Spawn {
      args: Vec::new(),
      cwd: Path::new("/"),
      env: BTreeMap::new(),
      harness: &Harness {
        args: vec!["60".into()],
        driver: DriverKind::Pi,
        enabled: true,
        env: BTreeMap::new(),
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label: "foo".into(),
        name: "foo".parse().unwrap(),
        program: "sleep".into(),
        text: None,
        versions: Versions::default(),
      },
      stderr: Stdio::null(),
    })
    .unwrap()
    .0
  }

  #[tokio::test]
  async fn group() {
    let rpc = sleep();

    drop(rpc.group);

    assert_eq!(
      rpc.child.lock().await.wait().await.unwrap().signal(),
      Some(9),
    );
  }

  #[tokio::test]
  async fn kill() {
    let rpc = sleep();

    rpc.kill().await;

    assert_eq!(
      rpc.child.lock().await.try_wait().unwrap().unwrap().signal(),
      Some(9),
    );
  }
}
