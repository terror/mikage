use super::*;

pub(crate) struct Pane {
  closed: bool,
  id: PaneId,
  requested: bool,
  ring: Ring,
  size: Option<Size>,
  snapshot: Option<Snapshot>,
  snapshots: u64,
}

impl Pane {
  const CHUNK: usize = 1 << 16;

  pub(crate) fn advance(&mut self, cursor: &mut Cursor) -> Step {
    if self.closed {
      return Step::Message(ServerMessage::Closed { pane: self.id });
    }

    let seen = match *cursor {
      Cursor::Streaming(offset) => match self.ring.read(offset, Self::CHUNK) {
        Some(data) if data.is_empty() => return Step::Idle,
        Some(data) => {
          *cursor = Cursor::Streaming(offset + data.len() as u64);

          return Step::Message(ServerMessage::Output {
            data,
            offset,
            pane: self.id,
          });
        }
        None => 0,
      },
      Cursor::Waiting(seen) => seen,
    };

    if self.snapshots > seen
      && let Some(snapshot) = &self.snapshot
      && self.ring.read(snapshot.offset, 0).is_some()
    {
      *cursor = Cursor::Streaming(snapshot.offset);

      return Step::Message(ServerMessage::Snapshot {
        data: snapshot.data.clone(),
        offset: snapshot.offset,
        pane: self.id,
        size: snapshot.size,
      });
    }

    *cursor = Cursor::Waiting(self.snapshots);

    if self.requested {
      return Step::Idle;
    }

    self.requested = true;

    Step::Request
  }

  pub(crate) fn close(&mut self) {
    self.closed = true;
  }

  #[cfg(test)]
  pub(crate) fn closed(&self) -> bool {
    self.closed
  }

  #[cfg(test)]
  pub(crate) fn end(&self) -> u64 {
    self.ring.end()
  }

  pub(crate) fn new(id: PaneId, capacity: usize) -> Self {
    Self {
      closed: false,
      id,
      requested: false,
      ring: Ring::new(capacity),
      size: None,
      snapshot: None,
      snapshots: 0,
    }
  }

  pub(crate) fn output(&mut self, data: &[u8]) {
    self.ring.extend(data);
  }

  pub(crate) fn resize(&mut self, size: Size) {
    if self.size != Some(size) {
      self.ring.reset();
      self.size = Some(size);
    }
  }

  pub(crate) fn snapshot(&mut self, size: Size, data: Vec<u8>) {
    self.requested = false;
    self.ring.reset();
    self.size = Some(size);

    self.snapshot = Some(Snapshot {
      data,
      offset: self.ring.end(),
      size,
    });

    self.snapshots += 1;
  }

  pub(crate) fn wait(&self) -> Cursor {
    Cursor::Waiting(self.snapshots)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const ID: PaneId = PaneId(1);

  const SIZE: Size = Size {
    columns: 2,
    rows: 3,
  };

  fn output(offset: u64, data: &[u8]) -> Step {
    Step::Message(ServerMessage::Output {
      data: data.into(),
      offset,
      pane: ID,
    })
  }

  fn restored(offset: u64) -> Step {
    Step::Message(ServerMessage::Snapshot {
      data: b"foo".into(),
      offset,
      pane: ID,
      size: SIZE,
    })
  }

  #[test]
  fn closed_panes_are_reported() {
    let mut pane = Pane::new(ID, 4);

    let mut cursor = pane.wait();

    pane.close();

    assert_eq!(
      pane.advance(&mut cursor),
      Step::Message(ServerMessage::Closed { pane: ID }),
    );
  }

  #[test]
  fn lagging_cursors_wait_for_a_new_snapshot() {
    let mut pane = Pane::new(ID, 4);

    pane.snapshot(SIZE, b"foo".into());

    let mut cursor = Cursor::Streaming(1);

    pane.output(b"foobar");

    assert_eq!(pane.advance(&mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));
    assert_eq!(pane.advance(&mut cursor), Step::Idle);

    pane.snapshot(SIZE, b"foo".into());

    assert_eq!(pane.advance(&mut cursor), restored(8));
    assert_eq!(cursor, Cursor::Streaming(8));
  }

  #[test]
  fn output_is_chunked() {
    let mut pane = Pane::new(ID, Pane::CHUNK + 1);

    let mut cursor = Cursor::Streaming(0);

    let data = vec![b'a'; Pane::CHUNK + 1];

    pane.output(&data);

    assert_eq!(pane.advance(&mut cursor), output(0, &data[..Pane::CHUNK]));
    assert_eq!(pane.advance(&mut cursor), output(Pane::CHUNK as u64, b"a"));
    assert_eq!(pane.advance(&mut cursor), Step::Idle);
    assert_eq!(cursor, Cursor::Streaming(Pane::CHUNK as u64 + 1));
  }

  #[test]
  fn resizing_invalidates_cursors() {
    let mut pane = Pane::new(ID, 4);

    let mut cursor = pane.wait();

    pane.snapshot(SIZE, b"foo".into());

    assert_eq!(pane.advance(&mut cursor), restored(1));

    pane.resize(SIZE);

    assert_eq!(pane.advance(&mut cursor), Step::Idle);

    pane.resize(Size {
      columns: 3,
      rows: 3,
    });

    assert_eq!(pane.advance(&mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));

    pane.resize(Size {
      columns: 3,
      rows: 3,
    });

    pane.snapshot(SIZE, b"foo".into());

    assert_eq!(pane.advance(&mut cursor), restored(3));
  }

  #[test]
  fn snapshots_from_before_the_wait_are_not_reused() {
    let mut pane = Pane::new(ID, 4);

    pane.snapshot(SIZE, b"foo".into());

    let mut cursor = pane.wait();

    assert_eq!(pane.advance(&mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));
  }

  #[test]
  fn snapshots_restart_streaming_cursors() {
    let mut pane = Pane::new(ID, 4);

    let mut cursor = pane.wait();

    pane.snapshot(SIZE, b"foo".into());

    assert_eq!(pane.advance(&mut cursor), restored(1));

    pane.output(b"bar");

    assert_eq!(pane.advance(&mut cursor), output(1, b"bar"));

    pane.snapshot(SIZE, b"foo".into());

    assert_eq!(pane.advance(&mut cursor), restored(5));
    assert_eq!(pane.advance(&mut cursor), Step::Idle);

    let mut cursor = Cursor::Streaming(9);

    assert_eq!(pane.advance(&mut cursor), restored(5));
  }

  #[test]
  fn snapshots_that_fell_out_of_the_ring_are_not_used() {
    let mut pane = Pane::new(ID, 4);

    let mut cursor = pane.wait();

    pane.snapshot(SIZE, b"foo".into());

    pane.output(b"foobar");

    assert_eq!(pane.advance(&mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));
  }

  #[test]
  fn waiting_cursors_resume_from_the_snapshot() {
    let mut pane = Pane::new(ID, 4);

    pane.output(b"foo");

    let mut cursor = pane.wait();

    assert_eq!(pane.advance(&mut cursor), Step::Request);
    assert_eq!(pane.advance(&mut cursor), Step::Idle);
    assert_eq!(cursor, Cursor::Waiting(0));

    pane.snapshot(SIZE, b"foo".into());

    pane.output(b"bar");

    assert_eq!(pane.advance(&mut cursor), restored(4));
    assert_eq!(pane.advance(&mut cursor), output(4, b"bar"));
    assert_eq!(pane.advance(&mut cursor), Step::Idle);
  }
}
