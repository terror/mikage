use super::*;

#[derive(Default)]
pub(crate) struct Toasts(ToastStack<Toast>);

impl Toasts {
  const SHOWN: usize = 3;

  pub(crate) fn clear(&mut self) {
    self.0 = ToastStack::default();
  }

  pub(crate) fn dismiss(&mut self, key: &str, now: i64) {
    let id = self
      .0
      .entries()
      .iter()
      .find(|entry| entry.key == key)
      .map(|entry| entry.id);

    if id.is_some() {
      self.step(ToastEvent::Dismissed {
        id,
        now: Self::seconds(now),
      });
    }
  }

  pub(crate) fn focus(&mut self, focused: bool, now: i64) {
    self.step(ToastEvent::Page {
      now: Self::seconds(now),
      page: if focused {
        ToastPage::Shown
      } else {
        ToastPage::Hidden
      },
    });
  }

  pub(crate) fn hover(&mut self, over: bool, now: i64) {
    let now = Self::seconds(now);

    self.step(if over {
      ToastEvent::PointerOver { now }
    } else {
      ToastEvent::PointerLeft { now }
    });
  }

  pub(crate) fn iter(&self) -> impl Iterator<Item = &Toast> {
    self.0.entries().iter().rev().map(|entry| &entry.options)
  }

  pub(crate) fn push(&mut self, toast: Toast, now: i64) {
    self.step(ToastEvent::Shown {
      key: toast.key.clone(),
      now: Self::seconds(now),
      secs: match toast.lifetime {
        Lifetime::For(duration) => Some(Self::seconds(duration)),
        Lifetime::Until(_) => None,
      },
      options: toast,
    });
  }

  #[expect(clippy::cast_precision_loss)]
  fn seconds(ms: i64) -> f64 {
    ms as f64 / 1000.0
  }

  pub(crate) fn shown(&self) -> impl Iterator<Item = &Toast> {
    self.iter().take(Self::SHOWN)
  }

  fn step(&mut self, event: ToastEvent<Toast>) -> bool {
    self
      .0
      .step(event)
      .into_iter()
      .any(|effect| matches!(effect, ToastEffect::Closed(_)))
  }

  pub(crate) fn tick(&mut self, now: i64) -> bool {
    self.step(ToastEvent::Tick {
      now: Self::seconds(now),
    })
  }

  pub(crate) fn wait(&self, now: i64) -> Option<Duration> {
    self
      .0
      .next_due()
      .map(|due| Duration::from_secs_f64((due - Self::seconds(now)).max(0.0)))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn timers() {
    #[track_caller]
    fn case(pause: fn(&mut Toasts, bool, i64)) {
      let mut toasts = Toasts::default();

      toasts.push(
        Toast {
          actions: Vec::new(),
          key: "foo".into(),
          lifetime: Lifetime::BRIEF,
          line: None,
          status: Status::Failed,
          title: "bar".into(),
        },
        0,
      );

      pause(&mut toasts, true, 5_000);

      assert_eq!(toasts.wait(5_000), None);

      assert!(!toasts.tick(60_000));

      pause(&mut toasts, false, 60_000);

      assert_eq!(toasts.wait(60_000), Some(Duration::from_secs(3)));

      assert!(!toasts.tick(62_900));

      assert!(toasts.tick(63_000));

      assert_eq!(toasts.iter().next(), None);
    }

    case(|toasts, paused, now| toasts.focus(!paused, now));
    case(Toasts::hover);
  }
}
