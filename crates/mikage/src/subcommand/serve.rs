use super::*;

#[derive(Parser)]
pub(crate) struct Serve {
  #[arg(long, default_value = "127.0.0.1:7271", help = "Listen on <ADDRESS>")]
  address: SocketAddr,
}

impl Serve {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let daemon = Daemon::open(data, Harness::builtins())?;

    let token = Token::load_or_generate(data)?;

    let server = Server::bind(daemon, self.address, token).await?;

    eprintln!("listening on ws://{}", server.local_addr()?);

    server.run().await?;

    Ok(())
  }
}
