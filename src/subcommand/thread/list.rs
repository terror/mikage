use super::*;

#[derive(Parser)]
pub(crate) struct List {
  #[arg(long, help = "Print JSON")]
  json: bool,
}

#[derive(Serialize)]
struct Listed<'a> {
  id: ThreadId,
  running: bool,
  #[serde(flatten)]
  thread: &'a Thread,
}

impl List {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let listed = remote
      .state
      .threads()
      .iter()
      .map(|(id, thread)| Listed {
        id: *id,
        running: remote.running(*id).is_some(),
        thread,
      })
      .collect::<Vec<Listed>>();

    if self.json {
      json(&listed);
      return Ok(());
    }

    for Listed { id, thread, .. } in listed {
      let aside = if thread.archived {
        Some("archived")
      } else {
        match thread.state {
          ThreadState::Closed => Some("closed"),
          ThreadState::Open(open) => open.snoozed.map(|_| "snoozed"),
        }
      };

      let status = match (remote.state.progress(id), aside) {
        (Progress::Waiting, _) => "waiting",
        (Progress::Working, _) => "running",
        (_, Some(aside)) => aside,
        (Progress::Done | Progress::Idle, None) => "idle",
        (Progress::Failed, None) => "failed",
        (Progress::Limited, None) => "limited",
        (Progress::Paused, None) => "paused",
        (Progress::Stopped, None) => "stopped",
      };

      println!("{id}  {status:7}  {}", thread.title);
    }

    Ok(())
  }
}
