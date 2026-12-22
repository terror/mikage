use super::*;

#[derive(Parser)]
pub(crate) struct Config {
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(index = 2, requires = "value", help = "Set <OPTION>")]
  option: Option<String>,
  #[arg(index = 1)]
  thread: ThreadId,
  #[arg(index = 3, help = "Set <OPTION> to <VALUE>")]
  value: Option<String>,
}

impl Config {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    if let (Some(option), Some(value)) = (self.option, self.value) {
      return Ok(
        remote
          .client
          .run(Command::Configure {
            option,
            thread: self.thread,
            value,
          })
          .await?,
      );
    }

    let options = remote
      .state
      .sessions()
      .values()
      .rfind(|session| {
        session.thread == self.thread && !session.options.is_empty()
      })
      .map_or(&[][..], |session| session.options.as_slice());

    if self.json {
      json(&options);
      return Ok(());
    }

    for option in options {
      println!(
        "{}\t{}\t{}",
        option.id,
        option.current,
        option
          .values
          .iter()
          .map(|value| value.value.as_str())
          .collect::<Vec<&str>>()
          .join(" "),
      );
    }

    Ok(())
  }
}
