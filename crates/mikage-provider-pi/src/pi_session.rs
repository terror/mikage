use super::*;

type Accepting = Pin<Box<dyn Future<Output = Result<Value>> + Send>>;

pub(crate) struct PiSession {
  capabilities: Capabilities,
  dialogs: Dialogs,
  interrupts: mpsc::UnboundedSender<RunId>,
  mode: Mutex<String>,
  rpc: Arc<Rpc>,
  steers: mpsc::UnboundedSender<(RunId, TurnInput)>,
  stop: Mutex<Option<oneshot::Sender<()>>>,
  task: Mutex<Option<JoinHandle<()>>>,
  turns: mpsc::UnboundedSender<TurnInput>,
}

impl PiSession {
  fn dialog(
    dialogs: &Dialogs,
    events: &mpsc::UnboundedSender<ProviderEvent>,
    id: String,
    method: &str,
    title: String,
    options: Vec<String>,
  ) {
    let (dialog, options) = match method {
      "confirm" => (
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
      "select" => (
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
      "editor" | "input" => (Dialog::Input, Vec::new()),
      _ => return,
    };

    let request = ApprovalId::generate();

    dialogs.lock().unwrap().insert(request, (id, dialog));

    events
      .send(ProviderEvent::RequestOpened {
        detail: ToolDetail::default(),
        input: dialog == Dialog::Input,
        options,
        request,
        title,
      })
      .ok();
  }

  fn outcome(
    aborted: bool,
    failure: Option<String>,
    stop_reason: StopReason,
  ) -> TurnOutcome {
    match (aborted, failure) {
      (true, _) => TurnOutcome::Completed {
        stop_reason: StopReason::Cancelled,
      },
      (false, Some(message)) => TurnOutcome::Failed { message },
      (false, None) => TurnOutcome::Completed { stop_reason },
    }
  }

  fn prompt(
    message: String,
    attachments: Vec<mikage_provider::Content>,
  ) -> Value {
    let (files, images) = attachments.into_iter().fold(
      (Vec::new(), Vec::new()),
      |(mut files, mut images), content| {
        match content {
          mikage_provider::Content::File(attachment) => {
            files.push(format!("@{}", attachment.path()));
          }
          mikage_provider::Content::Image { data, mime } => {
            images
              .push(json!({ "type": "image", "data": data, "mimeType": mime }));
          }
        }

        (files, images)
      },
    );

    let message = if files.is_empty() {
      message
    } else {
      format!("{message}\n\n{}", files.join("\n"))
    };

    if images.is_empty() {
      json!({ "message": message })
    } else {
      json!({ "message": message, "images": images })
    }
  }

  async fn pump(
    rpc: Arc<Rpc>,
    mut channels: Channels,
    events: mpsc::UnboundedSender<ProviderEvent>,
    dialogs: Dialogs,
  ) {
    let mut current = None::<RunId>;

    let mut accepting = None::<Accepting>;

    let mut interrupted = None::<RunId>;

    let mut failure = None::<String>;

    let mut stop_reason = StopReason::EndTurn;

    let mut steering = VecDeque::<RunId>::new();

    loop {
      tokio::select! {
        biased;
        record = channels.records.recv() => match record {
          Some(Record::AgentSettled { aborted }) => {
            let Some(run) = current.take() else {
              continue;
            };

            if !steering.is_empty() {
              steering.clear();

              rpc.send(&json!({ "type": "clear_queue" })).await.ok();
            }

            let outcome = Self::outcome(aborted, failure.take(), stop_reason);

            events.send(ProviderEvent::TurnEnded { outcome, run }).ok();
          }
          Some(Record::ExtensionUiRequest {
            id,
            message,
            method,
            options,
            title,
          }) => {
            let message = message.filter(|message| !message.is_empty());

            let title = match (title, message) {
              (Some(title), Some(message)) => format!("{title}\n\n{message}"),
              (Some(text), None) | (None, Some(text)) => text,
              (None, None) => String::new(),
            };

            Self::dialog(&dialogs, &events, id, &method, title, options);
          }
          Some(Record::MessageEnd { message }) if message.role == "assistant" => {
            match message.stop_reason.as_deref() {
              Some("error") => {
                failure = Some(message.error.unwrap_or_default());
              }
              Some("length") => stop_reason = StopReason::MaxTokens,
              _ => stop_reason = StopReason::EndTurn,
            }
          }
          Some(Record::QueueUpdate { steering: queued }) => {
            while steering.len() > queued.len() {
              let (Some(run), Some(next)) = (current, steering.pop_front()) else {
                break;
              };

              let outcome = Self::outcome(false, failure.take(), stop_reason);

              events
                .send(ProviderEvent::TurnSteered { next, outcome, run })
                .ok();

              current = Some(next);

              stop_reason = StopReason::EndTurn;
            }
          }
          Some(Record::MessageUpdate { update }) => {
            let event = match update {
              Update::TextDelta { delta } => AgentEvent::MessageChunk { text: delta },
              Update::ThinkingDelta { delta } => {
                AgentEvent::ThoughtChunk { text: delta }
              }
              Update::Unknown => continue,
            };

            events.send(ProviderEvent::ItemDelta { event }).ok();
          }
          Some(Record::ToolExecutionEnd { error, result, tool }) => {
            events
              .send(ProviderEvent::ItemDelta {
                event: normalize::ended(tool, error, result),
              })
              .ok();
          }
          Some(Record::ToolExecutionStart { args, name, tool }) => {
            events
              .send(ProviderEvent::ItemDelta {
                event: normalize::started(tool, &name, &args),
              })
              .ok();
          }
          Some(_) => {}
          None => break,
        },
        accepted = async { accepting.as_mut().unwrap().as_mut().await },
          if accepting.is_some() =>
        {
          accepting = None;

          let outcome = match accepted {
            Ok(data) if data["disposition"] == "handled" => {
              TurnOutcome::Completed {
                stop_reason: StopReason::EndTurn,
              }
            }
            Ok(_) => continue,
            Err(error) => TurnOutcome::Failed {
              message: error.to_string(),
            },
          };

          if let Some(run) = current.take() {
            events.send(ProviderEvent::TurnEnded { outcome, run }).ok();
          }
        }
        Some(run) = channels.interrupts.recv() => {
          let steered = steering.contains(&run);

          if current != Some(run) && !steered {
            interrupted = Some(run);
            continue;
          }

          let clear = !steering.is_empty();

          steering.clear();

          let rpc = rpc.clone();

          tokio::spawn(async move {
            if clear {
              rpc.send(&json!({ "type": "clear_queue" })).await.ok();
            }

            if !steered {
              rpc.request::<Value>("abort", json!({})).await.ok();
            }
          });
        }
        turn = channels.turns.recv(), if current.is_none() => {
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
            .map(|attachment| mikage_provider::Content::read(attachment, true))
            .collect::<mikage_provider::Result<Vec<mikage_provider::Content>>>()
          {
            Ok(attachments) => attachments,
            Err(error) => {
              events
                .send(ProviderEvent::TurnEnded {
                  outcome: TurnOutcome::Failed {
                    message: mikage_provider::chain(&error),
                  },
                  run,
                })
                .ok();

              continue;
            }
          };

          let message = match handoff {
            Some(handoff) => format!("{handoff}\n\n{text}"),
            None => text,
          };

          let params = Self::prompt(message, attachments);

          current = Some(run);

          failure = None;

          stop_reason = StopReason::EndTurn;

          let rpc = rpc.clone();

          accepting = Some(Box::pin(async move {
            rpc.request("prompt", params).await
          }));
        }
        Some((run, turn)) = channels.steers.recv() => {
          if current != Some(run) {
            continue;
          }

          let Ok(attachments) = turn
            .attachments
            .iter()
            .map(|attachment| mikage_provider::Content::read(attachment, true))
            .collect::<mikage_provider::Result<Vec<mikage_provider::Content>>>()
          else {
            continue;
          };

          let accepted = rpc
            .request::<Value>("steer", Self::prompt(turn.text, attachments))
            .await;

          if accepted.is_ok_and(|data| data["disposition"] == "queued") {
            steering.push_back(turn.run);
          }
        }
        _ = &mut channels.stop => break,
      }
    }

    if let Some(run) = current {
      events
        .send(ProviderEvent::TurnEnded {
          outcome: TurnOutcome::Failed {
            message: "session ended".into(),
          },
          run,
        })
        .ok();
    }

    dialogs.lock().unwrap().clear();

    rpc.kill().await;
  }

  pub(crate) fn spawn(
    rpc: Arc<Rpc>,
    records: mpsc::UnboundedReceiver<Record>,
    events: mpsc::UnboundedSender<ProviderEvent>,
    mode: String,
  ) -> Self {
    let (interrupts, interrupted) = mpsc::unbounded_channel();

    let (steers, steered) = mpsc::unbounded_channel();

    let (turns, turned) = mpsc::unbounded_channel();

    let (stop, stopped) = oneshot::channel();

    let dialogs = Dialogs::default();

    let task = tokio::spawn(Self::pump(
      rpc.clone(),
      Channels {
        interrupts: interrupted,
        records,
        steers: steered,
        stop: stopped,
        turns: turned,
      },
      events,
      dialogs.clone(),
    ));

    Self {
      capabilities: [
        Capability::Configure,
        Capability::ImagePrompts,
        Capability::LoadSession,
        Capability::McpHttp,
        Capability::Steer,
      ]
      .into_iter()
      .collect(),
      dialogs,
      interrupts,
      mode: Mutex::new(mode),
      rpc,
      steers,
      stop: Mutex::new(Some(stop)),
      task: Mutex::new(Some(task)),
      turns,
    }
  }
}

impl Session for PiSession {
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
      let result = async {
        match option.as_str() {
          Pi::MODE => {
            self
              .rpc
              .request::<Value>(
                "prompt",
                json!({ "message": format!("/mikage-mode {value}") }),
              )
              .await?;

            self.mode.lock().unwrap().clone_from(&value);
          }
          Pi::MODEL => {
            let (provider, model) = value.split_once('/').unwrap_or_default();

            self
              .rpc
              .request::<Value>(
                "set_model",
                json!({ "modelId": model, "provider": provider }),
              )
              .await?;
          }
          _ => {
            self
              .rpc
              .request::<Value>("set_thinking_level", json!({ "level": value }))
              .await?;
          }
        }

        let mode = self.mode.lock().unwrap().clone();

        Pi::options(&self.rpc, &mode).await
      }
      .await;

      result
        .boxed()
        .context(mikage_provider::error::Configure { option, value })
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
      let (id, dialog) = self
        .dialogs
        .lock()
        .unwrap()
        .remove(&request)
        .context(mikage_provider::error::RequestNotOpen { request })?;

      let record = match (response, dialog) {
        (ApprovalResponse::Answered { text }, Dialog::Input) => {
          json!({ "value": text })
        }
        (ApprovalResponse::Answered { .. } | ApprovalResponse::Declined, _)
        | (ApprovalResponse::Selected { .. }, Dialog::Input) => {
          json!({ "cancelled": true })
        }
        (ApprovalResponse::Selected { option }, Dialog::Confirm) => {
          json!({ "confirmed": option == "allow" })
        }
        (ApprovalResponse::Selected { option }, Dialog::Select) => {
          json!({ "value": option })
        }
      };

      let mut record = record;

      record["id"] = id.into();

      record["type"] = "extension_ui_response".into();

      self
        .rpc
        .send(&record)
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

  fn steer(&self, run: RunId, turn: TurnInput) -> mikage_provider::Result {
    self
      .steers
      .send((run, turn))
      .ok()
      .context(mikage_provider::error::SessionClosed)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn prompt() {
    #[track_caller]
    fn case(attachments: Vec<mikage_provider::Content>, expected: &Value) {
      assert_eq!(&PiSession::prompt("foo".into(), attachments), expected);
    }

    case(Vec::new(), &json!({ "message": "foo" }));

    case(
      vec![
        mikage_provider::Content::File("/bar.rs".parse().unwrap()),
        mikage_provider::Content::File("/baz.rs".parse().unwrap()),
      ],
      &json!({ "message": "foo\n\n@/bar.rs\n@/baz.rs" }),
    );

    case(
      vec![mikage_provider::Content::Image {
        data: "bar".into(),
        mime: "image/png",
      }],
      &json!({
        "message": "foo",
        "images": [{ "type": "image", "data": "bar", "mimeType": "image/png" }],
      }),
    );
  }
}
