use super::*;

pub(crate) struct Agent {
  asked: Option<String>,
  gated: Option<&'static str>,
  held: Option<String>,
  last: String,
  late: bool,
  model: String,
  outbox: Vec<Record>,
  queued: bool,
  running: bool,
  session: Option<String>,
}

impl Agent {
  fn abort(&mut self) {
    if let Some(id) = self.held.take() {
      self.outbox.push(Record::rejected(id, &Error::Failed));
    } else if self.late {
      self.outbox.push(Record::CONFIRM);
    } else {
      self.settle(true);
    }
  }

  fn answered(&mut self, confirmed: bool) {
    if let Some(id) = self.asked.take() {
      self.steered(id);
      self.say("bar");
    }

    if let Some(text) = self.gated.take().filter(|_| confirmed) {
      self.say(text);
    }

    let aborted = mem::take(&mut self.late);

    self.settle(aborted);
  }

  fn end(&mut self, message: Message) {
    self.outbox.push(Record::MessageEnd { message });
  }

  pub(crate) fn new(model: String) -> Self {
    Self {
      asked: None,
      gated: None,
      held: None,
      last: String::new(),
      late: false,
      model,
      outbox: Vec::new(),
      queued: false,
      running: false,
      session: None,
    }
  }

  fn play(&mut self, scenario: Scenario, message: &str) {
    match scenario {
      Scenario::Ask => {
        self.say("ask");
        self.outbox.push(Record::CONFIRM);
        return;
      }
      Scenario::Compact => {
        self.outbox.extend([
          Record::CompactionStart,
          Record::CompactionEnd {
            aborted: false,
            result: Compacted {
              estimated_tokens_after: 8_000,
              tokens_before: 53_000,
            },
          },
        ]);

        self.say("bar");
      }
      Scenario::Echo => self.say(message),
      Scenario::Error => self.end(Message::error()),
      Scenario::Exhaust => {
        self.retry(1);
        self.retry(2);
        self.end(Message::error());

        self.outbox.push(Record::AutoRetryEnd {
          attempt: 2,
          final_error: Some("bar"),
          success: false,
        });
      }
      Scenario::Late => {
        self.late = true;
        self.say("late");
        return;
      }
      Scenario::Length => self.end(Message::new("length")),
      Scenario::Model => self.say(&self.model.clone()),
      Scenario::Reply => self.say("bar"),
      Scenario::Retry => {
        self.retry(1);
        self.say("bar");
        self.retried();
        self.retry(1);
        self.retried();
      }
      Scenario::Tool => self.outbox.extend(Record::read()),
      Scenario::Usage => {
        self.say("bar");

        self.end(Message {
          model: Some(self.model.clone()),
          usage: Some(TokenUsage::default()),
          ..Message::new("stop")
        });
      }
      Scenario::Wait => {
        self.say("wait");
        return;
      }
      Scenario::Wake => {
        self.say("bar");
        self.settle(false);
        self.running = true;
        self.outbox.push(Record::AgentStart);
        self.say("woken");
      }
      Scenario::Write => {
        self.gated = Some("bar");
        self.outbox.push(Record::GATE);
        return;
      }
    }

    self.settle(false);
  }

  fn prompt(&mut self, id: String, message: &str) {
    let text = message.rsplit("\n\n").next().unwrap_or_default();

    match text {
      "/foo" => {
        self.held = Some(id);
        return;
      }
      "fault" => {
        self.held = Some(id);
        return self.say(text);
      }
      _ => {}
    }

    let scenario = match text.parse() {
      Ok(scenario) => scenario,
      Err(error) => return self.outbox.push(Record::rejected(id, &error)),
    };

    self.running = true;

    self.respond(id, Data::STARTED);

    if mem::take(&mut self.queued) {
      self.queue(&[]);
    }

    self.play(scenario, message);
  }

  fn queue(&mut self, steering: &'static [&'static str]) {
    self.outbox.push(Record::QueueUpdate {
      follow_up: &[],
      steering,
    });
  }

  pub(crate) fn receive(
    &mut self,
    Envelope { id, request }: Envelope,
  ) -> Result<Vec<Record>> {
    match request {
      Request::Abort => {
        self.abort();
        self.respond(id, Data::Null);
      }
      Request::ClearQueue => {
        self.queued = false;
        self.queue(&[]);
        self.respond(id, Data::CLEARED);
      }
      Request::ExtensionUiResponse { confirmed } => self.answered(confirmed),
      Request::GetAvailableModels => self.respond(id, Data::models()),
      Request::GetAvailableThinkingLevels => self.respond(id, Data::LEVELS),
      Request::GetCommands => self.respond(id, Data::COMMANDS),
      Request::GetLastAssistantText => self.respond(
        id,
        Data::Text {
          text: self.last.clone(),
        },
      ),
      Request::GetState => self.respond(
        id,
        Data::State {
          message_count: self.session.iter().count(),
          model: Some(self.model.clone())
            .filter(|model| !model.is_empty())
            .map(Model::new),
          session_id: self.session.clone().unwrap_or_else(|| "foo".into()),
          thinking_level: "off",
        },
      ),
      Request::Prompt { message } => self.prompt(id, &message),
      Request::SetModel { model_id } => {
        self.model = model_id;
        self.respond(id, Data::Null);
      }
      Request::Steer { message } => self.steer(id, &message)?,
    }

    Ok(mem::take(&mut self.outbox))
  }

  fn respond(&mut self, id: String, data: Data) {
    self.outbox.push(Record::Response {
      data: Some(data),
      error: None,
      id,
      success: true,
    });
  }

  pub(crate) fn resume(&mut self, session: Option<String>) {
    self.session = session;
  }

  fn retried(&mut self) {
    self.end(Message::new("stop"));

    self.outbox.push(Record::AutoRetryEnd {
      attempt: 1,
      final_error: None,
      success: true,
    });
  }

  fn retry(&mut self, attempt: u32) {
    self.end(Message::error());

    self.outbox.push(Record::AutoRetryStart {
      attempt,
      delay_ms: 2000,
      error_message: "foo",
      max_attempts: 3,
    });
  }

  fn say(&mut self, text: &str) {
    self.last = text.into();

    self.outbox.push(Record::MessageUpdate {
      assistant_message_event: Delta::TextDelta {
        content_index: 0,
        delta: text.into(),
      },
    });
  }

  fn settle(&mut self, aborted: bool) {
    if mem::take(&mut self.running) {
      self.outbox.push(Record::AgentSettled { aborted });
    }
  }

  fn steer(&mut self, id: String, message: &str) -> Result {
    if let Some(held) = self.held.take() {
      self.queue(&["foo"]);
      self.respond(id, Data::QUEUED);
      self.respond(held, Data::HANDLED);
      self.queued = true;
      return Ok(());
    }

    match message.parse()? {
      Steering::Ask => {
        self.asked = Some(id);
        self.outbox.push(Record::CONFIRM);
      }
      Steering::Hold => {
        self.queue(&["foo"]);
        self.respond(id, Data::QUEUED);
      }
      Steering::Reply => {
        self.steered(id);
        self.say("bar");
        self.settle(false);
      }
      Steering::Wait => {
        self.steered(id);
        self.say("wait");
      }
    }

    Ok(())
  }

  fn steered(&mut self, id: String) {
    self.queue(&["foo"]);
    self.respond(id, Data::QUEUED);
    self.queue(&[]);
  }
}
