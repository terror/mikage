use super::*;

#[derive(Parser)]
pub(crate) struct Run {
  #[arg(long, default_value = "claude-code", help = "Run with <HARNESS>")]
  harness: HarnessName,
  #[arg(help = "Send <PROMPT> to the agent")]
  prompt: String,
  #[arg(long, help = "Create thread in <REPOSITORY>")]
  repository: Option<Utf8PathBuf>,
}

impl Run {
  fn decision(answer: &str) -> Decision {
    match answer.trim() {
      "a" | "always" => Decision::AllowAlways,
      "y" | "yes" => Decision::AllowOnce,
      _ => Decision::RejectOnce,
    }
  }

  fn print(update: Update) {
    match update.update {
      v1::SessionUpdate::AgentMessageChunk(v1::ContentChunk {
        content: v1::ContentBlock::Text(text),
        ..
      }) => {
        print!("{}", text.text);
        io::stdout().flush().ok();
      }
      v1::SessionUpdate::ToolCall(call) => println!("\n→ {}", call.title),
      _ => {}
    }
  }

  pub(crate) async fn run(self, daemon: Daemon) -> Result {
    let repository = match self.repository {
      Some(repository) => repository,
      None => {
        Utf8PathBuf::try_from(env::current_dir().context(error::CurrentDir)?)
          .context(error::CurrentDirUtf8)?
      }
    };

    let thread = daemon.create_thread(&repository, &self.prompt).await?;

    let session = daemon.start_session(thread, &self.harness).await?;

    let mut updates = daemon.updates();

    let mut state = daemon.subscribe();

    let mut prompt = tokio::spawn({
      let daemon = daemon.clone();
      async move { daemon.prompt(session, &self.prompt).await }
    });

    let mut stdin = BufReader::new(tokio::io::stdin()).lines();

    let stop = loop {
      tokio::select! {
        result = &mut prompt => break result.unwrap()?,
        Ok(update) = updates.recv() => Self::print(update),
        Ok(()) = state.changed() => {
          let pending = state
            .borrow_and_update()
            .pending_approvals()
            .map(|(id, approval)| (*id, approval.title.clone()))
            .collect::<Vec<_>>();

          for (id, title) in pending {
            print!("\nallow {title}? [y]es/[a]lways/[N]o ");
            io::stdout().flush().ok();

            let answer = stdin
              .next_line()
              .await
              .context(error::Stdin)?
              .unwrap_or_default();

            daemon.resolve(id, Self::decision(&answer)).await?;
          }
        }
      }
    };

    daemon.end_session(session).await?;

    let worktree = daemon.subscribe().borrow().threads()[&thread]
      .worktree
      .clone();

    println!("\n{stop:?}: {worktree}");

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn decision() {
    #[track_caller]
    fn case(answer: &str, expected: Decision) {
      assert_eq!(Run::decision(answer), expected);
    }

    case("a\n", Decision::AllowAlways);
    case("always", Decision::AllowAlways);
    case("y", Decision::AllowOnce);
    case("yes\n", Decision::AllowOnce);
    case("", Decision::RejectOnce);
    case("n", Decision::RejectOnce);
    case("foo", Decision::RejectOnce);
  }
}
