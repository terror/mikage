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
      Request::Automate { action, automation } => match action {
        AutomationAction::Delete => {
          client.run(Command::DeleteAutomation { automation }).await?;
        }
        AutomationAction::Pause => {
          client.run(Command::PauseAutomation { automation }).await?;
        }
        AutomationAction::Resume => {
          client.run(Command::ResumeAutomation { automation }).await?;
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
          client.run(Command::ArchiveThread { thread }).await?;
        } else {
          client.run(Command::UnarchiveThread { thread }).await?;
        }
      }
      Request::Cancel(run) => {
        let result = client.run(Command::Cancel { run }).await;

        if result.is_err() {
          outbox.send(Message::CancelFailed(run));
        }

        result?;
      }
      Request::Cleanup => {
        client.cleanup().await?;
      }
      Request::Close(thread) => {
        client.run(Command::CloseThread { thread }).await?;
      }
      Request::Commit {
        message,
        push,
        thread,
      } => {
        client
          .run(Command::Commit {
            message,
            push,
            thread,
          })
          .await?;
      }
      Request::Configure {
        option,
        thread,
        value,
      } => {
        client
          .run(Command::Configure {
            option,
            thread,
            value,
          })
          .await?;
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
      Request::Delete(thread) => {
        client.run(Command::DeleteThread { thread }).await?;
      }
      Request::Diff(thread, options) => {
        let files = client
          .diff(thread, options.clone())
          .await
          .map_err(|error| error.to_string());
        outbox.send(Message::Diff(thread, options, files));
      }
      Request::EndSession(session) => {
        client.run(Command::EndSession { session }).await?;
      }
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
          client.run(Command::PinThread { thread }).await?;
        } else {
          client.run(Command::UnpinThread { thread }).await?;
        }
      }
      Request::Rename { thread, title } => {
        client.run(Command::RenameThread { thread, title }).await?;
      }
      Request::Reopen(thread) => {
        client.run(Command::ReopenThread { thread }).await?;
      }
      Request::Resolve { approval, response } => {
        client.run(Command::Resolve { approval, response }).await?;
      }
      Request::Pr { message, thread } => {
        client
          .run(Command::OpenPullRequest { message, thread })
          .await?;
      }
      Request::Probe(harness) => client.run(Command::Probe { harness }).await?,
      Request::Remove(project) => {
        client
          .run(Command::RemoveProject {
            force: true,
            project,
          })
          .await?;
      }
      Request::Resume(thread) => client.run(Command::Resume { thread }).await?,
      Request::Rewind { files, run } => {
        client.run(Command::Rewind { files, run }).await?;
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
        client.run(Command::ConfigureSettings { changes }).await?;
      }
      Request::SignIn { harness, method } => {
        client.run(Command::SignIn { harness, method }).await?;
      }
      Request::Snooze { thread, until } => match until {
        Some(until) => {
          client.run(Command::SnoozeThread { thread, until }).await?;
        }
        None => client.run(Command::WakeThread { thread }).await?,
      },
      Request::Stop(run) => {
        let result = client.run(Command::Stop { run }).await;

        if result.is_err() {
          outbox.send(Message::CancelFailed(run));
        }

        result?;
      }
      Request::View { run, thread } => {
        client.run(Command::ViewThread { run, thread }).await?;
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
