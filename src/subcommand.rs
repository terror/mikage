use {super::*, serve::Serve};

mod serve;

#[derive(Debug, Parser)]
pub(crate) enum Subcommand {
  #[clap(about = "Serve a tmux session to viewers")]
  Serve(Serve),
}

impl Subcommand {
  pub(crate) fn run(self) -> Result {
    match self {
      Self::Serve(serve) => serve.run(),
    }
  }
}
