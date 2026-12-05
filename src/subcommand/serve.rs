use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Serve {
  #[arg(help = "Serve tmux session <SESSION>", long)]
  session: String,
  #[arg(
    help = "Listen for viewers on unix socket <PATH>",
    long,
    value_name = "PATH"
  )]
  socket: PathBuf,
  #[arg(
    help = "Find the tmux server at unix socket <PATH>",
    long,
    value_name = "PATH"
  )]
  tmux_socket: Option<PathBuf>,
}

impl Serve {
  async fn accept(socket: &Socket, daemon: &Arc<Daemon>) -> Result {
    loop {
      let stream = socket.accept().await?;

      let daemon = daemon.clone();

      tokio::spawn(async move {
        if let Err(error) = daemon.serve(stream).await {
          warn!(%error, "connection failed");
        }
      });
    }
  }

  pub(crate) fn run(self) -> Result {
    Runtime::new()
      .context(error::Runtime)?
      .block_on(self.serve())
  }

  async fn serve(self) -> Result {
    let (client, updates) =
      Client::attach(self.tmux_socket.as_deref(), &self.session).await?;

    let (daemon, driver) = Daemon::new(client, updates);

    let socket = Socket::bind(&self.socket)?;

    let mut terminate =
      unix::signal(SignalKind::terminate()).context(error::Signal)?;

    tokio::select! {
      result = driver => Ok(result?),
      result = Self::accept(&socket, &daemon) => result,
      result = signal::ctrl_c() => result.context(error::Signal),
      _ = terminate.recv() => Ok(()),
    }
  }
}
