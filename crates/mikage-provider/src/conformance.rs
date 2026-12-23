use {super::*, mikage_protocol::Capability};

async fn approval(exchange: &mut Exchange) {
  let run = exchange.prompt("ask");

  exchange.expect([Exchange::says(run, "ask")]).await;

  let (request, ask) = exchange.asks(run).await;

  exchange
    .session
    .respond(
      request,
      ApprovalResponse::Selected {
        option: ask.options[0].id.clone(),
      },
    )
    .await
    .unwrap();

  exchange
    .expect([Exchange::ended(run, TurnOutcome::ended())])
    .await;

  exchange.refuses(request).await;
}

async fn configure(exchange: &Exchange) {
  assert_eq!(
    exchange
      .session
      .capabilities()
      .contains(Capability::Configure),
    !exchange.options.is_empty(),
  );

  let Some(option) = exchange.options.first() else {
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
    exchange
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

pub async fn conformance(
  driver: &dyn Driver,
  harness: Harness,
  commands: &[&str],
  resumed: &[&str],
  rejected: &str,
) {
  let mut exchange = Exchange::open(driver, harness.clone()).await;

  exchange.commands(commands).await;

  configure(&exchange).await;

  prompt(&mut exchange).await;

  approval(&mut exchange).await;

  interrupt_ask(&mut exchange).await;

  interrupt_before_start(&mut exchange).await;

  steer(&mut exchange).await;

  interrupt_and_close(&mut exchange).await;

  assert_eq!(
    driver
      .generate(
        &harness,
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

  let native = exchange.native.clone();

  let mut exchange =
    Exchange::open_with(driver, harness.clone(), |open| OpenSession {
      history: Some("bar".into()),
      resume: Some(Resume {
        cost: None,
        native: native.clone(),
      }),
      ..open
    })
    .await;

  exchange.commands(resumed).await;

  if exchange
    .session
    .capabilities()
    .contains(Capability::LoadSession)
  {
    assert_eq!(exchange.native, native);

    echo(&mut exchange, &["echo"]).await;
  } else {
    echo(&mut exchange, &["bar", "echo"]).await;
  }

  exchange.close([]).await;

  let mut exchange = Exchange::open_with(driver, harness, |open| OpenSession {
    history: Some("bar".into()),
    ..open
  })
  .await;

  exchange.commands(commands).await;

  history(&mut exchange, rejected).await;

  exchange.close([]).await;
}

async fn echo(exchange: &mut Exchange, expected: &[&str]) {
  let run = exchange.prompt("echo");

  assert_eq!(
    exchange
      .message(run)
      .await
      .split_whitespace()
      .collect::<Vec<&str>>(),
    expected,
  );

  exchange
    .expect([Exchange::ended(run, TurnOutcome::ended())])
    .await;
}

async fn history(exchange: &mut Exchange, rejected: &str) {
  let run = RunId::generate();

  exchange
    .session
    .start_turn(TurnInput {
      attachments: vec!["/foo.png".parse().unwrap()],
      ..TurnInput::new(run, "echo")
    })
    .unwrap();

  exchange
    .expect([Exchange::ended(
      run,
      TurnOutcome::Failed {
        message: "failed to read attachment `/foo.png`: No such file or \
                  directory (os error 2)"
          .into(),
      },
    )])
    .await;

  let run = exchange.prompt("qux");

  exchange
    .expect([Exchange::ended(
      run,
      TurnOutcome::Failed {
        message: rejected.into(),
      },
    )])
    .await;

  echo(exchange, &["bar", "echo"]).await;

  echo(exchange, &["echo"]).await;
}

async fn interrupt_and_close(exchange: &mut Exchange) {
  for text in ["wait", "fault"] {
    let run = exchange.prompt(text);

    exchange.expect([Exchange::says(run, text)]).await;

    exchange.session.interrupt(run).unwrap();

    exchange
      .expect([Exchange::ended(run, TurnOutcome::cancelled())])
      .await;
  }

  let run = exchange.prompt("wait");

  exchange.expect([Exchange::says(run, "wait")]).await;

  exchange
    .close([Exchange::ended(run, TurnOutcome::session_ended())])
    .await;

  assert_eq!(
    exchange
      .session
      .start_turn(TurnInput::new(RunId::generate(), "foo"))
      .unwrap_err()
      .to_string(),
    "session closed",
  );
}

async fn interrupt_ask(exchange: &mut Exchange) {
  let run = exchange.prompt("ask");

  exchange.expect([Exchange::says(run, "ask")]).await;

  let (request, _) = exchange.asks(run).await;

  exchange.session.interrupt(run).unwrap();

  exchange
    .expect([Exchange::ended(run, TurnOutcome::cancelled())])
    .await;

  exchange.refuses(request).await;

  let run = exchange.prompt("late");

  exchange.expect([Exchange::says(run, "late")]).await;

  exchange.session.interrupt(run).unwrap();

  exchange
    .expect([Exchange::ended(run, TurnOutcome::cancelled())])
    .await;
}

async fn interrupt_before_start(exchange: &mut Exchange) {
  let run = RunId::generate();

  exchange.session.interrupt(run).unwrap();

  exchange
    .session
    .start_turn(TurnInput::new(run, "foo"))
    .unwrap();

  exchange
    .expect([Exchange::ended(run, TurnOutcome::cancelled())])
    .await;
}

async fn prompt(exchange: &mut Exchange) {
  let run = exchange.prompt("foo");

  exchange
    .expect([
      Exchange::says(run, "bar"),
      Exchange::ended(run, TurnOutcome::ended()),
    ])
    .await;
}

async fn steer(exchange: &mut Exchange) {
  let (run, next) = (RunId::generate(), RunId::generate());

  let steer = TurnInput::new(next, "foo");

  if !exchange.session.capabilities().contains(Capability::Steer) {
    assert_eq!(
      exchange.session.steer(run, steer).unwrap_err().to_string(),
      "session cannot steer",
    );

    return;
  }

  exchange
    .session
    .start_turn(TurnInput::new(run, "wait"))
    .unwrap();

  exchange.expect([Exchange::says(run, "wait")]).await;

  exchange.session.steer(run, steer).unwrap();

  exchange
    .expect([
      ProviderEvent::TurnSteered {
        next,
        outcome: TurnOutcome::ended(),
        run,
      },
      Exchange::says(next, "bar"),
      Exchange::ended(next, TurnOutcome::ended()),
    ])
    .await;
}
