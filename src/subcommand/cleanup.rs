use super::*;

#[derive(Parser)]
pub(crate) struct Cleanup {
  #[arg(
    long,
    help = "List the old logs the next sweep removes, and remove nothing"
  )]
  logs: bool,
  #[command(flatten)]
  server: ServerArguments,
}

impl Cleanup {
  fn logs(remote: &Remote, data: &Utf8Path) -> Result {
    let old = OldLog::find(&remote.state, data, Timestamp::now())?;

    for log in &old {
      println!("{}\t{}", log.path, Bytes(log.bytes));
    }

    println!(
      "{} removable, {}",
      old.len(),
      Bytes(old.iter().map(|log| log.bytes).sum()),
    );

    Ok(())
  }

  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let mut remote = self.server.connect(data).await?;

    if self.logs {
      return Self::logs(&remote, data);
    }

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

      remote.next().await?;
    }
  }
}
