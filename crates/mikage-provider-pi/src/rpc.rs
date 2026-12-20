use super::*;

type Pending = Arc<Mutex<HashMap<String, oneshot::Sender<Response>>>>;

pub(crate) struct Rpc {
  child: tokio::sync::Mutex<Child>,
  next: AtomicU64,
  pending: Pending,
  stdin: tokio::sync::Mutex<ChildStdin>,
}

impl Rpc {
  pub(crate) async fn kill(&self) {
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

  pub(crate) async fn request<T: DeserializeOwned>(
    &self,
    command: &'static str,
    mut fields: Value,
  ) -> Result<T> {
    let id = self.next.fetch_add(1, Ordering::Relaxed).to_string();

    fields["id"] = id.clone().into();

    fields["type"] = command.into();

    let (sender, receiver) = oneshot::channel();

    self.pending.lock().unwrap().insert(id, sender);

    self.send(&fields).await?;

    let response = receiver
      .await
      .ok()
      .context(error::ConnectionClosed { command })?;

    ensure! {
      response.success,
      error::Command {
        command,
        message: response.error.unwrap_or_default(),
      },
    }

    serde_json::from_value(response.data.unwrap_or(Value::Null))
      .context(error::Deserialize { command })
  }

  pub(crate) async fn send(&self, record: &Value) -> Result {
    let mut line = record.to_string().into_bytes();

    line.push(b'\n');

    let mut stdin = self.stdin.lock().await;

    stdin.write_all(&line).await.context(error::Write)?;

    stdin.flush().await.context(error::Write)
  }

  pub(crate) fn spawn(
    harness: &Harness,
    args: &[String],
    env: &BTreeMap<String, String>,
    cwd: &Path,
    stderr: impl Into<Stdio>,
    group: Option<&ProcessGroup>,
  ) -> Result<(Self, mpsc::UnboundedReceiver<Record>)> {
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
      .kill_on_drop(true);

    if let Some(group) = group {
      command.process_group(group.id());
    }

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
        next: AtomicU64::new(0),
        pending,
        stdin: tokio::sync::Mutex::new(stdin),
      },
      receiver,
    ))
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

  #[tokio::test]
  async fn group() {
    let group = ProcessGroup::new().unwrap();

    let (rpc, _records) = Rpc::spawn(
      &Harness {
        args: vec!["60".into()],
        driver: DriverKind::Pi,
        enabled: true,
        env: BTreeMap::new(),
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label: "foo".into(),
        name: "foo".parse().unwrap(),
        program: "sleep".into(),
        versions: Versions::default(),
      },
      &[],
      &BTreeMap::new(),
      Path::new("/"),
      Stdio::null(),
      Some(&group),
    )
    .unwrap();

    drop(group);

    assert_eq!(
      rpc.child.lock().await.wait().await.unwrap().signal(),
      Some(9),
    );
  }
}
