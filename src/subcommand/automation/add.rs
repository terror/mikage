use super::*;

#[derive(Parser)]
#[command(group(ArgGroup::new("schedule").required(true)))]
pub(crate) struct Add {
  #[arg(
    long,
    group = "schedule",
    help = "Run once at <AT>, an RFC 3339 timestamp"
  )]
  at: Option<Timestamp>,
  #[arg(
    long,
    group = "schedule",
    help = "Run on 5-field cron expression <CRON> in local time"
  )]
  cron: Option<Cron>,
  #[arg(long, group = "schedule", help = "Run every <EVERY> minutes")]
  every: Option<NonZeroU32>,
  #[arg(
    long,
    help = "Run with <HARNESS> [default: the thread's harness, else the \
            default harness]"
  )]
  harness: Option<HarnessName>,
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(help = "Send <PROMPT> to the agent")]
  prompt: String,
  #[arg(
    long,
    conflicts_with = "thread",
    help = "Create threads in <REPOSITORY>"
  )]
  repository: Option<Utf8PathBuf>,
  #[arg(long, help = "Send to <THREAD> instead of a new thread per run")]
  thread: Option<ThreadId>,
  #[arg(long, help = "Title the automation <TITLE>")]
  title: Option<String>,
}

impl Add {
  const TITLE: usize = 60;

  pub(crate) async fn run(self, remote: Remote) -> Result {
    let schedule = match (self.at, self.cron, self.every) {
      (Some(at), _, _) => Schedule::Once { at },
      (_, Some(expression), _) => Schedule::Cron { expression },
      (_, _, Some(minutes)) => Schedule::Interval { minutes },
      (None, None, None) => unreachable!(),
    };

    let (project, destination, locked) = if let Some(id) = self.thread {
      let thread = remote.thread(id)?;

      (
        thread.project,
        Destination::Thread { thread: id },
        thread.harness.clone(),
      )
    } else {
      let repository = match self.repository {
        Some(repository) => repository,
        None => {
          Utf8PathBuf::try_from(env::current_dir().context(error::CurrentDir)?)
            .context(error::CurrentDirUtf8)?
        }
      };

      (
        remote.client.open_project(&repository).await?,
        Destination::NewThread,
        None,
      )
    };

    let harness = self
      .harness
      .or(locked)
      .unwrap_or_else(|| remote.state.settings().harness(Some(project)));

    let title = self.title.unwrap_or_else(|| {
      self
        .prompt
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(Self::TITLE)
        .collect()
    });

    let automation = remote
      .client
      .create_automation(AutomationSpec {
        config: BTreeMap::new(),
        destination,
        harness,
        project,
        prompt: self.prompt,
        schedule,
        title,
      })
      .await?;

    if self.json {
      json(&serde_json::json!({ "automation": automation }));
    } else {
      println!("{automation}");
    }

    Ok(())
  }
}
