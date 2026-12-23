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
  jobs: &'a [Job],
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
    let thread = remote.state.thread(self.thread)?;

    let runs = remote
      .state
      .runs_of(self.thread)
      .map(|(id, run)| ShownRun { id, run })
      .collect::<Vec<ShownRun>>();

    if self.json {
      json(&Shown {
        id: self.thread,
        jobs: remote
          .state
          .jobs(self.thread)
          .map_or_default(|(_, jobs)| jobs),
        runs,
        thread,
      });

      return Ok(());
    }

    println!("{}\n{}", thread.title, thread.worktree);

    match &thread.worktree_state {
      WorktreeState::Cancelled => println!("[worktree setup cancelled]"),
      WorktreeState::Failed { message } => {
        println!("[worktree failed: {message}]");
      }
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup { .. } => {}
    }

    for (id, run) in remote.state.conversation(self.thread) {
      if run.origin == Origin::Harness {
        println!("\n* {}", run.prompt);
      } else {
        println!("\n> {}", run.prompt);
      }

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
        RunState::Limited { message, resets } => {
          let limit = remote.state.limit(self.thread);

          match (limit, resets) {
            (Some((limited, UsageLimit::Resuming { at })), _)
              if limited == id =>
            {
              println!("[limited: {message}, resumes {at}]");
            }
            (_, Some(at)) => println!("[limited: {message}, resets {at}]"),
            (_, None) => println!("[limited: {message}]"),
          }
        }
        RunState::Cancelled => println!("[cancelled]"),
        RunState::Queued => println!("[queued]"),
        RunState::Running => println!("[running]"),
      }
    }

    for (_, approval) in remote.state.pending(self.thread) {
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

    Ok(())
  }
}
