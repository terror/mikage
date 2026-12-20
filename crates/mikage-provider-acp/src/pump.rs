use super::*;

pub(crate) struct Pump {
  pub(crate) acp: v1::SessionId,
  pub(crate) agent: Agent,
  pub(crate) controls: Controls,
  pub(crate) events: mpsc::UnboundedSender<ProviderEvent>,
  pub(crate) images: bool,
  pub(crate) instructions: Option<String>,
  pub(crate) interrupted: Option<RunId>,
  pub(crate) modes: Modes,
  pub(crate) pending: Option<(RunId, PromptFuture)>,
  pub(crate) permissions: Permissions,
}

impl Pump {
  async fn answer(
    pending: &mut Option<(RunId, PromptFuture)>,
  ) -> Result<v1::PromptResponse> {
    pending.as_mut().unwrap().1.as_mut().await
  }

  fn answered(&mut self, result: Result<v1::PromptResponse>) {
    let (run, _) = self.pending.take().unwrap();

    let outcome = match result {
      Ok(result) => TurnOutcome::Completed {
        stop_reason: result.stop_reason.normalize(),
      },
      Err(error) => TurnOutcome::Failed {
        message: error.to_string(),
      },
    };

    self.end_turn(run, outcome);
  }

  fn end_turn(&self, run: RunId, outcome: TurnOutcome) {
    self
      .events
      .send(ProviderEvent::TurnEnded { outcome, run })
      .ok();
  }

  async fn finish(mut self) {
    if let Some((run, _)) = self.pending.take() {
      self.end_turn(run, TurnOutcome::session_ended());
    }

    self.permissions.lock().unwrap().clear();

    self.agent.kill().await.ok();
  }

  fn interrupt(&mut self, run: RunId) {
    if self
      .pending
      .as_ref()
      .is_some_and(|(current, _)| *current == run)
    {
      let client = self.agent.client.clone();

      let notification = v1::CancelNotification::new(self.acp.clone());

      tokio::spawn(async move { client.notify(notification).await });
    } else {
      self.interrupted = Some(run);
    }
  }

  fn permission(&self, permission: Permission) {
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
          Some(Incoming::Permission(permission)) => self.permission(permission),
          Some(Incoming::Update(notification)) => self.update(notification),
          None => break,
        },
        result = Self::answer(&mut self.pending),
          if self.pending.is_some() => self.answered(result),
        Some(run) = self.controls.interrupts.recv() => self.interrupt(run),
        turn = self.controls.turns.recv(), if self.pending.is_none() => {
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

  fn update(&self, notification: v1::SessionNotification) {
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
      update => update
        .normalize()
        .map(|event| ProviderEvent::ItemDelta { event }),
    };

    if let Some(event) = event {
      self.events.send(event).ok();
    }
  }
}
