use super::*;

pub(crate) struct Rehearsal {
  pub(crate) playing: bool,
  pub(crate) updates: Option<Updates>,
}

impl Updater for Rehearsal {
  fn cancel(&mut self) {
    self.updates = None;
  }

  fn download(&mut self, version: Version) {
    self.playing = true;

    self.updates = Some(Updates::Downloading {
      percent: Some(0),
      version,
    });
  }

  fn leaving(&mut self) -> bool {
    false
  }

  fn poll(&mut self) -> Option<Updates> {
    if self.playing
      && let Some(Updates::Downloading { percent, version }) = self.updates
    {
      let percent = percent.unwrap_or_default() + 1;

      self.updates = Some(if percent < 100 {
        Updates::Downloading {
          percent: Some(percent),
          version,
        }
      } else {
        Updates::Ready(version)
      });
    }

    self.updates.clone()
  }

  fn quit(&mut self) {}

  fn restart(&mut self) {
    if let Some(Updates::Ready(version)) = self.updates {
      self.updates = Some(Updates::Restarting(version));
    }
  }
}
