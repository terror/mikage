use super::*;

pub(crate) struct Backend {
  pub(crate) outbox: Outbox,
}

impl Backend {
  const ATTEMPTS: u32 = 100;

  const LOG: &str = "serve.log";

  const LOGIN: Duration = Duration::from_secs(5);

  const PID: &str = "serve.pid";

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

    let start = match Self::attach(address, &data).await {
      Ok((client, mut notifications))
        if Self::stale(&data, current.as_deref(), client.hello()) =>
      {
        client.shutdown().await.ok();

        let closed = tokio::time::timeout(Self::SHUTDOWN, async {
          while notifications.recv().await.is_some() {}
        })
        .await
        .is_ok();

        if !closed {
          process::Command::new("kill")
            .arg(client.hello().pid.to_string())
            .status()
            .ok();
        }

        true
      }
      Ok(_) => false,
      Err(_) => true,
    };

    if start {
      self.send(Message::Starting);

      let shell_path = Self::login_path().await;

      let mut child = Self::spawn(address, &data, shell_path.as_deref())?;
      Self::wait(address, &data, current.as_deref(), &mut child).await?;
    }

    let mut subscription =
      Subscription::new(address, &Self::token(&data)?, current);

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
        Feed::Mismatch(skew) => self.send(Message::Mismatch(skew)),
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

  async fn login_path() -> Option<OsString> {
    let shell = env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into());

    let output = tokio::time::timeout(
      Self::LOGIN,
      tokio::process::Command::new(shell)
        .args(["-i", "-l", "-c", r#"printf '\0%s\0' "$PATH""#])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output(),
    )
    .await
    .ok()?
    .ok()?;

    Self::path(&output.stdout)
  }

  fn path(stdout: &[u8]) -> Option<OsString> {
    let mut fields = stdout.split(|byte| *byte == 0);

    fields.next()?;

    let path = fields.next().filter(|path| !path.is_empty())?;

    fields.next()?;

    Some(OsString::from_vec(path.to_vec()))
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

  fn spawn(
    address: SocketAddr,
    data: &Utf8Path,
    shell_path: Option<&OsStr>,
  ) -> Result<process::Child> {
    std::fs::create_dir_all(data)
      .context(error::DataDirCreate { path: data })?;

    let path = data.join(Self::LOG);

    let log = File::options()
      .create(true)
      .append(true)
      .open(&path)
      .context(error::ServerLog { path })?;

    let program = Self::program()?;

    let mut command = process::Command::new(&program);

    command
      .arg("--data")
      .arg(data)
      .arg("serve")
      .arg("--address")
      .arg(address.to_string())
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(log)
      .process_group(0);

    if let Some(shell_path) = shell_path {
      command.env("PATH", shell_path);
    }

    let child = command.spawn().context(error::ServerSpawn { program })?;

    let path = data.join(Self::PID);

    std::fs::write(&path, child.id().to_string())
      .context(error::ServerPid { path })?;

    Ok(child)
  }

  fn stale(data: &Utf8Path, current: Option<&str>, hello: &Hello) -> bool {
    current.is_some_and(|current| current != hello.build)
      && std::fs::read_to_string(data.join(Self::PID))
        .is_ok_and(|pid| pid.trim() == hello.pid.to_string())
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
  ) -> Result {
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
        Ok((client, _))
          if current.is_none_or(|current| client.hello().build == current) =>
        {
          return Ok(());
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

  #[test]
  fn path() {
    #[track_caller]
    fn case(stdout: &[u8], expected: Option<&str>) {
      assert_eq!(Backend::path(stdout), expected.map(OsString::from));
    }

    case(b"foo\0/bar:/baz\0", Some("/bar:/baz"));
    case(b"foo\0/bar", None);
    case(b"foo\0\0", None);
    case(b"foo", None);
  }

  #[test]
  fn stale() {
    #[track_caller]
    fn case(
      data: &Utf8Path,
      current: Option<&str>,
      build: &str,
      pid: u32,
      expected: bool,
    ) {
      assert_eq!(
        Backend::stale(
          data,
          current,
          &Hello {
            build: build.into(),
            pid,
            version: "foo".into(),
          },
        ),
        expected,
      );
    }

    let data = tempfile::tempdir().unwrap();

    let data = Utf8Path::from_path(data.path()).unwrap();

    std::fs::write(data.join(Backend::PID), "1").unwrap();

    case(data, Some("foo"), "bar", 1, true);
    case(data, Some("foo"), "bar", 2, false);
    case(data, Some("foo"), "foo", 1, false);
    case(data, None, "bar", 1, false);
  }
}
