use super::*;

pub(crate) mod beat;
pub(crate) mod script;
pub(crate) mod stage;

#[derive(Clone)]
pub(crate) struct Demo(Arc<Mutex<Stage>>);

impl Demo {
  fn schedule(&self, run: RunId, delay: u64) {
    let demo = self.clone();

    rune::task::spawn_after("demo", Duration::from_millis(delay), move || {
      let next = demo.0.lock().unwrap().advance(run);

      if let Some((run, delay)) = next {
        demo.schedule(run, delay);
      }
    })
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

      if let Some(delay) = next {
        demo.schedule(run, delay);
      }
    }
  }
}

impl Remote for Demo {
  fn address(&self) -> String {
    "demo".into()
  }

  fn request(&self, request: Request, _: Outbox) {
    let next = self.0.lock().unwrap().handle(request);

    if let Some((run, delay)) = next {
      self.schedule(run, delay);
    }
  }
}
