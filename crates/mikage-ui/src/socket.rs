use super::*;

pub(crate) struct Socket {
  pub(crate) address: SocketAddr,
  pub(crate) client: Client,
  pub(crate) handle: Handle,
}

impl Socket {
  async fn create(
    client: &Client,
    new: NewThread,
    outbox: &Outbox,
  ) -> Result<(), (DraftKey, mikage_client::Error)> {
    let NewThread {
      base,
      config,
      draft,
      harness,
      project,
      prompt,
    } = new;

    let thread = client
      .create_thread(
        project,
        &PromptText::title(&prompt.text, &prompt.attachments),
        base.as_deref(),
      )
      .await
      .map_err(|error| (draft, error))?;

    outbox.send(Message::Created { draft, thread });

    let draft = DraftKey::Thread(thread);

    for (option, value) in config {
      client
        .run(Command::Configure {
          option,
          thread,
          value,
        })
        .await
        .map_err(|error| (draft, error))?;
    }

    client
      .send(
        thread,
        Some(harness),
        &prompt.text,
        prompt.attachments,
        SendMode::Queue,
      )
      .await
      .map_err(|error| (draft, error))?;

    Ok(())
  }

  async fn perform(
    client: Client,
    request: Request,
    outbox: &Outbox,
  ) -> Result<(), mikage_client::Error> {
    match request {
      Request::Command(command) => {
        let result = client
          .execute(command.clone())
          .await
          .map_err(|error| error.to_string());

        outbox.send(Message::Reply { command, result });
      }
      Request::Create(new) => {
        let prompt = new.prompt.clone();

        if let Err((draft, error)) = Self::create(&client, new, outbox).await {
          outbox.send(Message::Unsent {
            draft,
            error: error.to_string(),
            prompt,
          });
        }
      }
      Request::Scratch { select } => {
        let project = client.open_scratch().await?;

        if select {
          outbox.send(Message::Select(Selection::Project(project)));
        }
      }
    }

    Ok(())
  }
}

impl Remote for Socket {
  fn address(&self) -> String {
    self.address.to_string()
  }

  fn request(&self, request: Request, outbox: Outbox) {
    let client = self.client.clone();

    self.handle.spawn(async move {
      if let Err(error) = Self::perform(client, request, &outbox).await {
        outbox.sender.send(Message::Error(error.to_string())).ok();
      }

      outbox.wake();
    });
  }
}
