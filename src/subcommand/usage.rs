use super::*;

#[derive(Parser)]
pub(crate) struct Usage {
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[command(flatten)]
  server: ServerArguments,
}

#[derive(Serialize)]
struct Summary<'a> {
  harness: &'a HarnessName,
  model: Option<&'a str>,
  #[serde(flatten)]
  total: UsageTotal,
}

impl Usage {
  fn cost(total: &UsageTotal) -> String {
    if total.cost.is_empty() {
      return "-".into();
    }

    total
      .cost
      .iter()
      .map(|(currency, amount)| format!("{amount:.2} {currency}"))
      .collect::<Vec<String>>()
      .join(", ")
  }

  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = self.server.connect(data).await?;

    let mut totals =
      BTreeMap::<(&HarnessName, Option<&str>), UsageTotal>::new();

    for entry in remote.state.usage() {
      totals
        .entry((&entry.harness, entry.usage.model.as_deref()))
        .or_default()
        .add(&entry.usage);
    }

    let summaries = totals
      .into_iter()
      .map(|((harness, model), total)| Summary {
        harness,
        model,
        total,
      })
      .collect::<Vec<Summary>>();

    if self.json {
      json(&summaries);
      return Ok(());
    }

    for Summary {
      harness,
      model,
      total,
    } in summaries
    {
      println!(
        "{harness}  {}  {}  {}",
        model.unwrap_or("-"),
        total.tokens.total(),
        Self::cost(&total),
      );
    }

    Ok(())
  }
}
