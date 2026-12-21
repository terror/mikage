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
        .configure(thread, option, value)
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
      Request::Automate { action, automation } => match action {
        AutomationAction::Delete => {
          client.delete_automation(automation).await?;
        }
        AutomationAction::Pause => {
          client.pause_automation(automation).await?;
        }
        AutomationAction::Resume => {
          client.resume_automation(automation).await?;
        }
        AutomationAction::Run => {
          let (thread, _) = client.run_automation(automation).await?;
          outbox.send(Message::Select(Selection::Thread(thread)));
        }
      },
      Request::Branches(project) => {
        let (branches, current) = client.branches(project).await?;
        outbox.send(Message::Branches(project, branches, current));
      }
      Request::Archive { archived, thread } => {
        if archived {
          client.archive_thread(thread).await?;
        } else {
          client.unarchive_thread(thread).await?;
        }
      }
      Request::Cancel(run) => {
        let result = client.cancel(run).await;

        if result.is_err() {
          outbox.send(Message::CancelFailed(run));
        }

        result?;
      }
      Request::Cleanup => {
        client.cleanup().await?;
      }
      Request::Close(thread) => client.close_thread(thread).await?,
      Request::Commit {
        message,
        push,
        thread,
      } => client.commit(thread, message, push).await?,
      Request::Configure {
        option,
        thread,
        value,
      } => client.configure(thread, option, value).await?,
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
      Request::Delete(thread) => client.delete_thread(thread).await?,
      Request::Diff(thread, options) => {
        let files = client
          .diff(thread, options.clone())
          .await
          .map_err(|error| error.to_string());
        outbox.send(Message::Diff(thread, options, files));
      }
      Request::EndSession(session) => client.end_session(session).await?,
      Request::Files(project, thread) => {
        let files = client.files(project, thread).await;
        outbox.send(Message::Files(
          (project, thread),
          files.as_ref().cloned().unwrap_or_default(),
        ));
        files?;
      }
      Request::Fork { run, thread } => {
        let fork = client.fork_thread(thread, run).await?;
        outbox.send(Message::Select(Selection::Thread(fork)));
      }
      Request::Open(root) => {
        let project = client.open_project(&root).await?;
        outbox.send(Message::Select(Selection::Project(project)));
      }
      Request::OpenAutomation(automation) => {
        let thread = client.open_automation(automation).await?;
        outbox.send(Message::Select(Selection::Thread(thread)));
      }
      Request::Pin { pinned, thread } => {
        if pinned {
          client.pin_thread(thread).await?;
        } else {
          client.unpin_thread(thread).await?;
        }
      }
      Request::Rename { thread, title } => {
        client.rename_thread(thread, title).await?;
      }
      Request::Reopen(thread) => client.reopen_thread(thread).await?,
      Request::Resolve { approval, response } => {
        client.resolve(approval, response).await?;
      }
      Request::Pr { message, thread } => {
        client.open_pull_request(thread, message).await?;
      }
      Request::Probe(harness) => client.probe(harness).await?,
      Request::Remove(project) => client.remove_project(project, true).await?,
      Request::Resume(thread) => client.resume(thread).await?,
      Request::Rewind { files, run } => {
        client.rewind(run, files).await?;
      }
      Request::Scratch { select } => {
        let project = client.open_scratch().await?;

        if select {
          outbox.send(Message::Select(Selection::Project(project)));
        }
      }
      Request::Send {
        harness,
        interrupt,
        prompt,
        thread,
      } => {
        if let Err(error) = client
          .send(
            thread,
            Some(harness),
            &prompt.text,
            prompt.attachments.clone(),
            interrupt,
          )
          .await
        {
          outbox.send(Message::Unsent {
            error: error.to_string(),
            prompt,
            thread: Some(thread),
          });
        }
      }
      Request::Settings(changes) => {
        client.configure_settings(changes).await?;
      }
      Request::SignIn { harness, method } => {
        client.sign_in(harness, method).await?;
      }
      Request::Snooze { thread, until } => match until {
        Some(until) => client.snooze_thread(thread, until).await?,
        None => client.wake_thread(thread).await?,
      },
      Request::Stop(run) => {
        let result = client.stop(run).await;

        if result.is_err() {
          outbox.send(Message::CancelFailed(run));
        }

        result?;
      }
      Request::View { run, thread } => client.view_thread(thread, run).await?,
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
