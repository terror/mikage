use super::*;

#[derive(Args)]
pub(crate) struct ServerArguments {
  #[arg(
    long,
    default_value = ADDRESS,
    env = ADDRESS_ENV,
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
    Ok(Client::connect(self.server, &mikage_client::token(data)?).await?)
  }

  pub(crate) async fn connect(&self, data: &Utf8Path) -> Result<Remote> {
    Remote::connect(self.server, data).await
  }
}
