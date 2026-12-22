use super::*;

pub(crate) struct Pump {
  pub(crate) accepting: Option<Accepting>,
  pub(crate) controls: Controls,
  pub(crate) current: Option<RunId>,
  pub(crate) dialogs: Dialogs,
  pub(crate) events: mpsc::UnboundedSender<ProviderEvent>,
  pub(crate) history: Option<String>,
  pub(crate) interrupted: HashSet<RunId>,
  pub(crate) last: TurnOutcome,
  pub(crate) records: mpsc::UnboundedReceiver<Record>,
  pub(crate) rpc: Arc<Rpc>,
  pub(crate) sending: Option<Sending>,
  pub(crate) steering: VecDeque<RunId>,
  pub(crate) steers: mpsc::UnboundedReceiver<(RunId, TurnInput)>,
}

impl Pump {
  async fn accept(
    accepting: Option<&mut Accepting>,
  ) -> Result<Option<Accepted>> {
    accepting.unwrap().await
  }

  fn accepted(&mut self, accepted: Result<Option<Accepted>>) {
    self.accepting = None;

    let outcome = match accepted {
      Ok(Some(Accepted {
        disposition: Disposition::Handled,
      })) => TurnOutcome::ended(),
      Ok(_) => return,
      Err(error) => TurnOutcome::failed(&error),
    };

    if let Some(run) = self.current.take() {
      self.end_turn(run, outcome);
    }
  }

  fn decline(&self) -> JoinHandle<()> {
    let dialogs = mem::take(&mut *self.dialogs.lock().unwrap());

    let rpc = self.rpc.clone();

    tokio::spawn(async move {
      for (id, _) in dialogs.into_values() {
        rpc.send(ExtensionUiResponse::declined(id)).await.ok();
      }
    })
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

    let Some(run) = self.current.filter(|run| !self.interrupted.contains(run))
    else {
      let rpc = self.rpc.clone();

      tokio::spawn(async move {
        rpc.send(ExtensionUiResponse::declined(id)).await.ok();
      });

      return;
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
        run,
        title,
      })
      .ok();
  }

  fn end_turn(&mut self, run: RunId, outcome: TurnOutcome) {
    self.decline();

    self.interrupted.remove(&run);

    self
      .events
      .send(ProviderEvent::TurnEnded { outcome, run })
      .ok();
  }

  async fn finish(mut self) {
    self.dialogs.lock().unwrap().clear();

    self.rpc.kill().await;

    if let Some(run) = self.current.take() {
      self.end_turn(run, TurnOutcome::session_ended());
    }
  }

  fn interrupt(&mut self, run: RunId) {
    let steered = self.steering.contains(&run)
      || self
        .sending
        .as_ref()
        .is_some_and(|sending| sending.state == SteerState::Sent(run));

    if !steered {
      self.interrupted.insert(run);

      if self.current != Some(run) {
        return;
      }
    }

    let clear = self.withdraw();

    let rpc = self.rpc.clone();

    let declined = if steered { None } else { Some(self.decline()) };

    tokio::spawn(async move {
      if let Some(declined) = declined {
        declined.await.ok();
      }

      if clear {
        rpc.send(ClearQueue).await.ok();
      }

      if !steered {
        rpc.request(Abort).await.ok();
      }
    });
  }

  fn item(&self, event: AgentEvent) {
    if let Some(run) = self.current {
      self
        .events
        .send(ProviderEvent::ItemDelta { event, run })
        .ok();
    }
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

    self.last = match message.stop_reason {
      Some(PiStopReason::Error) => TurnOutcome::Failed {
        message: message.error.unwrap_or_default(),
      },
      Some(PiStopReason::Length) => TurnOutcome::Completed {
        stop_reason: StopReason::MaxTokens,
      },
      _ => TurnOutcome::ended(),
    };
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

  fn queue_update(&mut self, queued: &[String]) {
    if queued.len() > self.steering.len()
      && let Some(sending) = &mut self.sending
      && let SteerState::Sent(run) = sending.state
    {
      sending.state = SteerState::Queued;

      self.steering.push_back(run);
    }

    while self.steering.len() > queued.len() {
      let (Some(run), Some(next)) = (self.current, self.steering.pop_front())
      else {
        break;
      };

      let outcome = mem::replace(&mut self.last, TurnOutcome::ended());

      self
        .events
        .send(ProviderEvent::TurnSteered { next, outcome, run })
        .ok();

      self.current = Some(next);
    }
  }

  async fn record(&mut self, record: Record) {
    match record {
      Record::AgentSettled { aborted } => self.settled(aborted).await,
      Record::AgentStart => self.wake(),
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
        accepted = Self::accept(self.accepting.as_mut()),
          if self.accepting.is_some() => self.accepted(accepted),
        accepted = Self::accept(
          self.sending.as_mut().map(|sending| &mut sending.accepting),
        ), if self.sending.is_some() => self.steered(accepted).await,
        Some(run) = self.controls.interrupts.recv() => self.interrupt(run),
        turn = self.controls.turns.recv(), if self.current.is_none() => {
          let Some(turn) = turn else {
            break;
          };

          self.turn(turn);
        }
        Some((run, turn)) = self.steers.recv(),
          if self.sending.is_none() => self.steer(run, turn),
        _ = &mut self.controls.stop => break,
      }
    }

    self.finish().await;
  }

  async fn settled(&mut self, aborted: bool) {
    let Some(run) = self.current.take() else {
      return;
    };

    if self.withdraw() {
      self.rpc.send(ClearQueue).await.ok();
    }

    let outcome = if aborted || self.interrupted.contains(&run) {
      TurnOutcome::cancelled()
    } else {
      self.last.clone()
    };

    self.end_turn(run, outcome);
  }

  fn steer(&mut self, run: RunId, turn: TurnInput) {
    if self.current != Some(run) || self.interrupted.remove(&turn.run) {
      return;
    }

    let Ok(attachments) =
      mikage_provider::Content::read_all(&turn.attachments, true)
    else {
      return;
    };

    let steer = Steer(Prompt::new(turn.text, attachments));

    let rpc = self.rpc.clone();

    self.sending = Some(Sending {
      accepting: Box::pin(async move { rpc.request(steer).await }),
      state: SteerState::Sent(turn.run),
    });
  }

  async fn steered(&mut self, accepted: Result<Option<Accepted>>) {
    while let Ok(record) = self.records.try_recv() {
      self.record(record).await;
    }

    let Some(Sending { state, .. }) = self.sending.take() else {
      return;
    };

    if !matches!(
      accepted,
      Ok(Some(Accepted {
        disposition: Disposition::Queued,
      })),
    ) {
      return;
    }

    match state {
      SteerState::Queued => {}
      SteerState::Sent(run) => self.steering.push_back(run),
      SteerState::Withdrawn => {
        self.rpc.send(ClearQueue).await.ok();
      }
    }
  }

  fn turn(&mut self, turn: TurnInput) {
    let TurnInput {
      attachments,
      run,
      text,
    } = turn;

    if self.interrupted.contains(&run) {
      self.end_turn(run, TurnOutcome::cancelled());
      return;
    }

    let attachments =
      match mikage_provider::Content::read_all(&attachments, true) {
        Ok(attachments) => attachments,
        Err(error) => {
          self.end_turn(run, TurnOutcome::failed(&error));
          return;
        }
      };

    let message = match self.history.take() {
      Some(history) => format!("{history}\n\n{text}"),
      None => text,
    };

    let prompt = Prompt::new(message, attachments);

    self.current = Some(run);

    self.last = TurnOutcome::ended();

    let rpc = self.rpc.clone();

    self.accepting = Some(Box::pin(async move { rpc.request(prompt).await }));
  }

  fn wake(&mut self) {
    if self.current.is_some() {
      return;
    }

    let run = RunId::generate();

    self.current = Some(run);

    self.last = TurnOutcome::ended();

    self
      .events
      .send(ProviderEvent::TurnStarted { notice: None, run })
      .ok();
  }

  fn withdraw(&mut self) -> bool {
    if let Some(sending) = &mut self.sending
      && matches!(sending.state, SteerState::Sent(_))
    {
      sending.state = SteerState::Withdrawn;
    }

    let queued = !self.steering.is_empty();

    self.steering.clear();

    queued
  }
}
