use super::*;

pub struct Viewer<S> {
  instance: u64,
  offsets: BTreeMap<PaneId, Option<u64>>,
  reader: FrameReader<ReadHalf<S>>,
  writer: FrameWriter<WriteHalf<S>>,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Viewer<S> {
  fn accept(
    &mut self,
    message: ServerMessage,
  ) -> Result<Option<ServerMessage>> {
    match message {
      ServerMessage::Closed { pane } => {
        Ok(self.offsets.remove(&pane).map(|_| message))
      }
      ServerMessage::Hello { .. } => error::Handshake.fail(),
      ServerMessage::Output { data, offset, pane } => {
        let Some(Some(expected)) = self.offsets.get_mut(&pane) else {
          return Ok(None);
        };

        ensure!(
          offset <= *expected,
          error::Offset {
            expected: *expected,
            pane,
            received: offset,
          },
        );

        let Some(data) = usize::try_from(*expected - offset)
          .ok()
          .and_then(|skip| data.get(skip..))
          .filter(|data| !data.is_empty())
        else {
          return Ok(None);
        };

        let message = ServerMessage::Output {
          data: data.into(),
          offset: *expected,
          pane,
        };

        *expected += data.len() as u64;

        Ok(Some(message))
      }
      ServerMessage::Snapshot { offset, pane, .. } => {
        let Some(have) = self.offsets.get_mut(&pane) else {
          return Ok(None);
        };

        *have = Some(offset);

        Ok(Some(message))
      }
    }
  }

  pub async fn connect(stream: S) -> Result<Self> {
    let (reader, writer) = split(stream);

    let mut reader = FrameReader::new(reader);
    let mut writer = FrameWriter::new(writer);

    let instance = Self::handshake(&mut reader, &mut writer).await?;

    Ok(Self {
      instance,
      offsets: BTreeMap::new(),
      reader,
      writer,
    })
  }

  async fn handshake(
    reader: &mut FrameReader<ReadHalf<S>>,
    writer: &mut FrameWriter<WriteHalf<S>>,
  ) -> Result<u64> {
    writer
      .send(&ClientMessage::Hello { version: VERSION })
      .await?;

    let ServerMessage::Hello { instance, version } =
      reader.receive().await?.context(error::Closed)?
    else {
      return error::Handshake.fail();
    };

    ensure!(
      version == VERSION,
      error::Version {
        ours: VERSION,
        theirs: version,
      },
    );

    Ok(instance)
  }

  pub async fn next(&mut self) -> Result<Option<ServerMessage>> {
    while let Some(message) = self.reader.receive().await? {
      if let Some(message) = self.accept(message)? {
        return Ok(Some(message));
      }
    }

    Ok(None)
  }

  pub async fn reconnect(&mut self, stream: S) -> Result {
    let (reader, writer) = split(stream);

    let mut reader = FrameReader::new(reader);
    let mut writer = FrameWriter::new(writer);

    let instance = Self::handshake(&mut reader, &mut writer).await?;

    if instance != self.instance {
      for offset in self.offsets.values_mut() {
        *offset = None;
      }
    }

    self.instance = instance;
    self.reader = reader;
    self.writer = writer;

    for (&pane, &have) in &self.offsets {
      self
        .writer
        .send(&ClientMessage::Watch { have, pane })
        .await?;
    }

    Ok(())
  }

  pub async fn unwatch(&mut self, pane: PaneId) -> Result {
    self.offsets.remove(&pane);

    self.writer.send(&ClientMessage::Unwatch { pane }).await
  }

  pub async fn watch(&mut self, pane: PaneId) -> Result {
    let have = *self.offsets.entry(pane).or_default();

    self.writer.send(&ClientMessage::Watch { have, pane }).await
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const PANE: PaneId = PaneId(1);

  struct Peer {
    reader: FrameReader<ReadHalf<DuplexStream>>,
    writer: FrameWriter<WriteHalf<DuplexStream>>,
  }

  impl Peer {
    async fn connect(instance: u64) -> (Viewer<DuplexStream>, Self) {
      let (client, server) = duplex(1024);

      let (viewer, peer) = within(async {
        tokio::join!(Viewer::connect(client), Self::greet(server, instance))
      })
      .await;

      (viewer.unwrap(), peer)
    }

    async fn expect(&mut self, expected: ClientMessage) {
      assert_eq!(within(self.reader.receive()).await.unwrap(), Some(expected),);
    }

    async fn greet(stream: DuplexStream, instance: u64) -> Self {
      let (reader, writer) = split(stream);

      let mut peer = Self {
        reader: FrameReader::new(reader),
        writer: FrameWriter::new(writer),
      };

      peer.expect(ClientMessage::Hello { version: VERSION }).await;

      peer
        .send(ServerMessage::Hello {
          instance,
          version: VERSION,
        })
        .await;

      peer
    }

    async fn send(&mut self, message: ServerMessage) {
      self.writer.send(&message).await.unwrap();
    }
  }

  async fn next(
    viewer: &mut Viewer<DuplexStream>,
  ) -> Result<Option<ServerMessage>> {
    within(viewer.next()).await
  }

  fn output(offset: u64, data: &[u8]) -> ServerMessage {
    ServerMessage::Output {
      data: data.into(),
      offset,
      pane: PANE,
    }
  }

  fn snapshot(offset: u64) -> ServerMessage {
    ServerMessage::Snapshot {
      data: b"foo".into(),
      offset,
      pane: PANE,
      size: Size {
        columns: 2,
        rows: 3,
      },
    }
  }

  async fn watching(offset: u64) -> (Viewer<DuplexStream>, Peer) {
    let (mut viewer, mut peer) = Peer::connect(1).await;

    viewer.watch(PANE).await.unwrap();

    peer
      .expect(ClientMessage::Watch {
        have: None,
        pane: PANE,
      })
      .await;

    peer.send(snapshot(offset)).await;

    assert_eq!(next(&mut viewer).await.unwrap(), Some(snapshot(offset)));

    (viewer, peer)
  }

  #[tokio::test]
  async fn closed_panes_are_forgotten() {
    let (mut viewer, mut peer) = watching(3).await;

    peer.send(ServerMessage::Closed { pane: PANE }).await;
    peer.send(ServerMessage::Closed { pane: PANE }).await;
    peer.send(output(3, b"bar")).await;

    drop(peer);

    assert_eq!(
      next(&mut viewer).await.unwrap(),
      Some(ServerMessage::Closed { pane: PANE }),
    );

    assert_eq!(next(&mut viewer).await.unwrap(), None);
  }

  #[tokio::test]
  async fn handshake_errors() {
    async fn case(reply: Option<ServerMessage>, expected: &str) {
      let (client, server) = duplex(1024);

      let (viewer, ()) = tokio::join!(within(Viewer::connect(client)), async {
        let (reader, writer) = split(server);

        assert_eq!(
          within(FrameReader::new(reader).receive()).await.unwrap(),
          Some(ClientMessage::Hello { version: VERSION }),
        );

        if let Some(reply) = reply {
          FrameWriter::new(writer).send(&reply).await.unwrap();
        }
      });

      assert_eq!(viewer.err().unwrap().to_string(), expected);
    }

    case(None, "connection closed").await;

    case(
      Some(ServerMessage::Closed { pane: PANE }),
      "peer violated the handshake",
    )
    .await;

    case(
      Some(ServerMessage::Hello {
        instance: 1,
        version: VERSION + 1,
      }),
      "protocol version mismatch: ours is 1 but theirs is 2",
    )
    .await;
  }

  #[tokio::test]
  async fn output_is_deduplicated_by_offset() {
    let (mut viewer, mut peer) = watching(3).await;

    peer.send(output(3, b"bar")).await;
    peer.send(output(3, b"bar")).await;
    peer.send(output(4, b"arbaz")).await;
    peer.send(output(9, b"")).await;
    peer.send(output(10, b"foo")).await;

    assert_eq!(next(&mut viewer).await.unwrap(), Some(output(3, b"bar")));
    assert_eq!(next(&mut viewer).await.unwrap(), Some(output(6, b"baz")));

    assert_eq!(
      next(&mut viewer).await.unwrap_err().to_string(),
      "output for pane %1 starts at offset 10 but offset 9 was expected",
    );
  }

  #[tokio::test]
  async fn output_without_a_snapshot_is_ignored() {
    let (mut viewer, mut peer) = Peer::connect(1).await;

    viewer.watch(PANE).await.unwrap();

    peer.send(output(0, b"bar")).await;
    peer.send(snapshot(3)).await;

    assert_eq!(next(&mut viewer).await.unwrap(), Some(snapshot(3)));
  }

  #[tokio::test]
  async fn reconnecting_resumes_from_the_offset() {
    let (mut viewer, mut peer) = watching(3).await;

    peer.send(output(3, b"bar")).await;

    assert_eq!(next(&mut viewer).await.unwrap(), Some(output(3, b"bar")));

    let (client, server) = duplex(1024);

    let (result, mut peer) =
      tokio::join!(within(viewer.reconnect(client)), Peer::greet(server, 1));

    result.unwrap();

    peer
      .expect(ClientMessage::Watch {
        have: Some(6),
        pane: PANE,
      })
      .await;

    let (client, server) = duplex(1024);

    let (result, mut peer) =
      tokio::join!(within(viewer.reconnect(client)), Peer::greet(server, 2));

    result.unwrap();

    peer
      .expect(ClientMessage::Watch {
        have: None,
        pane: PANE,
      })
      .await;
  }

  #[tokio::test]
  async fn unexpected_hellos_are_rejected() {
    let (mut viewer, mut peer) = Peer::connect(1).await;

    peer
      .send(ServerMessage::Hello {
        instance: 1,
        version: VERSION,
      })
      .await;

    assert_eq!(
      next(&mut viewer).await.unwrap_err().to_string(),
      "peer violated the handshake",
    );
  }

  #[tokio::test]
  async fn unwatched_panes_are_ignored() {
    let (mut viewer, mut peer) = watching(3).await;

    viewer.unwatch(PANE).await.unwrap();

    peer.expect(ClientMessage::Unwatch { pane: PANE }).await;

    peer.send(output(3, b"bar")).await;
    peer.send(snapshot(6)).await;

    drop(peer);

    assert_eq!(next(&mut viewer).await.unwrap(), None);
  }
}
