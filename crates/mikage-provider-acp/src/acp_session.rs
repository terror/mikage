use super::*;

pub(crate) struct AcpSession {
  acp: v1::SessionId,
  capabilities: Capabilities,
  client: Client,
  interrupts: mpsc::UnboundedSender<RunId>,
  modes: Modes,
  permissions: Permissions,
  stop: Mutex<Option<oneshot::Sender<()>>>,
  task: Mutex<Option<JoinHandle<()>>>,
  turns: mpsc::UnboundedSender<TurnInput>,
}

impl AcpSession {
  fn block(content: Content) -> v1::ContentBlock {
    match content {
      Content::File(attachment) => {
        v1::ContentBlock::ResourceLink(v1::ResourceLink::new(
          attachment.name(),
          format!("file://{}", attachment.path()),
        ))
      }
      Content::Image { data, mime } => {
        v1::ContentBlock::Image(v1::ImageContent::new(data, mime))
      }
    }
  }

  async fn pump(
    mut agent: Agent,
    acp: v1::SessionId,
    mut channels: Channels,
    permissions: Permissions,
    modes: Modes,
    mut instructions: Option<String>,
    images: bool,
  ) {
    let events = channels.events.clone();

    let mut pending = None::<(RunId, PromptFuture)>;

    let mut interrupted = None::<RunId>;

    loop {
      tokio::select! {
        biased;
        incoming = agent.inbox.recv() => match incoming {
          Some(Incoming::Permission(permission)) => {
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

            permissions.lock().unwrap().insert(request, permission);

            events
              .send(ProviderEvent::RequestOpened {
                detail: fields.normalize(),
                input: false,
                options,
                request,
                title,
              })
              .ok();
          }
          Some(Incoming::Update(notification)) => {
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
                modes.lock().unwrap().as_mut().map(|modes| {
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
              events.send(event).ok();
            }
          }
          None => break,
        },
        result = async { pending.as_mut().unwrap().1.as_mut().await },
          if pending.is_some() =>
        {
          let (run, _) = pending.take().unwrap();

          let outcome = match result {
            Ok(result) => TurnOutcome::Completed {
              stop_reason: result.stop_reason.normalize(),
            },
            Err(error) => TurnOutcome::Failed {
              message: error.to_string(),
            },
          };

          events.send(ProviderEvent::TurnEnded { outcome, run }).ok();
        }
        Some(run) = channels.interrupts.recv() => {
          if pending.as_ref().is_some_and(|(current, _)| *current == run) {
            let client = agent.client.clone();

            let notification = v1::CancelNotification::new(acp.clone());

            tokio::spawn(async move { client.notify(notification).await });
          } else {
            interrupted = Some(run);
          }
        }
        turn = channels.turns.recv(), if pending.is_none() => {
          let Some(TurnInput {
            attachments,
            handoff,
            run,
            text,
          }) = turn
          else {
            break;
          };

          if interrupted == Some(run) {
            events
              .send(ProviderEvent::TurnEnded {
                outcome: TurnOutcome::Completed {
                  stop_reason: StopReason::Cancelled,
                },
                run,
              })
              .ok();

            continue;
          }

          let attachments = match attachments
            .iter()
            .map(|attachment| Content::read(attachment, images))
            .collect::<mikage_provider::Result<Vec<Content>>>()
          {
            Ok(attachments) => attachments,
            Err(error) => {
              events
                .send(ProviderEvent::TurnEnded {
                  outcome: TurnOutcome::Failed {
                    message: ErrorChain(&error).to_string(),
                  },
                  run,
                })
                .ok();

              continue;
            }
          };

          let client = agent.client.clone();

          let request = v1::PromptRequest::new(
            acp.clone(),
            instructions
              .take()
              .into_iter()
              .chain(handoff)
              .chain([text])
              .map(|text| v1::ContentBlock::Text(v1::TextContent::new(text)))
              .chain(attachments.into_iter().map(Self::block))
              .collect(),
          );

          pending = Some((
            run,
            Box::pin(async move { client.request(request).await }),
          ));
        }
        _ = &mut channels.stop => break,
      }
    }

    if let Some((run, _)) = pending {
      events
        .send(ProviderEvent::TurnEnded {
          outcome: TurnOutcome::Failed {
            message: "session ended".into(),
          },
          run,
        })
        .ok();
    }

    permissions.lock().unwrap().clear();

    agent.kill().await.ok();
  }

  pub(crate) fn spawn(
    agent: Agent,
    capabilities: Capabilities,
    events: mpsc::UnboundedSender<ProviderEvent>,
    acp: v1::SessionId,
    instructions: Option<String>,
    modes: Option<v1::SessionModeState>,
  ) -> Self {
    let (interrupts, interrupted) = mpsc::unbounded_channel();

    let (turns, turned) = mpsc::unbounded_channel();

    let (stop, stopped) = oneshot::channel();

    let permissions = Permissions::default();

    let modes = Arc::new(Mutex::new(modes));

    let client = agent.client.clone();

    let task = tokio::spawn(Self::pump(
      agent,
      acp.clone(),
      Channels {
        events,
        interrupts: interrupted,
        stop: stopped,
        turns: turned,
      },
      permissions.clone(),
      modes.clone(),
      instructions,
      capabilities.contains(Capability::ImagePrompts),
    ));

    Self {
      acp,
      capabilities,
      client,
      interrupts,
      modes,
      permissions,
      stop: Mutex::new(Some(stop)),
      task: Mutex::new(Some(task)),
      turns,
    }
  }
}

impl Session for AcpSession {
  fn capabilities(&self) -> &Capabilities {
    &self.capabilities
  }

  fn close(&self) -> BoxFuture<'_, ()> {
    Box::pin(async move {
      if let Some(stop) = self.stop.lock().unwrap().take() {
        stop.send(()).ok();
      }

      let task = self.task.lock().unwrap().take();

      if let Some(task) = task {
        task.await.ok();
      }
    })
  }

  fn configure(
    &self,
    option: String,
    value: String,
  ) -> BoxFuture<'_, mikage_provider::Result<Vec<ConfigOption>>> {
    Box::pin(async move {
      let modes = self.modes.lock().unwrap().clone();

      if let Some(mut modes) = modes {
        self
          .client
          .request(v1::SetSessionModeRequest::new(
            self.acp.clone(),
            value.clone(),
          ))
          .await
          .boxed()
          .context(mikage_provider::error::Configure {
            option: option.clone(),
            value: value.clone(),
          })?;

        modes.current_mode_id = v1::SessionModeId::new(value);

        *self.modes.lock().unwrap() = Some(modes.clone());

        return Ok(vec![modes.normalize()]);
      }

      let response = self
        .client
        .request(v1::SetSessionConfigOptionRequest::new(
          self.acp.clone(),
          option.clone(),
          value.as_str(),
        ))
        .await
        .boxed()
        .context(mikage_provider::error::Configure {
          option: option.clone(),
          value: value.clone(),
        })?;

      Ok(response.config_options.normalize())
    })
  }

  fn interrupt(&self, run: RunId) -> mikage_provider::Result {
    self
      .interrupts
      .send(run)
      .ok()
      .context(mikage_provider::error::SessionClosed)
  }

  fn respond(
    &self,
    request: ApprovalId,
    response: ApprovalResponse,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    Box::pin(async move {
      let permission = self
        .permissions
        .lock()
        .unwrap()
        .remove(&request)
        .context(mikage_provider::error::RequestNotOpen { request })?;

      let outcome = match response {
        ApprovalResponse::Answered { .. } | ApprovalResponse::Declined => {
          v1::RequestPermissionOutcome::Cancelled
        }
        ApprovalResponse::Selected { option } => {
          v1::RequestPermissionOutcome::Selected(
            v1::SelectedPermissionOutcome::new(option),
          )
        }
      };

      permission
        .respond(outcome)
        .await
        .boxed()
        .context(mikage_provider::error::Respond { request })
    })
  }

  fn start_turn(&self, turn: TurnInput) -> mikage_provider::Result {
    self
      .turns
      .send(turn)
      .ok()
      .context(mikage_provider::error::SessionClosed)
  }

  fn steer(&self, _run: RunId, _turn: TurnInput) -> mikage_provider::Result {
    mikage_provider::error::SteerUnsupported.fail()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn block() {
    #[track_caller]
    fn case(content: Content, expected: &Value) {
      assert_eq!(
        &serde_json::to_value(AcpSession::block(content)).unwrap(),
        expected,
      );
    }

    case(
      Content::File("/foo/bar.rs".parse().unwrap()),
      &json!({"type": "resource_link", "name": "bar.rs", "uri": "file:///foo/bar.rs"}),
    );

    case(
      Content::Image {
        data: "foo".into(),
        mime: "image/png",
      },
      &json!({"type": "image", "data": "foo", "mimeType": "image/png"}),
    );
  }
}
