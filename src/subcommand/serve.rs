use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Serve {
  #[arg(
    default_value_t = Tailnet::PORT,
    help = "Listen on tailnet port <PORT>",
    long
  )]
  port: u16,
  #[arg(help = "Serve tmux session <SESSION>", long)]
  session: String,
  #[arg(
    help = "Listen for viewers on unix socket <PATH>",
    long,
    required_unless_present = "tailnet",
    value_name = "PATH"
  )]
  socket: Option<PathBuf>,
  #[arg(help = "Listen for the owner's devices on the tailnet", long)]
  tailnet: bool,
  #[arg(
    default_value = "tailscale",
    help = "Identify callers with tailscale program <PROGRAM>",
    long,
    value_name = "PROGRAM"
  )]
  tailscale: PathBuf,
  #[arg(
    help = "Find the tmux server at unix socket <PATH>",
    long,
    value_name = "PATH"
  )]
  tmux_socket: Option<PathBuf>,
}

impl Serve {
  async fn accept<L: Listener>(listener: &L, daemon: &Arc<Daemon>) -> Result {
    loop {
      let stream = listener.accept().await?;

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

    let socket = self.socket.as_deref().map(Socket::bind).transpose()?;

    let tailnet = if self.tailnet {
      Some(Tailnet::bind(Tailscale::new(self.tailscale), self.port).await?)
    } else {
      None
    };

    if let Some(path) = &self.socket {
      info!(path = %path.display(), "listening");
    }

    if let Some(tailnet) = &tailnet {
      info!(address = %tailnet.address(), "listening");
    }

    let mut terminate =
      unix::signal(SignalKind::terminate()).context(error::Signal)?;

    tokio::select! {
      result = driver => Ok(result?),
      result = Self::accept(&socket, &daemon) => result,
      result = Self::accept(&tailnet, &daemon) => result,
      result = signal::ctrl_c() => result.context(error::Signal),
      _ = terminate.recv() => Ok(()),
    }
  }
}
