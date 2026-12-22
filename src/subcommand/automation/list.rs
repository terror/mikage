use super::*;

#[derive(Parser)]
pub(crate) struct List {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

#[derive(Serialize)]
#[expect(clippy::arbitrary_source_item_ordering)]
struct Listed<'a> {
  next: Option<Timestamp>,
  paused: bool,
  runs: &'a [RunId],
  skipped: Option<&'a str>,
  spec: &'a AutomationSpec,
  thread: Option<ThreadId>,
  id: AutomationId,
}

impl List {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let listed = remote
      .state
      .automations()
      .iter()
      .map(|(id, automation)| Listed {
        next: automation.next(),
        paused: automation.paused(),
        runs: &automation.runs,
        skipped: automation.skipped.as_deref(),
        spec: &automation.spec,
        thread: automation.thread,
        id: *id,
      })
      .collect::<Vec<Listed>>();

    if self.json {
      json(&listed);
      return Ok(());
    }

    for Listed {
      id,
      next,
      paused,
      spec,
      ..
    } in listed
    {
      let status = if paused { "paused" } else { "active" };

      let next = next.map_or_else(|| "-".into(), |next| next.to_string());

      println!(
        "{id}  {status:6}  {next:24}  {}  {}",
        spec.schedule, spec.title,
      );
    }

    Ok(())
  }
}
