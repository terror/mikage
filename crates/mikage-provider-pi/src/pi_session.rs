use super::*;

pub(crate) struct PiSession {
  capabilities: Capabilities,
  dialogs: Dialogs,
  mode: Mutex<PiMode>,
  rpc: Arc<Rpc>,
  steers: mpsc::UnboundedSender<(RunId, TurnInput)>,
  worker: Worker,
}

impl PiSession {
  pub(crate) fn spawn(
    rpc: Arc<Rpc>,
    records: mpsc::UnboundedReceiver<Record>,
    events: mpsc::UnboundedSender<ProviderEvent>,
    history: Option<String>,
    mode: PiMode,
  ) -> Self {
    let (steers, steered) = mpsc::unbounded_channel();

    let dialogs = Dialogs::default();

    let worker = Worker::spawn(|controls| {
      Pump {
        accepting: None,
        controls,
        current: None,
        dialogs: dialogs.clone(),
        events,
        history,
        interrupted: HashSet::new(),
        last: TurnOutcome::ended(),
        records,
        rpc: rpc.clone(),
        sending: None,
        steering: VecDeque::new(),
        steers: steered,
      }
      .run()
    });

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
      mode: Mutex::new(mode),
      rpc,
      steers,
      worker,
    }
  }
}

impl Session for PiSession {
  fn capabilities(&self) -> &Capabilities {
    &self.capabilities
  }

  fn close(&self) -> BoxFuture<'_, ()> {
    Box::pin(self.worker.close())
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
            let mode =
              value.parse::<PiMode>().ok().context(error::UnknownMode)?;

            self
              .rpc
              .request(Prompt::new(format!("/mikage-mode {mode}"), Vec::new()))
              .await?;

            *self.mode.lock().unwrap() = mode;
          }
          Pi::MODEL => {
            let (provider, model) = value.split_once('/').unwrap_or_default();

            self
              .rpc
              .request(SetModel {
                model_id: model.into(),
                provider: provider.into(),
              })
              .await?;
          }
          _ => {
            self
              .rpc
              .request(SetThinkingLevel {
                level: value.clone(),
              })
              .await?;
          }
        }

        let mode = *self.mode.lock().unwrap();

        Pi::options(&self.rpc, mode).await
      }
      .await;

      result
        .boxed()
        .context(mikage_provider::error::Configure { option, value })
    })
  }

  fn interrupt(&self, run: RunId) -> mikage_provider::Result {
    self.worker.interrupt(run)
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

      let answer = match (response, dialog) {
        (ApprovalResponse::Answered { text }, Dialog::Input) => {
          DialogAnswer::Value { value: text }
        }
        (ApprovalResponse::Answered { .. } | ApprovalResponse::Declined, _)
        | (ApprovalResponse::Selected { .. }, Dialog::Input) => {
          DialogAnswer::Cancelled { cancelled: true }
        }
        (ApprovalResponse::Selected { option }, Dialog::Confirm) => {
          DialogAnswer::Confirmed {
            confirmed: option == "allow",
          }
        }
        (ApprovalResponse::Selected { option }, Dialog::Select) => {
          DialogAnswer::Value { value: option }
        }
      };

      self
        .rpc
        .send(ExtensionUiResponse { answer, id })
        .await
        .boxed()
        .context(mikage_provider::error::Respond { request })
    })
  }

  fn start_turn(&self, turn: TurnInput) -> mikage_provider::Result {
    self.worker.start_turn(turn)
  }

  fn steer(&self, run: RunId, turn: TurnInput) -> mikage_provider::Result {
    self
      .steers
      .send((run, turn))
      .ok()
      .context(mikage_provider::error::SessionClosed)
  }
}
