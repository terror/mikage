use super::*;

pub(crate) struct Rpc {
  pending: Pending<Waiter>,
  process: tokio::sync::Mutex<Process>,
  stdin: tokio::sync::Mutex<Writer>,
}

impl Rpc {
  pub(crate) async fn kill(&self) {
    self.process.lock().await.kill().await.ok();
  }

  async fn read(
    stdout: Reader,
    pending: Pending<Waiter>,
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

      let record = match serde_json::from_slice::<Record>(&line) {
        Ok(record) => record,
        Err(error) => {
          if let Ok(Damaged::Response { id }) = serde_json::from_slice(&line)
            && let Some(sender) =
              id.parse().ok().and_then(|id| pending.remove(id))
          {
            sender.send(Err(error)).ok();
          }

          continue;
        }
      };

      let record = match record {
        Record::Response(response) => {
          let sender = response
            .id
            .as_ref()
            .and_then(|id| pending.remove(id.parse().ok()?));

          match sender {
            Some(sender) => {
              sender.send(Ok(response)).ok();
              continue;
            }
            None => Record::Response(response),
          }
        }
        record => record,
      };

      records.send(record).ok();
    }

    pending.close();
  }

  pub(crate) async fn request<C: PiCommand>(
    &self,
    command: C,
  ) -> Result<C::Response> {
    let (sender, receiver) = oneshot::channel();

    let id = self
      .pending
      .register(sender)
      .context(error::ConnectionClosed { command: C::NAME })?;

    let envelope = Envelope {
      command,
      id: Some(id.to_string()),
      kind: C::NAME,
    };

    if let Err(error) = self.write(envelope).await {
      self.pending.remove(id);
      return Err(error);
    }

    let response = receiver
      .await
      .ok()
      .context(error::ConnectionClosed { command: C::NAME })?
      .context(error::Deserialize { command: C::NAME })?;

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
      spawner,
      stderr,
    }: Spawn,
  ) -> Result<(Self, mpsc::UnboundedReceiver<Record>)> {
    let mut process = spawner
      .spawn(
        Command::new(&harness.program)
          .args(&harness.args)
          .args(args)
          .envs(&harness.env)
          .envs(env)
          .current_dir(cwd),
        stderr,
      )
      .context(error::Spawn {
        program: harness.program.clone(),
      })?;

    let (stdin, stdout) = process.pipes();

    let pending = Pending::default();

    let (records, receiver) = mpsc::unbounded_channel();

    tokio::spawn(Self::read(stdout, pending.clone(), records));

    Ok((
      Self {
        pending,
        process: tokio::sync::Mutex::new(process),
        stdin: tokio::sync::Mutex::new(stdin),
      },
      receiver,
    ))
  }

  async fn write<C: PiCommand>(&self, envelope: Envelope<C>) -> Result {
    let mut line = serde_json::to_vec(&envelope).unwrap();

    line.push(b'\n');

    let mut stdin = self.stdin.lock().await;

    stdin.write_all(&line).await.context(error::Write)?;

    stdin.flush().await.context(error::Write)
  }
}
