use super::*;

#[derive(Parser)]
pub(crate) struct Get {
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(help = "Print the value of <KEY>")]
  key: SettingKey,
  #[arg(long, default_value = "global", help = Config::SCOPE)]
  scope: Scope,
}

impl Get {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, remote: Remote) -> Result {
    Config::check(&remote, self.scope)?;

    let resolved = remote
      .state
      .settings()
      .resolve(self.scope, &self.key)
      .context(error::SettingUnset {
        key: self.key.clone(),
      })?;

    let entry = Entry::new(&self.key, &resolved);

    if self.json {
      json(&entry);
    } else {
      println!("{}\t{}", entry.value, entry.source);
    }

    Ok(())
  }
}
