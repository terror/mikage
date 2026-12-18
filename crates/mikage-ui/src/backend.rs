use super::*;

pub(crate) struct Backend {
  pub(crate) sender: mpsc::Sender<Message>,
  pub(crate) waker: Waker,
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
    let path = data.join(Self::TOKEN);

    let token =
      std::fs::read_to_string(&path).context(error::TokenRead { path })?;

    Ok(Client::connect(address, token.trim()).await?)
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

    let (client, mut notifications) = if let Some(attached) = attached {
      attached
    } else {
      Self::spawn(address, &data)?;
      Self::wait(address, &data, current.as_deref()).await?
    };

    self.send(Message::Harnesses(client.harnesses().await?));

    client.subscribe(None).await?;

    while let Ok(notification) = notifications.try_recv() {
      self.send(Message::Notification(notification));
    }

    self.send(Message::Connected(Connection {
      client,
      handle: Handle::current(),
    }));

    while let Some(notification) = notifications.recv().await {
      self.send(Message::Notification(notification));
    }

    self.send(Message::Disconnected);

    Ok(())
  }

  fn data() -> Result<Utf8PathBuf> {
    if let Ok(data) = env::var("MIKAGE_DATA") {
      return Ok(data.into());
    }

    Utf8PathBuf::try_from(dirs::data_dir().context(error::DataDir)?)
      .context(error::DataDirUtf8)
      .map(|data| data.join("mikage"))
  }

  fn program() -> Result<PathBuf> {
    Ok(
      env::current_exe()
        .context(error::CurrentExe)?
        .with_file_name("mikage"),
    )
  }

  fn send(&self, message: Message) {
    self.sender.send(message).ok();
    (self.waker)();
  }

  fn spawn(address: SocketAddr, data: &Utf8Path) -> Result {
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
      .context(error::ServerSpawn { program })?;

    Ok(())
  }

  pub(crate) fn start(self) {
    std::thread::spawn(move || {
      let result = tokio::runtime::Runtime::new()
        .context(error::Runtime)
        .and_then(|runtime| runtime.block_on(self.connect()));

      if let Err(error) = result {
        self.send(Message::Error(error.to_string()));
      }
    });
  }

  async fn wait(
    address: SocketAddr,
    data: &Utf8Path,
    current: Option<&str>,
  ) -> Result<Attached> {
    let mut stale = false;

    for _ in 0..Self::ATTEMPTS {
      tokio::time::sleep(Self::RETRY).await;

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
