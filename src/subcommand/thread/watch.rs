use super::*;

#[derive(Parser)]
pub(crate) struct Watch {
  #[arg(long, help = "Print JSON lines")]
  json: bool,
  thread: ThreadId,
}

impl Watch {
  pub(crate) async fn run(self, mut remote: Remote) -> Result {
    remote.thread(self.thread)?;

    while remote.running(self.thread).is_some() {
      match remote
        .notifications
        .recv()
        .await
        .context(error::ConnectionClosed)?
      {
        Notification::Event(record) => {
          remote.state.apply(&record.event)?;

          if self.json {
            json(&ServerMessage::Event(record));
          }
        }
        Notification::Update(update) => {
          if !remote.owns(self.thread, update.session) {
            continue;
          }

          if self.json {
            json(&ServerMessage::Update { update });
          } else if let AgentEvent::MessageChunk { text } = update.event {
            print!("{text}");
            io::stdout().flush().ok();
          }
        }
      }
    }

    if !self.json {
      println!();
    }

    Ok(())
  }
}
