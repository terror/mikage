use super::*;

#[derive(Parser)]
pub(crate) struct Run {
  #[arg(long, help = "Work in the current checkout instead of a new worktree")]
  checkout: bool,
  #[arg(long, help = "Run with <HARNESS> instead of the default harness")]
  harness: Option<HarnessName>,
  #[arg(help = "Send <PROMPT> to the agent")]
  prompt: String,
  #[arg(long, help = "Create thread in <REPOSITORY>")]
  repository: Option<Utf8PathBuf>,
  #[command(flatten)]
  server: ServerArguments,
}

impl Run {
  async fn attempt(client: &Client, command: Command) -> Result {
    match client.run(command).await {
      Err(mikage_client::Error::Remote { .. }) | Ok(()) => Ok(()),
      Err(error) => Err(error.into()),
    }
  }

  async fn follow(
    client: &Client,
    mut notifications: UnboundedReceiver<Notification>,
    run: RunId,
  ) -> Result<State> {
    let mut state = State::default();

    let mut stdin = BufReader::new(tokio::io::stdin()).lines();

    let mut interrupt = pin!(tokio::signal::ctrl_c());

    let mut pending = VecDeque::<ApprovalId>::new();

    loop {
      tokio::select! {
        result = &mut interrupt => {
          result.context(error::Signal)?;
          interrupt.set(tokio::signal::ctrl_c());
          Self::attempt(client, Command::Cancel { run }).await?;
        }
        line = stdin.next_line(), if !pending.is_empty() => {
          let answer = line.context(error::Stdin)?.unwrap_or_default();

          if let Some(id) = pending.pop_front() {
            let approval = &state.approvals()[&id];

            Self::attempt(
              client,
              Command::Resolve {
                approval: id,
                response: Self::response(
                  approval.input,
                  &approval.options,
                  &answer,
                ),
              },
            )
            .await?;
          }

          if let Some(id) = pending.front() {
            Self::prompt(&state.approvals()[id]);
          }
        }
        notification = notifications.recv() => {
          match notification.context(error::ConnectionClosed)? {
            Notification::Event(record) => {
              state.apply_at(&record.event, record.at)?;

              if state
                .runs()
                .get(&run)
                .is_some_and(|run| !run.state.is_active())
              {
                return Ok(state);
              }

              let front = pending.front().copied();

              if let Event::ApprovalRequested { id, session, .. } =
                record.event
                && state
                  .runs()
                  .get(&run)
                  .is_some_and(|run| run.session == Some(session))
              {
                pending.push_back(id);
              }

              pending.retain(|id| {
                state.pending_approvals().any(|(other, _)| other == *id)
              });

              if let Some(id) = pending.front()
                && front != Some(*id)
              {
                Self::prompt(&state.approvals()[id]);
              }
            }
            Notification::SetupTail(_) | Notification::Tail(_) => {}
            Notification::Update(update) => {
              if update.run == run {
                Self::print(update);
              }
            }
          }
        }
      }
    }
  }

  fn print(update: Update) {
    match update.event {
      AgentEvent::MessageChunk { text } => {
        print!("{text}");
        io::stdout().flush().ok();
      }
      AgentEvent::Compaction { .. }
      | AgentEvent::Plan { .. }
      | AgentEvent::Retry(_)
      | AgentEvent::ThoughtChunk { .. }
      | AgentEvent::ToolCallUpdate { .. } => {}
      AgentEvent::ToolCall { title, .. } => println!("\n→ {title}"),
    }
  }

  fn prompt(approval: &Approval) {
    println!("\n{}", approval.title);

    for (i, option) in approval.options.iter().enumerate() {
      println!("  {}. {}", i + 1, option.name);
    }

    if approval.input {
      print!("answer (blank to decline): ");
    } else {
      print!("choice (blank to decline): ");
    }

    io::stdout().flush().ok();
  }

  fn report(state: &RunState, worktree: &Utf8Path) -> Result<String> {
    match state {
      RunState::Cancelled => Ok("cancelled".into()),
      RunState::Completed { stop_reason } => {
        Ok(format!("{stop_reason:?}: {worktree}"))
      }
      RunState::Failed { message } | RunState::Limited { message, .. } => {
        error::RunFailed { message }.fail()
      }
      RunState::Queued | RunState::Running => {
        unreachable!("follow returns once the run settles")
      }
    }
  }

  fn response(
    input: bool,
    options: &[ApprovalOption],
    answer: &str,
  ) -> ApprovalResponse {
    if input && !answer.trim().is_empty() {
      return ApprovalResponse::Answered {
        text: answer.into(),
      };
    }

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
    let repository = repository(self.repository)?;

    let (client, notifications) = self.server.client(data).await?;

    let project = client.open_project(&repository).await?;

    let placement = if self.checkout {
      Placement::Checkout
    } else {
      Placement::Worktree { base: None }
    };

    let thread = client
      .create_thread(project, &PromptText::title(&self.prompt, &[]), placement)
      .await?;

    client.subscribe(None).await?;

    let sent = client
      .send(
        thread,
        self.harness,
        &self.prompt,
        Vec::new(),
        SendMode::Queue,
      )
      .await;

    let run = match sent {
      Ok(run) => run,
      Err(error) => {
        client.run(Command::DeleteThread { thread }).await.ok();
        return Err(error.into());
      }
    };

    let state = Self::follow(&client, notifications, run).await?;

    let run = &state.runs()[&run];

    let finished = match (run.session, &run.state) {
      (Some(session), _) => client.run(Command::EndSession { session }).await,
      (None, RunState::Failed { .. }) => {
        client.run(Command::DeleteThread { thread }).await
      }
      (None, _) => Ok(()),
    };

    let report = Self::report(&run.state, &state.threads()[&thread].worktree);

    if report.is_err()
      && run
        .transcript
        .items()
        .iter()
        .any(|item| matches!(item, Item::Message { .. }))
    {
      println!();
    }

    let report = report?;

    finished?;

    println!("\n{report}");

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{ApprovalOptionKind, StopReason},
  };

  #[test]
  fn report() {
    #[track_caller]
    fn case(state: &RunState, expected: Result<&str, &str>) {
      assert_eq!(
        Run::report(state, Utf8Path::new("/foo"))
          .map_err(|error| error.to_string()),
        expected.map(str::to_owned).map_err(str::to_owned),
      );
    }

    case(&RunState::Cancelled, Ok("cancelled"));
    case(
      &RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      Ok("EndTurn: /foo"),
    );
    case(
      &RunState::Failed {
        message: "bar".into(),
      },
      Err("run failed: bar"),
    );
  }

  #[test]
  fn response() {
    #[track_caller]
    fn case(input: bool, answer: &str, expected: &ApprovalResponse) {
      let options = ["foo", "bar"]
        .map(|id| ApprovalOption {
          id: id.into(),
          kind: ApprovalOptionKind::AllowOnce,
          name: id.into(),
        })
        .to_vec();

      assert_eq!(&Run::response(input, &options, answer), expected);
    }

    let foo = ApprovalResponse::Selected {
      option: "foo".into(),
    };

    let bar = ApprovalResponse::Selected {
      option: "bar".into(),
    };

    case(false, "1", &foo);
    case(false, "2\n", &bar);
    case(false, "", &ApprovalResponse::Declined);
    case(false, "0", &ApprovalResponse::Declined);
    case(false, "3", &ApprovalResponse::Declined);
    case(false, "foo", &ApprovalResponse::Declined);
    case(
      true,
      "baz",
      &ApprovalResponse::Answered { text: "baz".into() },
    );
    case(true, " ", &ApprovalResponse::Declined);
  }
}
