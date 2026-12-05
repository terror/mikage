use super::*;

pub(crate) struct Tailnet {
  address: SocketAddr,
  listener: TcpListener,
  owner: UserId,
  tailscale: Tailscale,
}

impl Tailnet {
  pub(crate) const PORT: u16 = 7433;

  pub(crate) fn address(&self) -> SocketAddr {
    self.address
  }

  pub(crate) async fn bind(tailscale: Tailscale, port: u16) -> Result<Self> {
    let machine = tailscale.status().await?.machine;

    let address = SocketAddr::from((machine.address()?, port));

    let listener = TcpListener::bind(address)
      .await
      .context(error::TailnetBind { address })?;

    Ok(Self {
      address: listener
        .local_addr()
        .context(error::TailnetBind { address })?,
      listener,
      owner: machine.user,
      tailscale,
    })
  }
}

impl Listener for Tailnet {
  type Stream = TcpStream;

  async fn accept(&self) -> Result<TcpStream> {
    loop {
      let (stream, address) =
        self.listener.accept().await.context(error::TailnetAccept {
          address: self.address,
        })?;

      match self.tailscale.whois(address).await {
        Ok(whois) if whois.owned_by(self.owner) => {
          stream.set_nodelay(true).ok();
          return Ok(stream);
        }
        Ok(_) => warn!(%address, "rejected stranger"),
        Err(error) => warn!(%address, %error, "rejected unidentified caller"),
      }
    }
  }
}
