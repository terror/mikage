use super::*;

pub(crate) struct UiScript {
  clock: Duration,
  events: Vec<Value>,
}

impl UiScript {
  const DRAG: Duration = Duration::from_millis(300);

  const KEYSTROKE: Duration = Duration::from_millis(35);

  const START: Duration = Duration::from_millis(500);

  const STEP: Duration = Duration::from_millis(300);

  const TAIL: Duration = Duration::from_millis(400);

  const WAIT: Duration = Duration::from_secs(20);

  pub(crate) fn attach(self, path: &str) -> Self {
    self.event(
      Duration::ZERO,
      json!({"type": "file-dialog", "paths": [path]}),
    )
  }

  pub(crate) fn command(self, name: &str) -> Self {
    self.event(
      Duration::ZERO,
      json!({"type": "key", "name": name, "cmd": true}),
    )
  }

  pub(crate) fn drag(self, key: &str, dx: u32) -> Self {
    self.event(
      Self::DRAG,
      json!({
        "type": "drag",
        "key": key,
        "dx": dx,
        "dur": Self::DRAG.as_secs_f64(),
      }),
    )
  }

  pub(crate) fn drop_files(self, key: &str, path: &str) -> Self {
    self.event(
      Duration::ZERO,
      json!({"drop_files": {"paths": [path], "key": key}}),
    )
  }

  pub(crate) fn duration(&self) -> Duration {
    self.clock + Self::TAIL
  }

  fn event(mut self, span: Duration, mut event: Value) -> Self {
    event["t"] = json!(self.clock.as_secs_f64());

    if event.get("key").is_some() {
      event["wait_s"] = json!(Self::WAIT.as_secs());
    }

    self.events.push(event);
    self.clock += span + Self::STEP;
    self
  }

  pub(crate) fn hold(self) -> Self {
    self.mark_at("held", "settled")
  }

  pub(crate) fn hover(self, key: impl Display) -> Self {
    self.event(
      Duration::ZERO,
      json!({"type": "move", "key": key.to_string()}),
    )
  }

  pub(crate) fn key(self, name: &str) -> Self {
    self.event(Duration::ZERO, json!({"type": "key", "name": name}))
  }

  pub(crate) fn mark(self, name: &str) -> Self {
    self.event(Duration::ZERO, json!({"type": "mark", "name": name}))
  }

  pub(crate) fn mark_at(self, name: &str, key: &str) -> Self {
    self.event(
      Duration::ZERO,
      json!({"type": "mark", "name": name, "key": key}),
    )
  }

  pub(crate) fn menu(self, id: &str) -> Self {
    self.event(Duration::ZERO, json!({"menu": id}))
  }

  pub(crate) fn new() -> Self {
    Self {
      clock: Self::START,
      events: Vec::new(),
    }
  }

  pub(crate) fn quit(self) -> Self {
    self.event(Duration::ZERO, json!({"quit_request": true}))
  }

  pub(crate) fn shift(self, name: &str) -> Self {
    self.event(
      Duration::ZERO,
      json!({"type": "key", "name": name, "shift": true}),
    )
  }

  pub(crate) fn tap(self, key: impl Display) -> Self {
    self.event(
      Duration::ZERO,
      json!({"type": "tap", "key": key.to_string()}),
    )
  }

  pub(crate) fn text(self, text: &str) -> Self {
    self.event(
      Self::KEYSTROKE * u32::try_from(text.chars().count()).unwrap(),
      json!({"type": "type", "text": text}),
    )
  }
}

impl Display for UiScript {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    json!(self.events).fmt(f)
  }
}
