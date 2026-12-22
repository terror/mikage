use super::*;

#[derive(Parser)]
pub(crate) struct Serve {
  #[arg(
    long,
    default_value = ADDRESS,
    env = ADDRESS_ENV,
    help = "Listen on <ADDRESS>"
  )]
  address: SocketAddr,
  #[arg(
    long,
    default_value = MCP_ADDRESS,
    help = "Serve MCP tools to agents on <MCP_ADDRESS>"
  )]
  mcp_address: SocketAddr,
}

impl Serve {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let orchestrator = Orchestrator::open(
      data,
      Drivers::default(),
      HarnessConfig::load(data)?,
      Timing::default(),
    )?;

    orchestrator.probe();

    let credentials = Arc::new(Credentials::default());

    let listener = Listener::bind(
      self.mcp_address,
      credentials.clone(),
      mikage_tools::registry(&orchestrator),
    )
    .await?;

    let bridge =
      Utf8PathBuf::try_from(env::current_exe().context(error::CurrentExe)?)
        .context(error::CurrentExeUtf8)?;

    let token = Token::load_or_generate(data)?;

    let build = mikage_client::fingerprint(bridge.as_std_path()).context(
      error::Fingerprint {
        path: bridge.clone(),
      },
    )?;

    let server = Server::bind(
      orchestrator.clone(),
      self.address,
      token,
      &build,
      HEARTBEAT,
    )
    .await?;

    if cfg!(target_os = "macos") {
      orchestrator.keep_awake(|| {
        Process::spawn(
          tokio::process::Command::new("caffeinate").arg("-i"),
          Stdio::null(),
        )
      });
    }

    orchestrator.serve(Some(Arc::new(Tools {
      bridge,
      credentials,
      url: listener.url.clone(),
    })));

    eprintln!("listening on ws://{}", server.local_addr()?);

    eprintln!("serving MCP on {}", listener.url);

    server.run().await?;

    Ok(())
  }
}
