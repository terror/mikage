use super::*;

#[derive(Debug)]
pub struct Turn<R> {
  ended: bool,
  events: mpsc::UnboundedSender<ProviderEvent>,
  requests: Requests<R>,
  run: RunId,
  stopping: bool,
}

impl<R> Turn<R> {
  #[must_use]
  pub fn end(mut self, outcome: TurnOutcome) -> Vec<R> {
    self.finish(outcome)
  }

  fn finish(&mut self, outcome: TurnOutcome) -> Vec<R> {
    self.ended = true;

    let requests = self.requests.drain();

    self.send(ProviderEvent::TurnEnded {
      outcome,
      run: self.run,
    });

    requests
  }

  pub fn item(&self, event: AgentEvent) {
    self.send(ProviderEvent::ItemDelta {
      event,
      run: self.run,
    });
  }

  pub(crate) fn new(
    run: RunId,
    events: mpsc::UnboundedSender<ProviderEvent>,
    requests: Requests<R>,
  ) -> Self {
    Self {
      ended: false,
      events,
      requests,
      run,
      stopping: false,
    }
  }

  #[must_use]
  pub fn request(&self, request: R, ask: Ask) -> Option<R> {
    if self.stopping {
      return Some(request);
    }

    let Ask {
      detail,
      input,
      options,
      title,
    } = ask;

    let id = ApprovalId::generate();

    self.requests.insert(id, request);

    self.send(ProviderEvent::RequestOpened {
      detail,
      input,
      options,
      request: id,
      run: self.run,
      title,
    });

    None
  }

  #[must_use]
  pub fn run(&self) -> RunId {
    self.run
  }

  fn send(&self, event: ProviderEvent) {
    self.events.send(event).ok();
  }

  pub fn steer(&mut self, next: RunId, outcome: TurnOutcome) {
    self.send(ProviderEvent::TurnSteered {
      next,
      outcome,
      run: self.run,
    });

    self.run = next;

    self.stopping = false;
  }

  #[must_use]
  pub fn stop(&mut self) -> Vec<R> {
    self.stopping = true;

    self.requests.drain()
  }

  #[must_use]
  pub fn stopping(&self) -> bool {
    self.stopping
  }

  pub fn used(&self, usage: Usage) {
    self.send(ProviderEvent::Used {
      run: self.run,
      usage,
    });
  }
}

impl<R> Drop for Turn<R> {
  fn drop(&mut self) {
    if !self.ended {
      self.finish(TurnOutcome::session_ended());
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn dropped() {
    let (turns, mut events) = Turns::<&str>::new();

    let turn = turns.wake(None);

    let run = turn.run();

    let ask = Ask {
      detail: ToolDetail::default(),
      input: false,
      options: Vec::new(),
      title: "foo".into(),
    };

    assert_eq!(turn.request("bar", ask), None);

    drop(turn);

    assert_eq!(
      events.try_recv(),
      Ok(ProviderEvent::TurnStarted { notice: None, run }),
    );

    let Ok(ProviderEvent::RequestOpened { request, .. }) = events.try_recv()
    else {
      panic!("expected a request");
    };

    assert_eq!(
      events.try_recv(),
      Ok(ProviderEvent::TurnEnded {
        outcome: TurnOutcome::session_ended(),
        run,
      }),
    );

    assert_eq!(
      turns.requests().take(request).unwrap_err().to_string(),
      format!("request `{request}` is not open"),
    );
  }
}
