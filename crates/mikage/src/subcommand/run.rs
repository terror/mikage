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
  fn print(update: Update) {
    match update.event {
      AgentEvent::MessageChunk { text } => {
        print!("{text}");
        io::stdout().flush().ok();
      }
      AgentEvent::ThoughtChunk { .. } => {}
      AgentEvent::ToolCall { title, .. } => println!("\n→ {title}"),
    }
  }

  fn response(options: &[ApprovalOption], answer: &str) -> ApprovalResponse {
    answer
      .trim()
      .parse::<usize>()
      .ok()
      .and_then(|n| options.get(n.checked_sub(1)?))
      .map_or(ApprovalResponse::Declined, |option| {
        ApprovalResponse::Selected {
          option: option.id.clone(),
        }
      })
  }

  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let daemon = Daemon::open(data, Harness::builtins())?;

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

    let mut state = daemon.state();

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
            .map(|(id, approval)| (*id, approval.clone()))
            .collect::<Vec<_>>();

          for (id, approval) in pending {
            println!("\n{}", approval.title);

            for (i, option) in approval.options.iter().enumerate() {
              println!("  {}. {}", i + 1, option.name);
            }

            print!("choice (blank to decline): ");
            io::stdout().flush().ok();

            let answer = stdin
              .next_line()
              .await
              .context(error::Stdin)?
              .unwrap_or_default();

            daemon
              .resolve(id, Self::response(&approval.options, &answer))
              .await?;
          }
        }
      }
    };

    daemon.end_session(session).await?;

    let worktree = daemon.state().borrow().threads()[&thread].worktree.clone();

    println!("\n{stop:?}: {worktree}");

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::ApprovalOptionKind};

  #[test]
  fn response() {
    #[track_caller]
    fn case(answer: &str, expected: &ApprovalResponse) {
      let options = ["foo", "bar"]
        .map(|id| ApprovalOption {
          id: id.into(),
          kind: ApprovalOptionKind::AllowOnce,
          name: id.into(),
        })
        .to_vec();

      assert_eq!(&Run::response(&options, answer), expected);
    }

    let foo = ApprovalResponse::Selected {
      option: "foo".into(),
    };

    let bar = ApprovalResponse::Selected {
      option: "bar".into(),
    };

    case("1", &foo);
    case("2\n", &bar);
    case("", &ApprovalResponse::Declined);
    case("0", &ApprovalResponse::Declined);
    case("3", &ApprovalResponse::Declined);
    case("foo", &ApprovalResponse::Declined);
  }
}
