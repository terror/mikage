use super::*;

mod run;
mod serve;

#[derive(Parser)]
pub(crate) enum Subcommand {
  #[command(about = "Run a prompt in a new thread")]
  Run(run::Run),
  #[command(about = "Serve the control plane over WebSocket")]
  Serve(serve::Serve),
}

impl Subcommand {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    match self {
      Self::Run(run) => run.run(data).await,
      Self::Serve(serve) => serve.run(data).await,
    }
  }
}
