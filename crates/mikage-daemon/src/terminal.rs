use super::*;

pub(crate) struct Terminal {
  parser: vt100::Parser,
  pub(crate) stream: Vec<u8>,
  pub(crate) viewer: Viewer<DuplexStream>,
}

impl Terminal {
  pub(crate) const PANE: PaneId = PaneId(0);

  pub(crate) async fn connect(stream: DuplexStream) -> Self {
    let mut viewer = Viewer::connect(stream).await.unwrap();

    viewer.watch(Self::PANE).await.unwrap();

    Self {
      parser: vt100::Parser::default(),
      stream: Vec::new(),
      viewer,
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

  pub(crate) fn screen(&self) -> Screen {
    self.parser.screen().into()
  }
}
