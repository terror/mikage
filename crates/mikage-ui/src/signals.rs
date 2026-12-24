use super::*;

pub(crate) struct Signals {
  pub(crate) alerts: Vec<Alert>,
  badge: u32,
  pub(crate) chimes: Vec<Sound>,
  sounds: HashMap<Sound, Player>,
  title: String,
}

impl Default for Signals {
  fn default() -> Self {
    Self {
      alerts: Vec::new(),
      badge: 0,
      chimes: Vec::new(),
      sounds: HashMap::new(),
      title: State::NAME.into(),
    }
  }
}

impl Signals {
  pub(crate) fn alert(
    &mut self,
    alert: Alert,
    mode: NotificationMode,
    window: WindowFocus,
  ) {
    if mode.sounds() {
      self.chimes.push(alert.sound);
    }

    if mode.notifies() && window == WindowFocus::Blurred {
      self.alerts.push(alert);
    }
  }

  pub(crate) fn send(&mut self, badge: u32, title: String, tx: &mut Tx) {
    for alert in self.alerts.drain(..) {
      alert.post();
    }

    for sound in self.chimes.drain(..) {
      if cfg!(not(target_arch = "wasm32")) {
        self
          .sounds
          .entry(sound)
          .or_insert_with(|| sound.player())
          .play();
      }
    }

    if badge != self.badge {
      self.badge = badge;
      rune::taskbar::set_badge((badge > 0).then_some(AppBadge::Count(badge)))
        .ok();
    }

    if title != self.title {
      tx.set_title(title.clone());
      self.title = title;
    }
  }
}
