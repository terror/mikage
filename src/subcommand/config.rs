use super::*;

mod get;
mod import;
mod list;
mod log;
mod schema;
mod set;
mod unset;

#[derive(Parser)]
pub(crate) struct Config {
  #[command(subcommand)]
  action: Action,
  #[command(flatten)]
  server: ServerArguments,
}

#[derive(Parser)]
enum Action {
  #[command(about = "Print the value of <KEY> and the scope it comes from")]
  Get(get::Get),
  #[command(about = "Import harnesses from a harnesses.toml file")]
  Import(import::Import),
  #[command(about = "List settings with their values and sources")]
  List(list::List),
  #[command(about = "List setting changes, newest first")]
  Log(log::Log),
  #[command(about = "List every setting a key can name")]
  Schema(schema::Schema),
  #[command(about = "Set <KEY> to <VALUE>")]
  Set(set::Set),
  #[command(about = "Clear <KEY>")]
  Unset(unset::Unset),
}

#[derive(Serialize)]
struct Entry<'a> {
  key: &'a SettingKey,
  source: String,
  value: &'a SettingValue,
}

impl<'a> Entry<'a> {
  fn new(key: &'a SettingKey, resolved: &'a Resolved) -> Self {
    Self {
      key,
      source: resolved
        .source
        .map_or_else(|| "default".into(), |scope| scope.to_string()),
      value: &resolved.value,
    }
  }
}

impl Config {
  const SCOPE: &str = "Use <SCOPE>: `global` or `project:ID`";

  fn check(remote: &Remote, scope: Scope) -> Result {
    if let Scope::Project(id) = scope {
      remote
        .state
        .projects()
        .get(&id)
        .context(error::ProjectNotFound { id })?;
    }

    Ok(())
  }

  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = self.server.connect(data).await?;

    match self.action {
      Action::Get(get) => get.run(remote).await,
      Action::Import(import) => import.run(remote).await,
      Action::List(list) => list.run(remote).await,
      Action::Log(log) => log.run(remote).await,
      Action::Schema(schema) => schema.run(remote).await,
      Action::Set(set) => set.run(remote).await,
      Action::Unset(unset) => unset.run(remote).await,
    }
  }
}
