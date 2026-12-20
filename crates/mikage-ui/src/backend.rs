use super::*;

pub(crate) struct Backend {
  pub(crate) outbox: Outbox,
}

impl Backend {
  const ATTEMPTS: u32 = 100;

  const LOG: &str = "serve.log";

  const RETRY: Duration = Duration::from_millis(100);

  const SHUTDOWN: Duration = Duration::from_secs(5);

  const TOKEN: &str = "token";

  pub(crate) fn address() -> String {
    env::var("MIKAGE_ADDRESS").unwrap_or_else(|_| ADDRESS.into())
  }

  async fn attach(address: SocketAddr, data: &Utf8Path) -> Result<Attached> {
    Ok(Client::connect(address, &Self::token(data)?).await?)
  }

  async fn connect(&self) -> Result {
    let address = Self::address()
      .parse::<SocketAddr>()
      .context(error::Address)?;

    let data = Self::data()?;

    let current = Self::program()
      .ok()
      .and_then(|program| mikage_client::fingerprint(&program).ok());

    let attached = match Self::attach(address, &data).await {
      Ok((client, notifications))
        if current.is_none() || client.build() == current.as_deref() =>
      {
        Some((client, notifications))
      }
      Ok((client, mut notifications)) => {
        client.shutdown().await.ok();

        let closed = tokio::time::timeout(Self::SHUTDOWN, async {
          while notifications.recv().await.is_some() {}
        })
        .await
        .is_ok();

        if !closed && let Some(pid) = client.pid() {
          process::Command::new("kill")
            .arg(pid.to_string())
            .status()
            .ok();
        }

        None
      }
      Err(_) => None,
    };

    let (client, notifications) = if let Some(attached) = attached {
      attached
    } else {
      let mut child = Self::spawn(address, &data)?;
      Self::wait(address, &data, current.as_deref(), &mut child).await?
    };

    let mut subscription =
      Subscription::new(address, &Self::token(&data)?, client, notifications)
        .await?;

    loop {
      match subscription.next().await {
        Feed::Connected(client) => {
          match client.harnesses().await {
            Ok(harnesses) => self.send(Message::Harnesses(harnesses)),
            Err(error) => self.send(Message::Error(error.to_string())),
          }

          self.send(Message::Connected(Arc::new(Socket {
            client,
            handle: Handle::current(),
          })));
        }
        Feed::Disconnected => self.send(Message::Disconnected),
        Feed::Notification(notification) => {
          self.send(Message::Notification(notification));
        }
      }
    }
  }

  fn data() -> Result<Utf8PathBuf> {
    if let Ok(data) = env::var("MIKAGE_DATA") {
      return Ok(data.into());
    }

    Utf8PathBuf::try_from(dirs::data_dir().context(error::DataDir)?)
      .context(error::DataDirUtf8)
      .map(|data| data.join("mikage"))
  }

  fn failure(log: &str) -> String {
    let lines = log.lines().collect::<Vec<&str>>();

    let Some(start) =
      lines.iter().rposition(|line| line.starts_with("error: "))
    else {
      return "exited without an error".into();
    };

    lines[start..]
      .iter()
      .map(|line| {
        line
          .trim_start_matches("error: ")
          .trim_start()
          .trim_start_matches("└─ ")
      })
      .filter(|line| !line.is_empty())
      .collect::<Vec<&str>>()
      .join(": ")
  }

  fn program() -> Result<PathBuf> {
    Ok(
      env::current_exe()
        .context(error::CurrentExe)?
        .with_file_name("mikage"),
    )
  }

  fn send(&self, message: Message) {
    self.outbox.send(message);
  }

  fn spawn(address: SocketAddr, data: &Utf8Path) -> Result<process::Child> {
    std::fs::create_dir_all(data)
      .context(error::DataDirCreate { path: data })?;

    let path = data.join(Self::LOG);

    let log = File::options()
      .create(true)
      .append(true)
      .open(&path)
      .context(error::ServerLog { path })?;

    let program = Self::program()?;

    process::Command::new(&program)
      .arg("--data")
      .arg(data)
      .arg("serve")
      .arg("--address")
      .arg(address.to_string())
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(log)
      .process_group(0)
      .spawn()
      .context(error::ServerSpawn { program })
  }

  pub(crate) fn start(self) {
    std::thread::spawn(move || {
      let result = tokio::runtime::Runtime::new()
        .context(error::Runtime)
        .and_then(|runtime| runtime.block_on(self.connect()));

      if let Err(error) = result {
        self.send(Message::Failed(error.to_string()));
      }
    });
  }

  fn token(data: &Utf8Path) -> Result<String> {
    let path = data.join(Self::TOKEN);

    Ok(
      std::fs::read_to_string(&path)
        .context(error::TokenRead { path })?
        .trim()
        .into(),
    )
  }

  async fn wait(
    address: SocketAddr,
    data: &Utf8Path,
    current: Option<&str>,
    child: &mut process::Child,
  ) -> Result<Attached> {
    let mut stale = false;

    for _ in 0..Self::ATTEMPTS {
      tokio::time::sleep(Self::RETRY).await;

      if let Ok(Some(_)) = child.try_wait() {
        let log =
          std::fs::read_to_string(data.join(Self::LOG)).unwrap_or_default();

        return error::ServerExit {
          message: Self::failure(&log),
        }
        .fail();
      }

      match Self::attach(address, data).await {
        Ok(attached) if current.is_none() || attached.0.build() == current => {
          return Ok(attached);
        }
        Ok(_) => stale = true,
        Err(_) => {}
      }
    }

    if stale {
      return error::ServerStale { address }.fail();
    }

    error::ServerStart {
      log: data.join(Self::LOG),
    }
    .fail()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn failure() {
    #[track_caller]
    fn case(log: &str, expected: &str) {
      assert_eq!(Backend::failure(log), expected);
    }

    case("", "exited without an error");
    case("foo\nerror: bar\n", "bar");
    case("error: foo\nerror: bar\n       └─ baz\n", "bar: baz");
  }
}
