use super::*;

#[derive(Parser)]
pub(crate) struct Watch {
  #[arg(long, help = "Print JSON lines")]
  json: bool,
  thread: ThreadId,
}

impl Watch {
  pub(crate) async fn run(self, mut remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    for tail in std::mem::take(&mut remote.tails) {
      if !remote.owns(self.thread, tail.session) {
        continue;
      }

      if self.json {
        json(&ServerMessage::Tail { tail });
      } else {
        for item in tail.transcript.items() {
          if let Item::Message { text } = item {
            print!("{text}");
          }
        }

        io::stdout().flush().ok();
      }
    }

    while remote.running(self.thread).is_some() {
      match remote.subscription.next().await {
        Feed::Connected(_)
        | Feed::Disconnected
        | Feed::Notification(
          Notification::SetupTail(_) | Notification::Tail(_),
        ) => {}
        Feed::Mismatch(_) => return error::ConnectionClosed.fail(),
        Feed::Notification(Notification::Event(record)) => {
          remote.state.apply_at(&record.event, record.at)?;

          if self.json {
            json(&ServerMessage::Event(record));
          }
        }
        Feed::Notification(Notification::Update(update)) => {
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
