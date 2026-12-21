use super::*;

#[derive(Parser)]
pub(crate) struct Unset {
  #[arg(help = "Clear <KEY>")]
  key: SettingKey,
  #[arg(long, default_value = "global", help = Config::SCOPE)]
  scope: Scope,
}

impl Unset {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    Ok(
      remote
        .client
        .run(Command::ConfigureSettings {
          changes: vec![Change {
            key: self.key,
            scope: self.scope,
            value: None,
          }],
        })
        .await?,
    )
  }
}
