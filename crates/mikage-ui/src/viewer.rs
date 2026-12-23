use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Viewer {
  pub(crate) index: usize,
  pub(crate) items: Vec<Attachment>,
  pub(crate) player: Option<Player>,
}

impl Viewer {
  pub(crate) fn item(&self) -> &Attachment {
    &self.items[self.index]
  }

  fn load(&mut self, waker: Option<&Waker>) {
    self.stop();

    let item = self.item();

    self.player = item.video().then(|| {
      let player = Player::file(item.path().as_std_path());

      if let Some(waker) = waker {
        player.set_waker(waker.clone());
      }

      player.play();

      player
    });
  }

  pub(crate) fn new(
    items: Vec<Attachment>,
    index: usize,
    waker: Option<&Waker>,
  ) -> Self {
    let mut viewer = Self {
      index,
      items,
      player: None,
    };

    viewer.load(waker);

    viewer
  }

  pub(crate) fn step(&mut self, forward: bool, waker: Option<&Waker>) {
    let len = self.items.len();

    if len == 1 {
      return;
    }

    let offset = if forward { 1 } else { len - 1 };

    self.index = (self.index + offset) % len;

    self.load(waker);
  }

  pub(crate) fn stop(&mut self) {
    if let Some(player) = self.player.take() {
      player.pause();
    }
  }

  pub(crate) fn toggle(&self) {
    let Some(player) = &self.player else {
      return;
    };

    if player.is_playing() {
      player.pause();
    } else {
      player.play();
    }
  }
}

impl PartialEq for Viewer {
  fn eq(&self, other: &Self) -> bool {
    self.index == other.index && self.items == other.items
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn step() {
    #[track_caller]
    fn case(viewer: &Viewer, index: usize, playing: Option<bool>) {
      assert_eq!(
        (viewer.index, viewer.player.as_ref().map(Player::is_playing),),
        (index, playing),
      );
    }

    let items = ["/foo.png", "/bar.mp4"]
      .map(|path| path.parse::<Attachment>().unwrap())
      .to_vec();

    let mut viewer = Viewer::new(items.clone(), 0, None);

    case(&viewer, 0, None);

    viewer.step(false, None);

    case(&viewer, 1, Some(true));

    viewer.toggle();

    case(&viewer, 1, Some(false));

    viewer.toggle();

    case(&viewer, 1, Some(true));

    let player = viewer.player.clone().unwrap();

    viewer.step(true, None);

    case(&viewer, 0, None);

    assert!(!player.is_playing());

    let mut viewer = Viewer::new(items[1..].to_vec(), 0, None);

    let player = viewer.player.clone().unwrap();

    viewer.step(true, None);

    case(&viewer, 0, Some(true));

    assert!(player.is_playing());
  }
}
