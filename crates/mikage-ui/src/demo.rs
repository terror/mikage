use super::*;

pub(crate) mod beat;
pub(crate) mod script;
pub(crate) mod stage;
pub(crate) mod wake;

#[derive(Clone)]
pub(crate) struct Demo(Arc<Mutex<Stage>>);

impl Demo {
  fn schedule(&self, wake: Wake) {
    let demo = self.clone();

    rune::task::spawn_after(
      "demo",
      Duration::from_millis(wake.delay),
      move || {
        let next = demo.0.lock().unwrap().advance(wake.run);

        if let Some(wake) = next {
          demo.schedule(wake);
        }
      },
    )
    .ok();
  }

  fn schedule_clone(&self, clone: CloneId) {
    let demo = self.clone();

    rune::task::spawn_after(
      "demo",
      Duration::from_millis(Stage::CLONE_STEP),
      move || {
        if demo.0.lock().unwrap().progress(clone) {
          demo.schedule_clone(clone);
        }
      },
    )
    .ok();
  }

  pub(crate) fn start(outbox: Outbox) {
    let mut stage = Stage::new(outbox);

    let (selected, live) = script::seed(&mut stage, unix_ms());

    let outbox = stage.outbox.clone();

    let demo = Self(Arc::new(Mutex::new(stage)));

    outbox.send(Message::Connected(Arc::new(demo.clone())));

    outbox.send(Message::Select(Selection::Thread(selected)));

    for run in live {
      let next = demo.0.lock().unwrap().next(run);

      if let Some(wake) = next {
        demo.schedule(wake);
      }
    }
  }
}

impl Remote for Demo {
  fn address(&self) -> String {
    "demo".into()
  }

  fn request(&self, request: Request, _: Outbox) {
    let (next, clone) = {
      let mut stage = self.0.lock().unwrap();

      (stage.handle(request), stage.started.take())
    };

    if let Some(wake) = next {
      self.schedule(wake);
    }

    if let Some(clone) = clone {
      self.schedule_clone(clone);
    }
  }
}
