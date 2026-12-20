use super::*;

#[derive(Parser)]
pub(crate) struct Schema {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

impl Schema {
  pub(crate) fn run(self) {
    if self.json {
      json(&Definition::ALL);
      return;
    }

    for definition in Definition::ALL {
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
  }
}
