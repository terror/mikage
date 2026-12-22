use super::*;

static OBSERVER: OnceLock<fn(&str)> = OnceLock::new();

pub(crate) fn notify(action: impl FnOnce() -> String) {
  if let Some(observer) = OBSERVER.get() {
    observer(&action());
  }
}

pub fn observe(observer: fn(&str)) {
  OBSERVER.set(observer).ok();
}
