use super::*;

#[derive(Parser)]
pub(crate) struct Import {
  #[arg(help = "Import the harnesses in <PATH>")]
  path: Utf8PathBuf,
}

impl Import {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    Ok(
      remote
        .client
        .run(Command::ConfigureSettings {
          changes: HarnessConfig::import(&self.path)?,
        })
        .await?,
    )
  }
}
