use super::*;

pub(crate) struct Pane {
  closed: bool,
  requested: bool,
  ring: Ring,
  snapshot: Option<(u64, Snapshot)>,
  snapshots: u64,
}

impl Pane {
  pub(crate) fn advance(&mut self, id: PaneId, cursor: &mut Cursor) -> Step {
    if self.closed {
      return Step::Message(ServerMessage::Closed { pane: id });
    }

    let seen = match *cursor {
      Cursor::Streaming(offset) => match self.ring.read(offset, CHUNK) {
        Some(data) if data.is_empty() => return Step::Idle,
        Some(data) => {
          *cursor = Cursor::Streaming(offset + data.len() as u64);

          return Step::Message(ServerMessage::Output {
            data,
            offset,
            pane: id,
          });
        }
        None => self.snapshots,
      },
      Cursor::Waiting(seen) => seen,
    };

    if self.snapshots > seen
      && let Some((offset, snapshot)) = &self.snapshot
      && self.ring.read(*offset, 0).is_some()
    {
      *cursor = Cursor::Streaming(*offset);

      return Step::Message(ServerMessage::Snapshot {
        data: snapshot.data.clone(),
        offset: *offset,
        pane: id,
        size: Size {
          columns: snapshot.columns,
          rows: snapshot.rows,
        },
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
  pub(crate) fn end(&self) -> u64 {
    self.ring.end()
  }

  pub(crate) fn new(capacity: usize) -> Self {
    Self {
      closed: false,
      requested: false,
      ring: Ring::new(capacity),
      snapshot: None,
      snapshots: 0,
    }
  }

  pub(crate) fn output(&mut self, data: &[u8]) {
    self.ring.extend(data);
  }

  pub(crate) fn snapshot(&mut self, snapshot: Snapshot) {
    self.requested = false;
    self.snapshot = Some((self.ring.end(), snapshot));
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
      size: Size {
        columns: 2,
        rows: 3,
      },
    })
  }

  fn snapshot() -> Snapshot {
    Snapshot {
      columns: 2,
      data: b"foo".into(),
      pane: ID,
      rows: 3,
    }
  }

  #[test]
  fn closed_panes_are_reported() {
    let mut pane = Pane::new(4);

    let mut cursor = pane.wait();

    pane.close();

    assert_eq!(
      pane.advance(ID, &mut cursor),
      Step::Message(ServerMessage::Closed { pane: ID }),
    );
  }

  #[test]
  fn lagging_cursors_wait_for_a_new_snapshot() {
    let mut pane = Pane::new(4);

    pane.snapshot(snapshot());

    let mut cursor = Cursor::Streaming(0);

    pane.output(b"foobar");

    assert_eq!(pane.advance(ID, &mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));
    assert_eq!(pane.advance(ID, &mut cursor), Step::Idle);

    pane.snapshot(snapshot());

    assert_eq!(pane.advance(ID, &mut cursor), restored(6));
    assert_eq!(cursor, Cursor::Streaming(6));
  }

  #[test]
  fn output_is_chunked() {
    let mut pane = Pane::new(CHUNK + 1);

    let mut cursor = Cursor::Streaming(0);

    let data = vec![b'a'; CHUNK + 1];

    pane.output(&data);

    assert_eq!(pane.advance(ID, &mut cursor), output(0, &data[..CHUNK]));
    assert_eq!(pane.advance(ID, &mut cursor), output(CHUNK as u64, b"a"));
    assert_eq!(pane.advance(ID, &mut cursor), Step::Idle);
    assert_eq!(cursor, Cursor::Streaming(CHUNK as u64 + 1));
  }

  #[test]
  fn snapshots_from_before_the_wait_are_not_reused() {
    let mut pane = Pane::new(4);

    pane.snapshot(snapshot());

    let mut cursor = pane.wait();

    assert_eq!(pane.advance(ID, &mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));
  }

  #[test]
  fn snapshots_that_fell_out_of_the_ring_are_not_used() {
    let mut pane = Pane::new(4);

    let mut cursor = pane.wait();

    pane.snapshot(snapshot());

    pane.output(b"foobar");

    assert_eq!(pane.advance(ID, &mut cursor), Step::Request);
    assert_eq!(cursor, Cursor::Waiting(1));
  }

  #[test]
  fn waiting_cursors_resume_from_the_snapshot() {
    let mut pane = Pane::new(4);

    pane.output(b"foo");

    let mut cursor = pane.wait();

    assert_eq!(pane.advance(ID, &mut cursor), Step::Request);
    assert_eq!(pane.advance(ID, &mut cursor), Step::Idle);
    assert_eq!(cursor, Cursor::Waiting(0));

    pane.snapshot(snapshot());

    pane.output(b"bar");

    assert_eq!(pane.advance(ID, &mut cursor), restored(3));
    assert_eq!(pane.advance(ID, &mut cursor), output(3, b"bar"));
    assert_eq!(pane.advance(ID, &mut cursor), Step::Idle);
  }
}
