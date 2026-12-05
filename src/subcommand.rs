use {super::*, pair::Pair, serve::Serve};

mod pair;
mod serve;

#[derive(Debug, Parser)]
pub(crate) enum Subcommand {
  #[clap(about = "Show the address viewers pair with as a QR code")]
  Pair(Pair),
  #[clap(about = "Serve a tmux session to viewers")]
  Serve(Serve),
}

impl Subcommand {
  pub(crate) async fn run(self) -> Result {
    match self {
      Self::Pair(pair) => pair.run().await,
      Self::Serve(serve) => serve.run().await,
    }
  }
}
