use super::*;

#[derive(Parser)]
pub(crate) struct Cleanup {
  #[command(flatten)]
  server: ServerArguments,
}

impl Cleanup {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let mut remote = self.server.connect(data).await?;

    let id = remote.client.cleanup().await?;

    loop {
      if let Some(cleanup) = remote
        .state
        .cleanup()
        .filter(|cleanup| cleanup.id == id && cleanup.done())
      {
        println!("{}", cleanup.summary());

        println!("{} recovered", cleanup.bytes());

        return Ok(());
      }

      match remote.subscription.next().await {
        Feed::Disconnected | Feed::Mismatch(_) => {
          return error::ConnectionClosed.fail();
        }
        Feed::Connected(_)
        | Feed::Notification(Notification::Tail(_) | Notification::Update(_)) =>
          {}
        Feed::Notification(Notification::Event(record)) => {
          remote.state.apply(&record.event)?;
        }
      }
    }
  }
}
