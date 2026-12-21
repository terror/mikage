use super::*;

#[derive(Parser)]
pub(crate) struct Set {
  #[arg(help = "Set <KEY>")]
  key: SettingKey,
  #[arg(long, default_value = "global", help = Config::SCOPE)]
  scope: Scope,
  #[arg(help = "Set <KEY> to <VALUE>")]
  value: String,
}

impl Set {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    Ok(
      remote
        .client
        .run(Command::ConfigureSettings {
          changes: vec![Change {
            value: Some(self.key.value(&self.value)),
            key: self.key,
            scope: self.scope,
          }],
        })
        .await?,
    )
  }
}
