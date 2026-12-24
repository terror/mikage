use super::*;

pub(crate) struct Pump {
  pub(crate) acp: v1::SessionId,
  pub(crate) agent: Agent,
  pub(crate) backoff: Backoff,
  pub(crate) billed: Option<Cost>,
  pub(crate) context: Option<ContextWindow>,
  pub(crate) controls: Controls,
  pub(crate) cost: Option<Cost>,
  pub(crate) images: bool,
  pub(crate) modes: Modes,
  pub(crate) preamble: Vec<String>,
  pub(crate) reduction: Option<Reduction>,
  pub(crate) turns: Turns<Permission>,
  pub(crate) unprompted: bool,
  pub(crate) work: Work,
}

impl Pump {
  const ROUNDING: f64 = 1e-9;

  fn answered(&mut self, result: Result<Answer>) {
    self.retried(if result.is_ok() {
      RetryState::Recovered
    } else {
      RetryState::Failed
    });

    let Some(turn) = self.work.finish() else {
      return;
    };

    let answer = result.as_ref().ok();

    self.charge(
      &turn,
      answer.and_then(Answer::model),
      answer.and_then(Answer::tokens).unwrap_or_default(),
    );

    let outcome = match result {
      Ok(answer) => {
        self.preamble.clear();

        TurnOutcome::Completed {
          stop_reason: answer.stop_reason,
        }
      }
      Err(_) if turn.stopping() => TurnOutcome::cancelled(),
      Err(error) => error
        .limited()
        .unwrap_or_else(|| TurnOutcome::failed(&error)),
    };

    Self::decline(turn.end(outcome));
  }

  fn begins(update: &v1::SessionUpdate) -> bool {
    match update {
      v1::SessionUpdate::AgentMessageChunk(chunk) => {
        chunk.message_id.is_some() && !Self::nested(chunk.meta.as_ref())
      }
      v1::SessionUpdate::AgentThoughtChunk(chunk) => {
        !Self::nested(chunk.meta.as_ref())
      }
      v1::SessionUpdate::ToolCall(call) => !Self::nested(call.meta.as_ref()),
      _ => false,
    }
  }

  fn charge(
    &mut self,
    turn: &Turn<Permission>,
    model: Option<String>,
    tokens: Tokens,
  ) {
    let cost = self.cost.take().map(|cost| {
      let spent = self
        .billed
        .replace(cost.clone())
        .filter(|billed| billed.currency == cost.currency)
        .map(|billed| cost.amount - billed.amount)
        .filter(|spent| *spent > -Self::ROUNDING)
        .map_or(cost.amount, |spent| spent.max(0.0));

      Cost {
        amount: spent,
        currency: cost.currency,
      }
    });

    let usage = Usage {
      context: self.context.take(),
      cost,
      model,
      tokens,
    };

    if usage != Usage::default() {
      turn.used(usage);
    }
  }

  fn compaction(&mut self, update: v1::CompactionUpdate) {
    let reduction = self.reduction.take();

    let state = match update.status {
      v1::CompactionStatus::Cancelled => CompactionState::Stopped,
      v1::CompactionStatus::Completed => {
        CompactionState::Completed { reduction }
      }
      v1::CompactionStatus::Failed => CompactionState::Failed {
        message: update.error.take(),
      },
      v1::CompactionStatus::InProgress => CompactionState::Running,
      _ => return,
    };

    if let Some(turn) = self.work.turn() {
      turn.item(AgentEvent::Compaction {
        id: update.compaction_id.0.to_string(),
        state,
      });
    }
  }

  fn decline(permissions: Vec<Permission>) -> JoinHandle<()> {
    tokio::spawn(async move {
      for permission in permissions {
        permission
          .respond(v1::RequestPermissionOutcome::Cancelled)
          .await
          .ok();
      }
    })
  }

  async fn finish(mut self) {
    if let Some(turn) = self.work.turn_mut() {
      drop(turn.stop());
    }

    self.agent.kill().await.ok();

    if let Some(turn) = self.work.finish() {
      drop(turn.end(TurnOutcome::session_ended()));
    }
  }

  fn finished(&mut self, summary: String) {
    if let Work::Idle { notices } = &mut self.work {
      notices.push(summary);
    }
  }

  fn interrupt(&mut self, run: RunId) {
    let woken = matches!(self.work, Work::Woken { .. });

    let Some(turn) = self.work.turn_mut().filter(|turn| turn.run() == run)
    else {
      self.turns.interrupt(run);
      return;
    };

    let repeated = turn.stopping();

    let declined = Self::decline(turn.stop());

    if repeated && woken {
      if let Some(turn) = self.work.finish() {
        Self::decline(turn.end(TurnOutcome::cancelled()));
      }

      return;
    }

    let client = self.agent.client.clone();

    let notification = v1::CancelNotification::new(self.acp.clone());

    tokio::spawn(async move {
      declined.await.ok();

      client.notify(notification).await
    });
  }

  fn nested(meta: Option<&v1::Meta>) -> bool {
    meta
      .and_then(|meta| meta.get("claudeCode")?.get("parentToolUseId"))
      .is_some_and(|parent| !parent.is_null())
  }

  fn permission(&mut self, permission: Permission) {
    self.wake();

    let fields = permission.request.tool_call.fields.clone();

    let ask = Ask {
      title: fields.title.clone().unwrap_or_default(),
      input: false,
      options: permission
        .request
        .options
        .iter()
        .cloned()
        .map(Normalize::normalize)
        .collect(),
      detail: fields.normalize(),
    };

    let refused = match self.work.turn() {
      None => Some(permission),
      Some(turn) => turn.request(permission, ask),
    };

    Self::decline(refused.into_iter().collect());
  }

  fn retried(&mut self, state: RetryState) {
    let (Backoff::Replied(retry) | Backoff::Waiting(retry)) =
      mem::take(&mut self.backoff)
    else {
      return;
    };

    if let Some(turn) = self.work.turn().filter(|turn| !turn.stopping()) {
      turn.item(AgentEvent::Retry(Retry { state, ..retry }));
    }
  }

  fn retrying(&mut self, retry: Retry) {
    if let Some(turn) = self.work.turn() {
      turn.item(AgentEvent::Retry(retry.clone()));

      self.backoff = Backoff::Waiting(retry);
    }
  }

  pub(crate) async fn run(mut self) {
    loop {
      tokio::select! {
        biased;
        incoming = self.agent.inbox.recv() => match incoming {
          Some(Incoming::Answer(result)) => self.answered(result),
          Some(Incoming::Compacted(reduction)) => {
            self.reduction = Some(reduction);
          }
          Some(Incoming::Finished(summary)) => self.finished(summary),
          Some(Incoming::Jobs(jobs)) => {
            self.turns.jobs(jobs);
          }
          Some(Incoming::Permission(permission)) => self.permission(permission),
          Some(Incoming::Quota(notification)) => {
            self.turns.quota(notification.normalize());
          }
          Some(Incoming::Retrying(retry)) => self.retrying(retry),
          Some(Incoming::Update(notification)) => self.update(notification),
          None => break,
        },
        error = self.work.failed() => self.answered(Err(error)),
        Some(run) = self.controls.interrupts.recv() => self.interrupt(run),
        turn = self.controls.turns.recv(), if self.work.turn().is_none() => {
          let Some(turn) = turn else {
            break;
          };

          self.turn(turn);
        }
        _ = &mut self.controls.stop => break,
      }
    }

    self.finish().await;
  }

  fn settled(&mut self, model: Option<String>) {
    if !matches!(self.work, Work::Woken { .. }) {
      return;
    }

    self.retried(RetryState::Recovered);

    let Some(turn) = self.work.finish() else {
      return;
    };

    self.charge(&turn, model, Tokens::default());

    let outcome = if turn.stopping() {
      TurnOutcome::cancelled()
    } else {
      TurnOutcome::ended()
    };

    Self::decline(turn.end(outcome));
  }

  fn turn(&mut self, turn: TurnInput) {
    let Some((turn, text, attachments)) = self.turns.begin(turn, self.images)
    else {
      return;
    };

    let client = self.agent.client.clone();

    let request = v1::PromptRequest::new(
      self.acp.clone(),
      AcpSession::blocks(
        self.preamble.iter().cloned().chain([text]),
        attachments,
      ),
    );

    self.work = Work::Prompted {
      failed: Box::pin(async move {
        match client.prompt(request).await {
          Ok(()) => future::pending().await,
          Err(error) => error,
        }
      }),
      turn,
    };
  }

  fn update(&mut self, notification: v1::SessionNotification) {
    if Self::begins(&notification.update) {
      self.wake();
    }

    match notification.update {
      v1::SessionUpdate::AvailableCommandsUpdate(update) => {
        self.turns.commands(update.available_commands.normalize());
      }
      v1::SessionUpdate::CompactionUpdate(update) => self.compaction(update),
      v1::SessionUpdate::ConfigOptionUpdate(update) => {
        self.turns.configured(update.config_options.normalize());
      }
      v1::SessionUpdate::CurrentModeUpdate(update) => {
        if let Some(modes) = self.modes.lock().unwrap().as_mut() {
          modes.current_mode_id = update.current_mode_id;

          self.turns.configured(vec![modes.clone().normalize()]);
        }
      }
      v1::SessionUpdate::UsageUpdate(update) => {
        self.context = Some(ContextWindow {
          size: update.size,
          used: update.used,
        });

        if let Some(cost) = update.cost {
          self.cost = Some(Cost {
            amount: cost.amount,
            currency: cost.currency,
          });

          let model = update.meta.and_then(|meta| {
            Some(meta.get("_claude/model")?.as_str()?.to_owned())
          });

          self.settled(model);
        }
      }
      v1::SessionUpdate::SessionInfoUpdate(update) => {
        let retry = CodexError::parse(update.meta.as_ref())
          .and_then(|error| error.retry(self.backoff.retry()));

        if let Some(retry) = retry {
          self.retrying(retry);
        }
      }
      update => {
        let Some(event) = update.normalize() else {
          return;
        };

        match (mem::take(&mut self.backoff), &event) {
          (Backoff::Waiting(retry), AgentEvent::MessageChunk { .. }) => {
            self.backoff = Backoff::Replied(retry);
          }
          (backoff, _) => {
            self.backoff = backoff;

            self.retried(RetryState::Recovered);
          }
        }

        if let Some(turn) = self.work.turn() {
          turn.item(event);
        }
      }
    }
  }

  fn wake(&mut self) {
    let Work::Idle { notices } = &self.work else {
      return;
    };

    if !self.unprompted {
      return;
    }

    let notice = Some(notices.join("; ")).filter(|notice| !notice.is_empty());

    self.work = Work::Woken {
      turn: self.turns.wake(notice),
    };
  }
}
