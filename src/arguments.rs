use super::*;

#[derive(Debug, Parser)]
#[clap(about, author, version)]
pub(crate) struct Arguments {
  #[clap(subcommand)]
  subcommand: Subcommand,
}

impl Arguments {
  pub(crate) fn run(self) -> Result {
    Runtime::new()
      .context(error::Runtime)?
      .block_on(self.subcommand.run())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, clap::CommandFactory};

  #[test]
  fn command() {
    Arguments::command().debug_assert();
  }
}
