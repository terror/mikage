use super::*;

#[derive(Parser)]
pub(crate) struct Serve {
  #[arg(long, default_value = ADDRESS, help = "Listen on <ADDRESS>")]
  address: SocketAddr,
}

impl Serve {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let orchestrator = Orchestrator::open(data, Acp, Acp::harnesses())?;

    let token = Token::load_or_generate(data)?;

    let server = Server::bind(orchestrator, self.address, token).await?;

    eprintln!("listening on ws://{}", server.local_addr()?);

    server.run().await?;

    Ok(())
  }
}
