use super::*;

#[derive(Parser)]
pub(crate) struct Schema {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

impl Schema {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, _remote: Remote) -> Result {
    if self.json {
      json(&Definition::all().collect::<Vec<&Definition>>());
      return Ok(());
    }

    for definition in Definition::all() {
      println!(
        "{}\t{}\t{}\t{}\t{}\t{}",
        definition.key,
        <&str>::from(definition.kind),
        definition.default.unwrap_or("-"),
        definition
          .scopes
          .iter()
          .map(|scope| <&str>::from(*scope))
          .collect::<Vec<&str>>()
          .join(","),
        <&str>::from(definition.risk),
        definition.description,
      );
    }

    Ok(())
  }
}
