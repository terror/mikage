use {super::*, mikage_protocol::Capability};

async fn next(
  events: &mut mpsc::UnboundedReceiver<ProviderEvent>,
) -> Option<ProviderEvent> {
  loop {
    match events.recv().await {
      Some(ProviderEvent::Commands { .. }) => {}
      event => return event,
    }
  }
}

pub async fn conformance(driver: &dyn Driver, open: OpenSession) {
  let Opened {
    mut events,
    native,
    options,
    resumed,
    session,
  } = driver.open(open.clone()).await.unwrap();

  let capabilities = session.capabilities().clone();

  assert!(!resumed);

  assert_eq!(
    capabilities.contains(Capability::Configure),
    !options.is_empty(),
  );

  if let Some(option) = options.first() {
    let value = option
      .values
      .iter()
      .find(|value| value.value != option.current)
      .unwrap()
      .value
      .clone();

    assert_eq!(
      session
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

  let run = RunId::generate();

  session
    .start_turn(TurnInput {
      attachments: Vec::new(),
      handoff: None,
      run,
      text: "foo".into(),
    })
    .unwrap();

  assert_eq!(
    next(&mut events).await.unwrap(),
    ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: "bar".into() },
    },
  );

  assert_eq!(
    next(&mut events).await.unwrap(),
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
      attachments: Vec::new(),
      handoff: None,
      run,
      text: "ask".into(),
    })
    .unwrap();

  assert_eq!(
    next(&mut events).await.unwrap(),
    ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: "ask".into() },
    },
  );

  let Some(ProviderEvent::RequestOpened {
    options, request, ..
  }) = next(&mut events).await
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
    next(&mut events).await.unwrap(),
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
      attachments: Vec::new(),
      handoff: None,
      run,
      text: "foo".into(),
    })
    .unwrap();

  assert_eq!(
    next(&mut events).await.unwrap(),
    ProviderEvent::TurnEnded {
      outcome: TurnOutcome::Completed {
        stop_reason: StopReason::Cancelled,
      },
      run,
    },
  );

  let run = RunId::generate();

  let steered = RunId::generate();

  let steer = TurnInput {
    attachments: Vec::new(),
    handoff: None,
    run: steered,
    text: "foo".into(),
  };

  if capabilities.contains(Capability::Steer) {
    session
      .start_turn(TurnInput {
        attachments: Vec::new(),
        handoff: None,
        run,
        text: "wait".into(),
      })
      .unwrap();

    assert_eq!(
      next(&mut events).await.unwrap(),
      ProviderEvent::ItemDelta {
        event: AgentEvent::MessageChunk {
          text: "wait".into(),
        },
      },
    );

    session.steer(run, steer).unwrap();

    assert_eq!(
      next(&mut events).await.unwrap(),
      ProviderEvent::TurnSteered {
        next: steered,
        outcome: TurnOutcome::Completed {
          stop_reason: StopReason::EndTurn,
        },
        run,
      },
    );

    assert_eq!(
      next(&mut events).await.unwrap(),
      ProviderEvent::ItemDelta {
        event: AgentEvent::MessageChunk { text: "bar".into() },
      },
    );

    assert_eq!(
      next(&mut events).await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::Completed {
          stop_reason: StopReason::EndTurn,
        },
        run: steered,
      },
    );
  } else {
    assert_eq!(
      session.steer(run, steer).unwrap_err().to_string(),
      "session cannot steer",
    );
  }

  for close in [false, true] {
    let run = RunId::generate();

    session
      .start_turn(TurnInput {
        attachments: Vec::new(),
        handoff: None,
        run,
        text: "wait".into(),
      })
      .unwrap();

    assert_eq!(
      next(&mut events).await.unwrap(),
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
      next(&mut events).await.unwrap(),
      ProviderEvent::TurnEnded { outcome, run },
    );
  }

  assert_eq!(next(&mut events).await, None);

  assert_eq!(
    session
      .start_turn(TurnInput {
        attachments: Vec::new(),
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

  assert_eq!(resumed, capabilities.contains(Capability::LoadSession));

  if resumed {
    assert_eq!(loaded, native);
  }

  let run = RunId::generate();

  session
    .start_turn(TurnInput {
      attachments: Vec::new(),
      handoff: Some("bar".into()),
      run,
      text: "foo".into(),
    })
    .unwrap();

  assert_eq!(
    next(&mut events).await.unwrap(),
    ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: "bar".into() },
    },
  );

  session.close().await;
}
