use {super::*, mikage_protocol::Capability};

struct Conformance {
  capabilities: Capabilities,
  events: mpsc::UnboundedReceiver<ProviderEvent>,
  session: Box<dyn Session>,
}

impl Conformance {
  async fn approval(&mut self) {
    let run = self.start("ask");

    self.expect_chunk(run, "ask").await;

    let Some(ProviderEvent::RequestOpened {
      options, request, ..
    }) = self.next().await
    else {
      panic!("expected request");
    };

    self
      .session
      .respond(
        request,
        ApprovalResponse::Selected {
          option: options[0].id.clone(),
        },
      )
      .await
      .unwrap();

    self.expect_ended(run, completed(StopReason::EndTurn)).await;

    assert_eq!(
      self
        .session
        .respond(request, ApprovalResponse::Declined)
        .await
        .unwrap_err()
        .to_string(),
      format!("request `{request}` is not open"),
    );
  }

  async fn configure(&self, options: &[ConfigOption]) {
    assert_eq!(
      self.capabilities.contains(Capability::Configure),
      !options.is_empty(),
    );

    let Some(option) = options.first() else {
      return;
    };

    let value = option
      .values
      .iter()
      .find(|value| value.value != option.current)
      .unwrap()
      .value
      .clone();

    assert_eq!(
      self
        .session
        .configure(option.id.clone(), value.clone())
        .await
        .unwrap()
        .into_iter()
        .find(|candidate| candidate.id == option.id)
        .unwrap()
        .current,
      value,
    );
  }

  async fn expect(&mut self, event: ProviderEvent) {
    assert_eq!(self.next().await.unwrap(), event);
  }

  async fn expect_chunk(&mut self, run: RunId, text: &str) {
    self
      .expect(ProviderEvent::ItemDelta {
        event: AgentEvent::MessageChunk { text: text.into() },
        run,
      })
      .await;
  }

  async fn expect_echo(&mut self, expected: &[&str]) {
    let run = self.start("echo");

    let Some(ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text },
      ..
    }) = self.next().await
    else {
      panic!("expected a message");
    };

    assert_eq!(text.split_whitespace().collect::<Vec<&str>>(), expected);

    self.expect_ended(run, completed(StopReason::EndTurn)).await;
  }

  async fn expect_ended(&mut self, run: RunId, outcome: TurnOutcome) {
    self.expect(ProviderEvent::TurnEnded { outcome, run }).await;
  }

  async fn history(driver: &dyn Driver, open: OpenSession) {
    let opened = driver
      .open(OpenSession {
        history: Some("bar".into()),
        ..open
      })
      .await
      .unwrap();

    let mut conformance = Self::new(opened);

    let run = RunId::generate();

    conformance
      .session
      .start_turn(TurnInput {
        attachments: vec!["/foo.png".parse().unwrap()],
        ..TurnInput::new(run, "echo")
      })
      .unwrap();

    conformance
      .expect_ended(
        run,
        TurnOutcome::Failed {
          message: "failed to read attachment `/foo.png`: No such file or \
                    directory (os error 2)"
            .into(),
        },
      )
      .await;

    conformance.expect_echo(&["bar", "echo"]).await;

    conformance.expect_echo(&["echo"]).await;

    conformance.session.close().await;
  }

  async fn interrupt_and_close(&mut self) {
    for close in [false, true] {
      let run = self.start("wait");

      self.expect_chunk(run, "wait").await;

      let outcome = if close {
        self.session.close().await;

        TurnOutcome::Failed {
          message: "session ended".into(),
        }
      } else {
        self.session.interrupt(run).unwrap();

        completed(StopReason::Cancelled)
      };

      self.expect_ended(run, outcome).await;
    }

    assert_eq!(self.next().await, None);

    assert_eq!(
      self
        .session
        .start_turn(TurnInput::new(RunId::generate(), "foo"))
        .unwrap_err()
        .to_string(),
      "session closed",
    );
  }

  async fn interrupt_ask(&mut self) {
    let run = self.start("ask");

    self.expect_chunk(run, "ask").await;

    let Some(ProviderEvent::RequestOpened { request, .. }) = self.next().await
    else {
      panic!("expected request");
    };

    self.session.interrupt(run).unwrap();

    self
      .expect_ended(run, completed(StopReason::Cancelled))
      .await;

    assert_eq!(
      self
        .session
        .respond(request, ApprovalResponse::Declined)
        .await
        .unwrap_err()
        .to_string(),
      format!("request `{request}` is not open"),
    );

    let run = self.start("late");

    self.expect_chunk(run, "late").await;

    self.session.interrupt(run).unwrap();

    self
      .expect_ended(run, completed(StopReason::Cancelled))
      .await;
  }

  async fn interrupt_before_start(&mut self) {
    let run = RunId::generate();

    self.session.interrupt(run).unwrap();

    self.session.start_turn(TurnInput::new(run, "foo")).unwrap();

    self
      .expect_ended(run, completed(StopReason::Cancelled))
      .await;
  }

  fn new(
    Opened {
      events, session, ..
    }: Opened,
  ) -> Self {
    Self {
      capabilities: session.capabilities().clone(),
      events,
      session,
    }
  }

  async fn next(&mut self) -> Option<ProviderEvent> {
    loop {
      match self.events.recv().await {
        Some(ProviderEvent::Commands { .. }) => {}
        event => return event,
      }
    }
  }

  async fn prompt(&mut self) {
    let run = self.start("foo");

    self.expect_chunk(run, "bar").await;

    self.expect_ended(run, completed(StopReason::EndTurn)).await;
  }

  async fn resume(&self, driver: &dyn Driver, open: OpenSession) {
    let Resume { native, .. } = open.resume.clone().unwrap();

    let opened = driver.open(open).await.unwrap();

    let expected: &[&str] =
      if self.capabilities.contains(Capability::LoadSession) {
        assert_eq!(opened.native, native);

        &["echo"]
      } else {
        &["bar", "echo"]
      };

    let mut resumed = Self::new(opened);

    resumed.expect_echo(expected).await;

    resumed.session.close().await;
  }

  fn start(&self, text: &str) -> RunId {
    let run = RunId::generate();

    self.session.start_turn(TurnInput::new(run, text)).unwrap();

    run
  }

  async fn steer(&mut self) {
    let run = RunId::generate();

    let steered = RunId::generate();

    let steer = TurnInput::new(steered, "foo");

    if !self.capabilities.contains(Capability::Steer) {
      assert_eq!(
        self.session.steer(run, steer).unwrap_err().to_string(),
        "session cannot steer",
      );

      return;
    }

    self
      .session
      .start_turn(TurnInput::new(run, "wait"))
      .unwrap();

    self.expect_chunk(run, "wait").await;

    self.session.steer(run, steer).unwrap();

    self
      .expect(ProviderEvent::TurnSteered {
        next: steered,
        outcome: completed(StopReason::EndTurn),
        run,
      })
      .await;

    self.expect_chunk(steered, "bar").await;

    self
      .expect_ended(steered, completed(StopReason::EndTurn))
      .await;
  }
}

fn completed(stop_reason: StopReason) -> TurnOutcome {
  TurnOutcome::Completed { stop_reason }
}

pub async fn conformance(driver: &dyn Driver, open: OpenSession) {
  let opened = driver.open(open.clone()).await.unwrap();

  let native = opened.native.clone();

  let options = opened.options.clone();

  let mut conformance = Conformance::new(opened);

  conformance.configure(&options).await;

  conformance.prompt().await;

  conformance.approval().await;

  conformance.interrupt_ask().await;

  conformance.interrupt_before_start().await;

  conformance.steer().await;

  conformance.interrupt_and_close().await;

  assert_eq!(
    driver
      .generate(
        &open.harness,
        Generation {
          model: None,
          prompt: "foo".into(),
          timeout: Duration::from_mins(1),
        },
      )
      .await
      .unwrap(),
    "bar",
  );

  conformance
    .resume(
      driver,
      OpenSession {
        history: Some("bar".into()),
        resume: Some(Resume { cost: None, native }),
        ..open.clone()
      },
    )
    .await;

  Conformance::history(driver, open).await;
}
