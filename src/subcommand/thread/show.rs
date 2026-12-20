use super::*;

#[derive(Parser)]
pub(crate) struct Show {
  #[arg(long, help = "Print JSON")]
  json: bool,
  thread: ThreadId,
}

#[derive(Serialize)]
struct Shown<'a> {
  id: ThreadId,
  runs: Vec<ShownRun<'a>>,
  #[serde(flatten)]
  thread: &'a Thread,
}

#[derive(Serialize)]
struct ShownRun<'a> {
  id: RunId,
  #[serde(flatten)]
  run: &'a Run,
}

impl Show {
  #[expect(clippy::unused_async, clippy::unused_async_trait_impl)]
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let thread = remote.thread(self.thread)?;

    let runs = remote
      .state
      .runs()
      .iter()
      .filter(|(_, run)| run.thread == self.thread)
      .map(|(id, run)| ShownRun { id: *id, run })
      .collect::<Vec<ShownRun>>();

    if self.json {
      json(&Shown {
        id: self.thread,
        runs,
        thread,
      });

      return Ok(());
    }

    println!("{}\n{}", thread.title, thread.worktree);

    for ShownRun { run, .. } in runs.iter().filter(|shown| !shown.run.rewound) {
      println!("\n> {}", run.prompt);

      for attachment in &run.attachments {
        println!("+ {attachment}");
      }

      for item in run.transcript.items() {
        if let Item::Message { text } = item {
          println!("{text}");
        }
      }

      match &run.state {
        RunState::Completed { stop_reason } => println!("[{stop_reason:?}]"),
        RunState::Failed { message } => println!("[failed: {message}]"),
        RunState::Cancelled => println!("[cancelled]"),
        RunState::Queued => println!("[queued]"),
        RunState::Running => println!("[running]"),
      }
    }

    for (_, approval) in remote.state.pending_approvals() {
      if remote.owns(self.thread, approval.session) {
        println!(
          "? {}: {}",
          approval.title,
          approval
            .options
            .iter()
            .map(|option| option.id.as_str())
            .collect::<Vec<&str>>()
            .join(", "),
        );
      }
    }

    Ok(())
  }
}
