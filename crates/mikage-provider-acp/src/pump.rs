use super::*;

pub(crate) struct Pump {
  pub(crate) acp: v1::SessionId,
  pub(crate) agent: Agent,
  pub(crate) billed: Option<Cost>,
  pub(crate) context: Option<ContextWindow>,
  pub(crate) controls: Controls,
  pub(crate) cost: Option<Cost>,
  pub(crate) events: mpsc::UnboundedSender<ProviderEvent>,
  pub(crate) images: bool,
  pub(crate) instructions: Option<String>,
  pub(crate) interrupted: Option<RunId>,
  pub(crate) modes: Modes,
  pub(crate) notices: Vec<String>,
  pub(crate) pending: Option<(RunId, PromptFuture)>,
  pub(crate) permissions: Permissions,
  pub(crate) unprompted: bool,
  pub(crate) woken: Option<RunId>,
}

impl Pump {
  const ROUNDING: f64 = 1e-9;

  async fn answer(
    pending: &mut Option<(RunId, PromptFuture)>,
  ) -> Result<Answer> {
    pending.as_mut().unwrap().1.as_mut().await
  }

  fn answered(&mut self, result: Result<Answer>) {
    let (run, _) = self.pending.take().unwrap();

    let answer = result.as_ref().ok();

    self.charge(
      run,
      answer.and_then(Answer::model),
      answer.and_then(Answer::tokens).unwrap_or_default(),
    );

    let outcome = match result {
      Ok(answer) => TurnOutcome::Completed {
        stop_reason: answer.stop_reason.normalize(),
      },
      Err(error) => TurnOutcome::Failed {
        message: error.to_string(),
      },
    };

    self.end_turn(run, outcome);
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

  fn charge(&mut self, run: RunId, model: Option<String>, tokens: Tokens) {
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
      self.events.send(ProviderEvent::Used { run, usage }).ok();
    }
  }

  async fn closed(&mut self) {
    if self.pending.is_none() {
      return;
    }

    let result = tokio::select! {
      biased;
      result = Self::answer(&mut self.pending) => result,
      () = std::future::ready(()) => return,
    };

    if !matches!(result, Err(Error::ConnectionClosed { .. })) {
      self.answered(result);
    }
  }

  fn current(&self) -> Option<RunId> {
    self.pending.as_ref().map(|(run, _)| *run).or(self.woken)
  }

  fn decline(&self) -> JoinHandle<()> {
    let permissions = mem::take(&mut *self.permissions.lock().unwrap());

    tokio::spawn(async move {
      for permission in permissions.into_values() {
        permission
          .respond(v1::RequestPermissionOutcome::Cancelled)
          .await
          .ok();
      }
    })
  }

  fn end_turn(&self, run: RunId, outcome: TurnOutcome) {
    self.decline();

    self
      .events
      .send(ProviderEvent::TurnEnded { outcome, run })
      .ok();
  }

  async fn finish(mut self) {
    self.permissions.lock().unwrap().clear();

    self.agent.kill().await.ok();

    if let Some(run) = self.current() {
      self.end_turn(run, TurnOutcome::session_ended());
    }
  }

  fn finished(&mut self, summary: String) {
    if self.current().is_none() {
      self.notices.push(summary);
    }
  }

  fn interrupt(&mut self, run: RunId) {
    let repeated = self.interrupted.replace(run) == Some(run);

    if !self.interrupting() {
      return;
    }

    if repeated && self.woken.take().is_some() {
      self.end_turn(run, TurnOutcome::cancelled());
      return;
    }

    let declined = self.decline();

    let client = self.agent.client.clone();

    let notification = v1::CancelNotification::new(self.acp.clone());

    tokio::spawn(async move {
      declined.await.ok();

      client.notify(notification).await
    });
  }

  fn interrupting(&self) -> bool {
    self
      .current()
      .is_some_and(|run| self.interrupted == Some(run))
  }

  fn nested(meta: Option<&v1::Meta>) -> bool {
    meta
      .and_then(|meta| meta.get("claudeCode")?.get("parentToolUseId"))
      .is_some_and(|parent| !parent.is_null())
  }

  fn permission(&mut self, permission: Permission) {
    if self.interrupting() {
      tokio::spawn(permission.respond(v1::RequestPermissionOutcome::Cancelled));

      return;
    }

    self.wake();

    let request = ApprovalId::generate();

    let fields = permission.request.tool_call.fields.clone();

    let title = fields.title.clone().unwrap_or_default();

    let options = permission
      .request
      .options
      .iter()
      .cloned()
      .map(Normalize::normalize)
      .collect();

    self.permissions.lock().unwrap().insert(request, permission);

    self
      .events
      .send(ProviderEvent::RequestOpened {
        detail: fields.normalize(),
        input: false,
        options,
        request,
        title,
      })
      .ok();
  }

  pub(crate) async fn run(mut self) {
    loop {
      tokio::select! {
        biased;
        incoming = self.agent.inbox.recv() => match incoming {
          Some(Incoming::Finished(summary)) => self.finished(summary),
          Some(Incoming::Jobs(jobs)) => {
            self.events.send(ProviderEvent::Jobs { jobs }).ok();
          }
          Some(Incoming::Permission(permission)) => self.permission(permission),
          Some(Incoming::Quota(notification)) => {
            self
              .events
              .send(ProviderEvent::Quota {
                quota: notification.normalize(),
              })
              .ok();
          }
          Some(Incoming::Update(notification)) => self.update(notification),
          None => {
            self.closed().await;
            break;
          }
        },
        result = Self::answer(&mut self.pending),
          if self.pending.is_some() => self.answered(result),
        Some(run) = self.controls.interrupts.recv() => self.interrupt(run),
        turn = self.controls.turns.recv(), if self.current().is_none() => {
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
    let stopped = self.interrupting();

    let Some(run) = self.woken.take() else {
      return;
    };

    self.charge(run, model, Tokens::default());

    self.end_turn(
      run,
      if stopped {
        TurnOutcome::cancelled()
      } else {
        TurnOutcome::ended()
      },
    );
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

    let attachments = match Content::read_all(&attachments, self.images) {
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

    self.notices.clear();

    let client = self.agent.client.clone();

    let request = v1::PromptRequest::new(
      self.acp.clone(),
      self
        .instructions
        .take()
        .into_iter()
        .chain(handoff)
        .chain([text])
        .map(|text| v1::ContentBlock::Text(v1::TextContent::new(text)))
        .chain(attachments.into_iter().map(AcpSession::block))
        .collect(),
    );

    self.pending =
      Some((run, Box::pin(async move { client.request(request).await })));
  }

  fn update(&mut self, notification: v1::SessionNotification) {
    if Self::begins(&notification.update) {
      self.wake();
    }

    let event = match notification.update {
      v1::SessionUpdate::AvailableCommandsUpdate(update) => {
        Some(ProviderEvent::Commands {
          commands: update.available_commands.normalize(),
        })
      }
      v1::SessionUpdate::ConfigOptionUpdate(update) => {
        Some(ProviderEvent::Configured {
          options: update.config_options.normalize(),
        })
      }
      v1::SessionUpdate::CurrentModeUpdate(update) => {
        self.modes.lock().unwrap().as_mut().map(|modes| {
          modes.current_mode_id = update.current_mode_id;

          ProviderEvent::Configured {
            options: vec![modes.clone().normalize()],
          }
        })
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

        None
      }
      update => update
        .normalize()
        .zip(self.current())
        .map(|(event, run)| ProviderEvent::ItemDelta { event, run }),
    };

    if let Some(event) = event {
      self.events.send(event).ok();
    }
  }

  fn wake(&mut self) {
    if !self.unprompted || self.current().is_some() {
      return;
    }

    let run = RunId::generate();

    self.woken = Some(run);

    let notice = Some(mem::take(&mut self.notices).join("; "))
      .filter(|notice| !notice.is_empty());

    self
      .events
      .send(ProviderEvent::TurnStarted { notice, run })
      .ok();
  }
}
