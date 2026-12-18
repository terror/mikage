use super::*;

mod run;

#[derive(Parser)]
pub(crate) enum Subcommand {
  #[command(about = "Run a prompt in a new thread")]
  Run(run::Run),
}

impl Subcommand {
  pub(crate) async fn run(self, daemon: Daemon) -> Result {
    match self {
      Self::Run(run) => run.run(daemon).await,
    }
  }
}
