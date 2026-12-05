use super::*;

#[derive(Debug, Parser)]
pub(crate) struct Pair {
  #[arg(
    default_value_t = Tailnet::PORT,
    help = "Show tailnet port <PORT>",
    long
  )]
  port: u16,
  #[arg(
    default_value = "tailscale",
    help = "Find this machine with tailscale program <PROGRAM>",
    long,
    value_name = "PROGRAM"
  )]
  tailscale: PathBuf,
}

impl Pair {
  pub(crate) async fn run(self) -> Result {
    let machine = Tailscale::new(self.tailscale).status().await?.machine;

    let url = format!(
      "mikage://{}",
      SocketAddr::from((machine.address()?, self.port)),
    );

    let code = QrCode::new(&url).context(error::Qr)?;

    for line in code.render::<Dense1x2>().build().lines() {
      println!("\x1b[30;47m{line}\x1b[m");
    }

    println!("{url}");

    Ok(())
  }
}
