use super::*;

pub(crate) struct Throwaway<'a> {
  pub(crate) acp: &'a Acp,
  pub(crate) harness: &'a Harness,
  pub(crate) model: Option<&'a str>,
  pub(crate) prompt: String,
  pub(crate) root: &'a Utf8Path,
}

impl Throwaway<'_> {
  async fn converse(
    session: &dyn Session,
    events: &mut mpsc::UnboundedReceiver<ProviderEvent>,
    option: Option<(String, String)>,
    prompt: String,
  ) -> Result<String> {
    if let Some((option, value)) = option {
      session
        .configure(option, value)
        .await
        .context(error::Session)?;
    }

    session
      .start_turn(TurnInput::new(RunId::generate(), prompt))
      .context(error::Session)?;

    let mut reply = String::new();

    loop {
      match events.recv().await.context(error::SessionEnded)? {
        ProviderEvent::ItemDelta {
          event: AgentEvent::MessageChunk { text },
          ..
        } => reply.push_str(&text),
        ProviderEvent::RequestOpened { request, .. } => session
          .respond(request, ApprovalResponse::Declined)
          .await
          .context(error::Session)?,
        ProviderEvent::TurnEnded {
          outcome: TurnOutcome::Completed { .. },
          ..
        } => return Ok(reply.trim().into()),
        ProviderEvent::TurnEnded {
          outcome:
            TurnOutcome::Failed { message } | TurnOutcome::Limited { message, .. },
          ..
        } => return error::TurnFailed { message }.fail(),
        _ => {}
      }
    }
  }

  pub(crate) async fn run(self) -> Result<String> {
    let Opened {
      mut events,
      options,
      session,
      ..
    } = self
      .acp
      .start(OpenSession {
        cwd: self.root.join(Acp::WORK),
        harness: self.harness.clone(),
        history: None,
        log: self.root.join("log"),
        mcp: None,
        resume: None,
        servers: Vec::new(),
      })
      .await?;

    let option = self.model.and_then(|model| {
      options
        .into_iter()
        .find(|option| {
          option.category == Some(Category::Model)
            && option.values.iter().any(|value| value.value == model)
        })
        .map(|option| (option.id, model.to_owned()))
    });

    let reply =
      Self::converse(&*session, &mut events, option, self.prompt).await;

    session.close().await;

    reply
  }
}
