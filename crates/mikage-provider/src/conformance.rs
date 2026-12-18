use {super::*, mikage_protocol::ConfigValue};

pub async fn conformance(driver: &dyn Driver, open: OpenSession) {
  let Opened {
    mut events,
    native,
    options,
    resumed,
    session,
  } = driver.open(open.clone()).await.unwrap();

  assert!(!resumed);

  assert_eq!(options, [option("foo")]);

  assert_eq!(
    session.configure("foo".into(), "baz".into()).await.unwrap(),
    [option("baz")],
  );

  let run = RunId::generate();

  session
    .start_turn(TurnInput {
      handoff: None,
      run,
      text: "foo".into(),
    })
    .unwrap();

  assert_eq!(
    events.recv().await.unwrap(),
    ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: "foo".into() },
    },
  );

  assert_eq!(
    events.recv().await.unwrap(),
    ProviderEvent::TurnEnded {
      outcome: TurnOutcome::Completed {
        stop_reason: StopReason::EndTurn,
      },
      run,
    },
  );

  let run = RunId::generate();

  session
    .start_turn(TurnInput {
      handoff: None,
      run,
      text: "request".into(),
    })
    .unwrap();

  let Some(ProviderEvent::RequestOpened {
    options, request, ..
  }) = events.recv().await
  else {
    panic!("expected request");
  };

  session
    .respond(
      request,
      ApprovalResponse::Selected {
        option: options[0].id.clone(),
      },
    )
    .await
    .unwrap();

  assert_eq!(
    events.recv().await.unwrap(),
    ProviderEvent::TurnEnded {
      outcome: TurnOutcome::Completed {
        stop_reason: StopReason::EndTurn,
      },
      run,
    },
  );

  assert_eq!(
    session
      .respond(request, ApprovalResponse::Declined)
      .await
      .unwrap_err()
      .to_string(),
    format!("request `{request}` is not open"),
  );

  let run = RunId::generate();

  session.interrupt(run).unwrap();

  session
    .start_turn(TurnInput {
      handoff: None,
      run,
      text: "foo".into(),
    })
    .unwrap();

  assert_eq!(
    events.recv().await.unwrap(),
    ProviderEvent::TurnEnded {
      outcome: TurnOutcome::Completed {
        stop_reason: StopReason::Cancelled,
      },
      run,
    },
  );

  for close in [false, true] {
    let run = RunId::generate();

    session
      .start_turn(TurnInput {
        handoff: None,
        run,
        text: "wait".into(),
      })
      .unwrap();

    assert_eq!(
      events.recv().await.unwrap(),
      ProviderEvent::ItemDelta {
        event: AgentEvent::MessageChunk {
          text: "wait".into(),
        },
      },
    );

    let outcome = if close {
      session.close().await;

      TurnOutcome::Failed {
        message: "session ended".into(),
      }
    } else {
      session.interrupt(run).unwrap();

      TurnOutcome::Completed {
        stop_reason: StopReason::Cancelled,
      }
    };

    assert_eq!(
      events.recv().await.unwrap(),
      ProviderEvent::TurnEnded { outcome, run },
    );
  }

  assert_eq!(events.recv().await, None);

  assert_eq!(
    session
      .start_turn(TurnInput {
        handoff: None,
        run: RunId::generate(),
        text: "foo".into(),
      })
      .unwrap_err()
      .to_string(),
    "session closed",
  );

  let Opened {
    mut events,
    native: loaded,
    resumed,
    session,
    ..
  } = driver
    .open(OpenSession {
      resume: Some(native.clone()),
      ..open
    })
    .await
    .unwrap();

  assert!(resumed);

  assert_eq!(loaded, native);

  let run = RunId::generate();

  session
    .start_turn(TurnInput {
      handoff: Some("bar".into()),
      run,
      text: "foo".into(),
    })
    .unwrap();

  assert_eq!(
    events.recv().await.unwrap(),
    ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: "foo".into() },
    },
  );

  session.close().await;
}

fn option(current: &str) -> ConfigOption {
  ConfigOption {
    category: Some("model".into()),
    current: current.into(),
    id: "foo".into(),
    name: "bar".into(),
    values: vec![
      ConfigValue {
        name: "Foo".into(),
        value: "foo".into(),
      },
      ConfigValue {
        name: "Baz".into(),
        value: "baz".into(),
      },
    ],
  }
}
