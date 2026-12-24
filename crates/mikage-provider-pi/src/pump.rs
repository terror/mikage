use super::*;

pub(crate) struct Pump {
  pub(crate) compactions: u64,
  pub(crate) controls: Controls,
  pub(crate) current: Option<Current>,
  pub(crate) history: Option<String>,
  pub(crate) mode: Arc<Mutex<PiMode>>,
  pub(crate) records: mpsc::UnboundedReceiver<Record>,
  pub(crate) rpc: Arc<Rpc>,
  pub(crate) sending: Option<Sending>,
  pub(crate) steers: mpsc::UnboundedReceiver<(RunId, TurnInput)>,
  pub(crate) turns: Turns<(String, Dialog)>,
}

impl Pump {
  async fn accept(
    accepting: Option<&mut Accepting>,
  ) -> Result<Option<Accepted>> {
    match accepting {
      Some(accepting) => accepting.await,
      None => future::pending().await,
    }
  }

  async fn accepted(&mut self, accepted: Result<Option<Accepted>>) {
    let Some(current) = &mut self.current else {
      return;
    };

    current.accepting = None;

    let outcome = match accepted {
      Ok(Some(Accepted {
        disposition: Disposition::Handled,
      })) => TurnOutcome::ended(),
      Ok(_) => return,
      Err(error) => {
        self.history = current.history.take();

        if current.turn.stopping() {
          TurnOutcome::cancelled()
        } else {
          TurnOutcome::failed(&error)
        }
      }
    };

    self.end(outcome).await;
  }

  fn compaction(&self, state: CompactionState) {
    self.item(AgentEvent::Compaction {
      id: self.compactions.to_string(),
      state,
    });
  }

  fn decline(&self, dialogs: Vec<(String, Dialog)>) -> JoinHandle<()> {
    let rpc = self.rpc.clone();

    tokio::spawn(async move {
      for (id, _) in dialogs {
        rpc.send(ExtensionUiResponse::declined(id)).await.ok();
      }
    })
  }

  async fn dialog(
    &mut self,
    id: String,
    message: Option<String>,
    method: DialogMethod,
    options: Vec<String>,
    title: Option<String>,
  ) {
    let gate = matches!(method, DialogMethod::Confirm)
      && message.as_deref() == Some(Pi::GATE);

    if gate && *self.mode.lock().unwrap() == PiMode::FullAccess {
      self.rpc.send(ExtensionUiResponse::allowed(id)).await.ok();
      return;
    }

    let message = message.filter(|message| !gate && !message.is_empty());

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

    let ask = Ask {
      detail: ToolDetail::default(),
      input: dialog == Dialog::Input,
      options,
      title,
    };

    let refused = match &self.current {
      None => Some((id, dialog)),
      Some(current) => current.turn.request((id, dialog), ask),
    };

    self.decline(refused.into_iter().collect());
  }

  async fn end(&mut self, outcome: TurnOutcome) {
    if self.withdraw() {
      self.rpc.send(ClearQueue).await.ok();
    }

    if let Some(current) = self.current.take() {
      self.decline(current.turn.end(outcome));
    }
  }

  async fn finish(mut self) {
    if let Some(current) = &mut self.current {
      drop(current.turn.stop());
    }

    self.rpc.kill().await;

    if let Some(current) = self.current.take() {
      drop(current.turn.end(TurnOutcome::session_ended()));
    }
  }

  fn interrupt(&mut self, run: RunId) {
    let steered = self
      .current
      .as_ref()
      .is_some_and(|current| current.steering.contains(&run))
      || self
        .sending
        .as_ref()
        .is_some_and(|sending| sending.state == SteerState::Sent(run));

    let declined = if steered {
      None
    } else {
      let Some(current) = self
        .current
        .as_mut()
        .filter(|current| current.turn.run() == run)
      else {
        self.turns.interrupt(run);
        return;
      };

      let dialogs = current.turn.stop();

      Some(self.decline(dialogs))
    };

    let clear = self.withdraw();

    let rpc = self.rpc.clone();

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
    if let Some(current) = &self.current {
      current.turn.item(event);
    }
  }

  fn message_end(&mut self, message: Message) {
    let Some(current) = &mut self.current else {
      return;
    };

    if let Some(usage) = message
      .usage
      .and_then(|usage| serde_json::from_value::<PiUsage>(usage).ok())
    {
      current.turn.used(usage.usage(message.model));
    }

    current.last = match message.stop_reason {
      Some(PiStopReason::Error) => TurnOutcome::Failed {
        message: message.error.unwrap_or_default(),
      },
      Some(PiStopReason::Length) => TurnOutcome::Completed {
        stop_reason: StopReason::MaxTokens,
      },
      _ => TurnOutcome::ended(),
    };
  }

  fn message_update(&mut self, update: Update) {
    let event = match update {
      Update::TextDelta { delta } => AgentEvent::MessageChunk { text: delta },
      Update::ThinkingDelta { delta } => {
        AgentEvent::ThoughtChunk { text: delta }
      }
      Update::Unknown => return,
    };

    self.retried(RetryState::Recovered, None, None);

    self.item(event);
  }

  fn queue_update(&mut self, queued: &[String]) {
    let Some(current) = &mut self.current else {
      return;
    };

    if queued.len() > current.steering.len()
      && let Some(sending) = &mut self.sending
      && let SteerState::Sent(run) = sending.state
    {
      sending.state = SteerState::Queued;

      current.steering.push_back(run);
    }

    while current.steering.len() > queued.len()
      && let Some(next) = current.steering.pop_front()
    {
      let outcome = mem::replace(&mut current.last, TurnOutcome::ended());

      current.turn.steer(next, outcome);
    }
  }

  async fn record(&mut self, record: Record) {
    match record {
      Record::AgentSettled { aborted } => self.settled(aborted).await,
      Record::AgentStart => self.wake(),
      Record::AutoRetryEnd {
        attempt,
        success: true,
        ..
      } => self.retried(RetryState::Recovered, Some(attempt), None),
      Record::AutoRetryEnd {
        attempt,
        error,
        success: false,
      } => {
        let stopping = self
          .current
          .as_ref()
          .is_some_and(|current| current.turn.stopping());

        if stopping {
          self.retried(RetryState::Stopped, Some(attempt), None);
        } else {
          self.retried(RetryState::Failed, Some(attempt), error);
        }
      }
      Record::AutoRetryStart {
        attempt,
        delay,
        error,
        limit,
      } => {
        let retry = Retry {
          attempt,
          limit: Some(limit),
          reason: error,
          state: RetryState::Retrying { wait: Some(delay) },
        };

        if let Some(current) = &mut self.current {
          current.turn.item(AgentEvent::Retry(retry.clone()));

          current.retry = Some(retry);
        }
      }
      Record::CompactionEnd { aborted: true, .. } => {
        self.compaction(CompactionState::Stopped);
      }
      Record::CompactionEnd {
        aborted: false,
        error,
        result: None,
      } => self.compaction(CompactionState::Failed { message: error }),
      Record::CompactionEnd {
        aborted: false,
        result: Some(result),
        ..
      } => self.compaction(CompactionState::Completed {
        reduction: result.estimated_tokens_after.map(|after| Reduction {
          after,
          before: result.tokens_before,
        }),
      }),
      Record::CompactionStart => {
        self.compactions += 1;

        self.compaction(CompactionState::Running);
      }
      Record::ExtensionUiRequest {
        id,
        message,
        method,
        options,
        title,
      } => self.dialog(id, message, method, options, title).await,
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
      Record::MessageEnd { .. } | Record::Response(_) | Record::Unknown => {}
    }
  }

  fn retried(
    &mut self,
    state: RetryState,
    attempt: Option<u32>,
    reason: Option<String>,
  ) {
    let Some(current) = &mut self.current else {
      return;
    };

    let Some(retry) = current.retry.take() else {
      return;
    };

    current.turn.item(AgentEvent::Retry(Retry {
      attempt: attempt.unwrap_or(retry.attempt),
      limit: retry.limit,
      reason: reason.unwrap_or(retry.reason),
      state,
    }));
  }

  pub(crate) async fn run(mut self) {
    loop {
      tokio::select! {
        biased;
        record = self.records.recv() => match record {
          Some(record) => self.record(record).await,
          None => break,
        },
        accepted = Self::accept(
          self
            .current
            .as_mut()
            .and_then(|current| current.accepting.as_mut()),
        ) => self.accepted(accepted).await,
        accepted = Self::accept(
          self.sending.as_mut().map(|sending| &mut sending.accepting),
        ) => self.steered(accepted).await,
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
    let Some(current) = &self.current else {
      return;
    };

    let outcome = if aborted || current.turn.stopping() {
      TurnOutcome::cancelled()
    } else {
      current.last.clone()
    };

    self.end(outcome).await;
  }

  fn steer(&mut self, run: RunId, turn: TurnInput) {
    if self
      .current
      .as_ref()
      .is_none_or(|current| current.turn.run() != run)
      || self.turns.interrupted(turn.run)
    {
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
      SteerState::Sent(run) => {
        if let Some(current) = &mut self.current {
          current.steering.push_back(run);
        }
      }
      SteerState::Withdrawn => {
        self.rpc.send(ClearQueue).await.ok();
      }
    }
  }

  fn turn(&mut self, turn: TurnInput) {
    let Some((turn, text, attachments)) = self.turns.begin(turn, true) else {
      return;
    };

    let history = self.history.take();

    let message = match &history {
      Some(history) => format!("{history}\n\n{text}"),
      None => text,
    };

    let prompt = Prompt::new(message, attachments);

    let rpc = self.rpc.clone();

    self.current = Some(Current::new(
      turn,
      Some(Box::pin(async move { rpc.request(prompt).await })),
      history,
    ));
  }

  fn wake(&mut self) {
    if self.current.is_none() {
      self.current = Some(Current::new(self.turns.wake(None), None, None));
    }
  }

  fn withdraw(&mut self) -> bool {
    if let Some(sending) = &mut self.sending
      && matches!(sending.state, SteerState::Sent(_))
    {
      sending.state = SteerState::Withdrawn;
    }

    self
      .current
      .as_mut()
      .is_some_and(|current| !mem::take(&mut current.steering).is_empty())
  }
}
