use super::*;

#[derive(Args)]
pub(crate) struct ServerArguments {
  #[arg(
    long,
    default_value = ADDRESS,
    global = true,
    help = "Connect to server at <SERVER>"
  )]
  server: SocketAddr,
}

impl ServerArguments {
  pub(crate) async fn client(
    &self,
    data: &Utf8Path,
  ) -> Result<(Client, UnboundedReceiver<Notification>)> {
    let token = Token::load_or_generate(data)?;

    Ok(Client::connect(self.server, &token.to_string()).await?)
  }

  pub(crate) async fn connect(&self, data: &Utf8Path) -> Result<Remote> {
    Remote::connect(self.server, data).await
  }
}
