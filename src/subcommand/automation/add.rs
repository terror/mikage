use super::*;

#[derive(Parser)]
#[command(mut_group("schedule", |group| group.required(true)))]
pub(crate) struct Add {
  #[command(flatten)]
  cadence: ScheduleArguments,
  #[arg(
    long,
    help = "Run with <HARNESS> [default: the thread's harness, else the \
            default harness]"
  )]
  harness: Option<HarnessName>,
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(
    long,
    conflicts_with_all = ["repository", "thread"],
    help = "Start its thread without a project"
  )]
  no_project: bool,
  #[arg(help = "Send <PROMPT> to the agent")]
  prompt: String,
  #[arg(
    long,
    conflicts_with = "thread",
    help = "Start its thread in <REPOSITORY>"
  )]
  repository: Option<Utf8PathBuf>,
  #[arg(
    long,
    help = "Run in <THREAD> instead of a thread the first run starts"
  )]
  thread: Option<ThreadId>,
  #[arg(long, help = "Title the automation <TITLE>")]
  title: Option<String>,
}

impl Add {
  const TITLE: usize = 60;

  pub(crate) async fn run(self, remote: Remote) -> Result {
    let Some(schedule) = self.cadence.schedule() else {
      unreachable!()
    };

    let (project, locked) = if let Some(id) = self.thread {
      let thread = remote.thread(id)?;

      (thread.project, thread.harness.clone())
    } else if self.no_project {
      (remote.client.open_scratch().await?, None)
    } else {
      let repository = self.repository.map_or_else(current_dir, Ok)?;

      (remote.client.open_project(&repository).await?, None)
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
      .create_automation(
        AutomationSpec {
          config: BTreeMap::new(),
          harness,
          project,
          prompt: self.prompt,
          schedule,
          title,
        },
        self.thread,
      )
      .await?;

    if self.json {
      json(&serde_json::json!({ "automation": automation }));
    } else {
      println!("{automation}");
    }

    Ok(())
  }
}
