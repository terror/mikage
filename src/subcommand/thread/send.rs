use super::*;

#[derive(Parser)]
pub(crate) struct Send {
  #[arg(
    help = "Attach the file at <PATH>",
    long = "attach",
    value_name = "PATH"
  )]
  attachments: Vec<Utf8PathBuf>,
  #[arg(
    conflicts_with = "steer",
    help = "Start a new session for <PROMPT>, without the earlier messages",
    long
  )]
  fresh: bool,
  #[arg(
    long,
    help = "Start a session with <HARNESS> if <THREAD> has none, instead of \
            the default harness"
  )]
  harness: Option<HarnessName>,
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(index = 2, help = "Send <PROMPT> to the agent")]
  prompt: String,
  #[arg(long, help = "Stop the running run so <PROMPT> runs next")]
  steer: bool,
  #[arg(index = 1)]
  thread: ThreadId,
}

impl Send {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    let attachments = self
      .attachments
      .into_iter()
      .map(|path| Ok(absolute(path)?.as_str().parse::<Attachment>()?))
      .collect::<Result<Vec<Attachment>>>()?;

    let mode = if self.fresh {
      SendMode::Fresh
    } else if self.steer {
      SendMode::Steer
    } else {
      SendMode::Queue
    };

    let run = remote
      .client
      .send(self.thread, self.harness, &self.prompt, attachments, mode)
      .await?;

    if self.json {
      json(&serde_json::json!({ "run": run }));
    } else {
      println!("{run}");
    }

    Ok(())
  }
}
