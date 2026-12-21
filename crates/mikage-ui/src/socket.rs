use super::*;

pub(crate) struct Socket {
  pub(crate) address: SocketAddr,
  pub(crate) client: Client,
  pub(crate) handle: Handle,
}

impl Socket {
  async fn create(
    client: &Client,
    base: Option<String>,
    config: BTreeMap<String, String>,
    harness: HarnessName,
    project: ProjectId,
    prompt: &Prompt,
    outbox: &Outbox,
  ) -> Result<(), (Option<ThreadId>, mikage_client::Error)> {
    let thread = client
      .create_thread(project, &PromptText::title(&prompt.text), base.as_deref())
      .await
      .map_err(|error| (None, error))?;

    outbox.send(Message::Select(Selection::Thread(thread)));

    for (option, value) in config {
      client
        .run(Command::Configure {
          option,
          thread,
          value,
        })
        .await
        .map_err(|error| (Some(thread), error))?;
    }

    client
      .send(
        thread,
        Some(harness),
        &prompt.text,
        prompt.attachments.clone(),
        false,
      )
      .await
      .map_err(|error| (Some(thread), error))?;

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
      Request::Create {
        base,
        config,
        harness,
        project,
        prompt,
      } => {
        if let Err((thread, error)) =
          Self::create(&client, base, config, harness, project, &prompt, outbox)
            .await
        {
          outbox.send(Message::Unsent {
            error: error.to_string(),
            prompt,
            thread,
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
