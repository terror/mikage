use super::*;

#[derive(Parser)]
pub(crate) struct Log {
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(help = "Only list changes to <KEY>")]
  key: Option<SettingKey>,
}

#[derive(Serialize)]
struct Logged<'a> {
  at: Option<Timestamp>,
  key: &'a SettingKey,
  scope: Scope,
  sequence: u64,
  value: Option<&'a SettingValue>,
}

impl Log {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let logged = remote
      .changes
      .iter()
      .rev()
      .filter_map(|record| {
        let Event::SettingChanged { key, scope, value } = &record.event else {
          return None;
        };

        Some(Logged {
          at: record.at,
          key,
          scope: *scope,
          sequence: record.sequence,
          value: value.as_ref(),
        })
      })
      .filter(|logged| self.key.as_ref().is_none_or(|key| key == logged.key))
      .collect::<Vec<Logged>>();

    if self.json {
      json(&logged);
      return Ok(());
    }

    for Logged {
      at,
      key,
      scope,
      value,
      ..
    } in logged
    {
      println!(
        "{}\t{scope}\t{key}\t{}",
        at.map_or_else(|| "-".into(), |at| at.to_string()),
        value.map_or_else(|| "-".into(), ToString::to_string),
      );
    }

    Ok(())
  }
}
