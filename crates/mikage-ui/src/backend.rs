use super::*;

pub(crate) struct Backend {
  pub(crate) sender: mpsc::Sender<Message>,
  pub(crate) waker: Waker,
}

impl Backend {
  pub(crate) fn address() -> String {
    env::var("MIKAGE_ADDRESS").unwrap_or_else(|_| ADDRESS.into())
  }

  async fn connect(&self) -> Result {
    let address = Self::address()
      .parse::<SocketAddr>()
      .context(error::Address)?;

    let data = Self::data()?;

    std::fs::create_dir_all(&data)
      .context(error::DataDirCreate { path: &data })?;

    let token = Token::load_or_generate(&data)?;

    let bearer = token.to_string();

    let connection = Client::connect(address, &bearer).await;

    let (client, mut notifications) = if let Ok(connection) = connection {
      connection
    } else {
      let daemon = Daemon::open(&data, Harness::builtins())?;

      let server = Server::bind(daemon, address, token).await?;

      tokio::spawn(server.run());

      Client::connect(address, &bearer).await?
    };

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

  fn send(&self, message: Message) {
    self.sender.send(message).ok();
    (self.waker)();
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
}
