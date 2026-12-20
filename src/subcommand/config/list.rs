use super::*;

#[derive(Parser)]
pub(crate) struct List {
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(long, default_value = "global", help = Config::SCOPE)]
  scope: Scope,
}

impl List {
  pub(crate) fn run(self, remote: &Remote) -> Result {
    Config::check(remote, self.scope)?;

    let resolved = remote.state.settings().resolved(self.scope);

    let entries = resolved
      .iter()
      .map(|(key, resolved)| Entry::new(key, resolved))
      .collect::<Vec<Entry>>();

    if self.json {
      json(&entries);
      return Ok(());
    }

    for Entry { key, source, value } in entries {
      println!("{key}\t{value}\t{source}");
    }

    Ok(())
  }
}
