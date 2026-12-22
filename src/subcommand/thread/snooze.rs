use super::*;

#[derive(Parser)]
pub(crate) struct Snooze {
  #[arg(long, conflicts_with = "until", help = "Wake after <MINUTES> minutes")]
  minutes: Option<NonZeroU32>,
  thread: ThreadId,
  #[arg(long, help = "Wake at <UNTIL>, an RFC 3339 timestamp")]
  until: Option<Timestamp>,
}

impl Snooze {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    let until = match (self.until, self.minutes) {
      (Some(until), _) => until,
      (None, Some(minutes)) => {
        Timestamp::now() + Duration::from_mins(minutes.get().into())
      }
      (None, None) => Timestamp::INDEFINITE,
    };

    remote
      .client
      .run(Command::SnoozeThread {
        thread: self.thread,
        until: Some(until),
      })
      .await?;

    Ok(())
  }
}
