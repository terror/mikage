use super::*;

type Accepting = Pin<Box<dyn Future<Output = Result<Option<Accepted>>> + Send>>;

pub(crate) struct Pump {
  pub(crate) accepting: Option<Accepting>,
  pub(crate) controls: Controls,
  pub(crate) current: Option<RunId>,
  pub(crate) dialogs: Dialogs,
  pub(crate) events: mpsc::UnboundedSender<ProviderEvent>,
  pub(crate) failure: Option<String>,
  pub(crate) interrupted: Option<RunId>,
  pub(crate) records: mpsc::UnboundedReceiver<Record>,
  pub(crate) rpc: Arc<Rpc>,
  pub(crate) steering: VecDeque<RunId>,
  pub(crate) steers: mpsc::UnboundedReceiver<(RunId, TurnInput)>,
  pub(crate) stop_reason: StopReason,
}

impl Pump {
  async fn accept(
    accepting: &mut Option<Accepting>,
  ) -> Result<Option<Accepted>> {
    accepting.as_mut().unwrap().as_mut().await
  }

  fn accepted(&mut self, accepted: Result<Option<Accepted>>) {
    self.accepting = None;

    let outcome = match accepted {
      Ok(Some(Accepted {
        disposition: Disposition::Handled,
      })) => TurnOutcome::Completed {
        stop_reason: StopReason::EndTurn,
      },
      Ok(_) => return,
      Err(error) => TurnOutcome::Failed {
        message: error.to_string(),
      },
    };

    if let Some(run) = self.current.take() {
      self.end_turn(run, outcome);
    }
  }

  fn dialog(
    &self,
    id: String,
    message: Option<String>,
    method: DialogMethod,
    options: Vec<String>,
    title: Option<String>,
  ) {
    let message = message.filter(|message| !message.is_empty());

    let title = match (title, message) {
      (Some(title), Some(message)) => format!("{title}\n\n{message}"),
      (Some(text), None) | (None, Some(text)) => text,
      (None, None) => String::new(),
    };

    let (dialog, options) = match method {
      DialogMethod::Confirm => (
        Dialog::Confirm,
        vec![
          ApprovalOption {
            id: "allow".into(),
            kind: ApprovalOptionKind::AllowOnce,
            name: "Allow".into(),
          },
          ApprovalOption {
            id: "reject".into(),
            kind: ApprovalOptionKind::RejectOnce,
            name: "Reject".into(),
          },
        ],
      ),
      DialogMethod::Select => (
        Dialog::Select,
        options
          .into_iter()
          .map(|option| ApprovalOption {
            id: option.clone(),
            kind: ApprovalOptionKind::Other,
            name: option,
          })
          .collect(),
      ),
      DialogMethod::Editor | DialogMethod::Input => (Dialog::Input, Vec::new()),
      DialogMethod::Unknown => return,
    };

    let request = ApprovalId::generate();

    self.dialogs.lock().unwrap().insert(request, (id, dialog));

    self
      .events
      .send(ProviderEvent::RequestOpened {
        detail: ToolDetail::default(),
        input: dialog == Dialog::Input,
        options,
        request,
        title,
      })
      .ok();
  }

  fn end_turn(&self, run: RunId, outcome: TurnOutcome) {
    self
      .events
      .send(ProviderEvent::TurnEnded { outcome, run })
      .ok();
  }

  async fn finish(self) {
    if let Some(run) = self.current {
      self.end_turn(run, TurnOutcome::session_ended());
    }

    self.dialogs.lock().unwrap().clear();

    self.rpc.kill().await;
  }

  fn interrupt(&mut self, run: RunId) {
    let steered = self.steering.contains(&run);

    if self.current != Some(run) && !steered {
      self.interrupted = Some(run);
      return;
    }

    let clear = !self.steering.is_empty();

    self.steering.clear();

    let rpc = self.rpc.clone();

    tokio::spawn(async move {
      if clear {
        rpc.send(ClearQueue).await.ok();
      }

      if !steered {
        rpc.request(Abort).await.ok();
      }
    });
  }

  fn item(&self, event: AgentEvent) {
    self.events.send(ProviderEvent::ItemDelta { event }).ok();
  }

  fn message_end(&mut self, message: Message) {
    if let (Some(run), Some(usage)) = (
      self.current,
      message
        .usage
        .and_then(|usage| serde_json::from_value::<PiUsage>(usage).ok()),
    ) {
      self
        .events
        .send(ProviderEvent::Used {
          run,
          usage: usage.usage(message.model),
        })
        .ok();
    }

    match message.stop_reason {
      Some(PiStopReason::Error) => {
        self.failure = Some(message.error.unwrap_or_default());
      }
      Some(PiStopReason::Length) => self.stop_reason = StopReason::MaxTokens,
      _ => self.stop_reason = StopReason::EndTurn,
    }
  }

  fn message_update(&self, update: Update) {
    let event = match update {
      Update::TextDelta { delta } => AgentEvent::MessageChunk { text: delta },
      Update::ThinkingDelta { delta } => {
        AgentEvent::ThoughtChunk { text: delta }
      }
      Update::Unknown => return,
    };

    self.item(event);
  }

  fn outcome(&mut self, aborted: bool) -> TurnOutcome {
    match (aborted, self.failure.take()) {
      (true, _) => TurnOutcome::cancelled(),
      (false, Some(message)) => TurnOutcome::Failed { message },
      (false, None) => TurnOutcome::Completed {
        stop_reason: self.stop_reason,
      },
    }
  }

  fn queue_update(&mut self, queued: &[String]) {
    while self.steering.len() > queued.len() {
      let (Some(run), Some(next)) = (self.current, self.steering.pop_front())
      else {
        break;
      };

      let outcome = self.outcome(false);

      self
        .events
        .send(ProviderEvent::TurnSteered { next, outcome, run })
        .ok();

      self.current = Some(next);

      self.stop_reason = StopReason::EndTurn;
    }
  }

  async fn record(&mut self, record: Record) {
    match record {
      Record::AgentSettled { aborted } => self.settled(aborted).await,
      Record::ExtensionUiRequest {
        id,
        message,
        method,
        options,
        title,
      } => self.dialog(id, message, method, options, title),
      Record::MessageEnd { message } if message.role == Role::Assistant => {
        self.message_end(message);
      }
      Record::MessageUpdate { update } => self.message_update(update),
      Record::QueueUpdate { steering } => self.queue_update(&steering),
      Record::ToolExecutionEnd {
        error,
        result,
        tool,
      } => self.item(normalize::ended(tool, error, result)),
      Record::ToolExecutionStart { args, name, tool } => {
        self.item(normalize::started(tool, &name, &args));
      }
      _ => {}
    }
  }

  pub(crate) async fn run(mut self) {
    loop {
      tokio::select! {
        biased;
        record = self.records.recv() => match record {
          Some(record) => self.record(record).await,
          None => break,
        },
        accepted = Self::accept(&mut self.accepting),
          if self.accepting.is_some() => self.accepted(accepted),
        Some(run) = self.controls.interrupts.recv() => self.interrupt(run),
        turn = self.controls.turns.recv(), if self.current.is_none() => {
          let Some(turn) = turn else {
            break;
          };

          self.turn(turn);
        }
        Some((run, turn)) = self.steers.recv() => self.steer(run, turn).await,
        _ = &mut self.controls.stop => break,
      }
    }

    self.finish().await;
  }

  async fn settled(&mut self, aborted: bool) {
    let Some(run) = self.current.take() else {
      return;
    };

    if !self.steering.is_empty() {
      self.steering.clear();

      self.rpc.send(ClearQueue).await.ok();
    }

    let outcome = self.outcome(aborted);

    self.end_turn(run, outcome);
  }

  async fn steer(&mut self, run: RunId, turn: TurnInput) {
    if self.current != Some(run) {
      return;
    }

    let Ok(attachments) =
      mikage_provider::Content::read_all(&turn.attachments, true)
    else {
      return;
    };

    let accepted = self
      .rpc
      .request(Steer(Prompt::new(turn.text, attachments)))
      .await;

    if matches!(
      accepted,
      Ok(Some(Accepted {
        disposition: Disposition::Queued,
      })),
    ) {
      self.steering.push_back(turn.run);
    }
  }

  fn turn(&mut self, turn: TurnInput) {
    let TurnInput {
      attachments,
      handoff,
      run,
      text,
    } = turn;

    if self.interrupted == Some(run) {
      self.end_turn(run, TurnOutcome::cancelled());
      return;
    }

    let attachments =
      match mikage_provider::Content::read_all(&attachments, true) {
        Ok(attachments) => attachments,
        Err(error) => {
          self.end_turn(
            run,
            TurnOutcome::Failed {
              message: ErrorChain(&error).to_string(),
            },
          );
          return;
        }
      };

    let message = match handoff {
      Some(handoff) => format!("{handoff}\n\n{text}"),
      None => text,
    };

    let prompt = Prompt::new(message, attachments);

    self.current = Some(run);

    self.failure = None;

    self.stop_reason = StopReason::EndTurn;

    let rpc = self.rpc.clone();

    self.accepting = Some(Box::pin(async move { rpc.request(prompt).await }));
  }
}
