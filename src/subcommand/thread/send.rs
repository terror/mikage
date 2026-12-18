use super::*;

#[derive(Parser)]
pub(crate) struct Send {
  #[arg(
    long,
    default_value = "claude-code",
    help = "Start a session with <HARNESS> if <THREAD> has none"
  )]
  harness: HarnessName,
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(index = 2, help = "Send <PROMPT> to the agent")]
  prompt: String,
  #[arg(index = 1)]
  thread: ThreadId,
}

impl Send {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    let session = match remote.sessions(self.thread).first() {
      Some(session) => *session,
      None => {
        remote
          .client
          .start_session(self.thread, self.harness)
          .await?
      }
    };

    let run = remote.client.prompt(session, &self.prompt).await?;

    if self.json {
      json(&serde_json::json!({ "run": run, "session": session }));
    } else {
      println!("{run}");
    }

    Ok(())
  }
}
