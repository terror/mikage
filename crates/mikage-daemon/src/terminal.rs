use super::*;

pub(crate) struct Terminal<L: Link> {
  pub(crate) link: Option<L>,
  parser: vt100::Parser,
  pub(crate) stream: Vec<u8>,
  pub(crate) viewer: Viewer<L::Stream>,
}

impl<L: Link> Terminal<L> {
  pub(crate) const PANE: PaneId = PaneId(0);

  pub(crate) async fn connect(daemon: &Arc<Daemon>) -> Self {
    let (link, stream) = L::open(daemon).await;

    let mut viewer = Viewer::connect(stream).await.unwrap();

    viewer.watch(Self::PANE).await.unwrap();

    Self {
      link: Some(link),
      parser: vt100::Parser::default(),
      stream: Vec::new(),
      viewer,
    }
  }

  pub(crate) async fn disconnect(&mut self) {
    if let Some(link) = self.link.take() {
      link.cut().await;
    }
  }

  pub(crate) async fn drain(&mut self) {
    while let Ok(message) =
      timeout(Duration::from_millis(5), self.viewer.next()).await
    {
      match message.unwrap().unwrap() {
        ServerMessage::Closed { .. } => panic!("pane closed"),
        ServerMessage::Output { data, .. } => {
          self.parser.process(&data);
          self.stream.extend(data);
        }
        ServerMessage::Snapshot { data, size, .. } => {
          self.parser = vt100::Parser::new(
            NonZeroU16::new(size.rows).unwrap(),
            NonZeroU16::new(size.columns).unwrap(),
            0,
          );
          self.parser.process(&data);
          self.stream.clear();
        }
      }
    }
  }

  pub(crate) async fn reconnect(&mut self, daemon: &Arc<Daemon>) {
    self.disconnect().await;

    let (link, stream) = L::open(daemon).await;

    self.viewer.reconnect(stream).await.unwrap();

    self.link = Some(link);
  }

  pub(crate) fn screen(&self) -> Screen {
    self.parser.screen().into()
  }
}
