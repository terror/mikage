use super::*;

#[derive(Parser)]
#[command(version)]
pub(crate) struct Arguments {
  #[arg(long, help = "Store state in <DATA>")]
  data: Option<Utf8PathBuf>,
  #[command(subcommand)]
  subcommand: Subcommand,
}

impl Arguments {
  fn data(&self) -> Result<Utf8PathBuf> {
    if let Some(data) = &self.data {
      return Ok(data.clone());
    }

    Utf8PathBuf::try_from(dirs::data_dir().context(error::DataDir)?)
      .context(error::DataDirUtf8)
      .map(|data| data.join("mikage"))
  }

  pub(crate) fn run(self) -> Result {
    let data = self.data()?;

    let runtime = tokio::runtime::Runtime::new().context(error::Runtime)?;

    let result = runtime.block_on(self.subcommand.run(&data));

    runtime.shutdown_background();

    result
  }
}
