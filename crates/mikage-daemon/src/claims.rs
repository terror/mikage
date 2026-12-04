use super::*;

#[derive(Default)]
pub(crate) struct Claims(Vec<Claim>);

impl Claims {
  pub(crate) fn claim(&mut self, claim: Claim) {
    self.release(claim.connection, claim.window);
    self.0.push(claim);
  }

  pub(crate) fn disconnect(
    &mut self,
    connection: ConnectionId,
  ) -> BTreeSet<WindowId> {
    self
      .0
      .extract_if(.., |claim| claim.connection == connection)
      .map(|claim| claim.window)
      .collect()
  }

  pub(crate) fn release(&mut self, connection: ConnectionId, window: WindowId) {
    self
      .0
      .retain(|claim| claim.connection != connection || claim.window != window);
  }

  pub(crate) fn size(&self, window: WindowId) -> Option<Size> {
    self
      .0
      .iter()
      .rfind(|claim| claim.window == window)
      .map(|claim| claim.size)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const BAR: Size = Size {
    columns: 3,
    rows: 4,
  };

  const FOO: Size = Size {
    columns: 1,
    rows: 2,
  };

  fn claim(connection: u64, window: u32, size: Size) -> Claim {
    Claim {
      connection: ConnectionId(connection),
      size,
      window: WindowId(window),
    }
  }

  #[test]
  fn disconnecting_releases_every_claim() {
    let mut claims = Claims::default();

    claims.claim(claim(1, 1, FOO));
    claims.claim(claim(1, 2, FOO));
    claims.claim(claim(2, 2, BAR));
    claims.claim(claim(2, 3, BAR));

    assert_eq!(
      claims.disconnect(ConnectionId(2)),
      [WindowId(2), WindowId(3)].into(),
    );

    assert_eq!(claims.size(WindowId(1)), Some(FOO));
    assert_eq!(claims.size(WindowId(2)), Some(FOO));
    assert_eq!(claims.size(WindowId(3)), None);

    assert_eq!(claims.disconnect(ConnectionId(2)), BTreeSet::new());
  }

  #[test]
  fn the_latest_claim_wins() {
    let mut claims = Claims::default();

    assert_eq!(claims.size(WindowId(1)), None);

    claims.claim(claim(1, 1, FOO));

    assert_eq!(claims.size(WindowId(1)), Some(FOO));

    claims.claim(claim(2, 1, BAR));

    assert_eq!(claims.size(WindowId(1)), Some(BAR));

    claims.claim(claim(1, 1, FOO));

    assert_eq!(claims.0, [claim(2, 1, BAR), claim(1, 1, FOO)]);

    claims.release(ConnectionId(1), WindowId(2));
    claims.release(ConnectionId(3), WindowId(1));

    assert_eq!(claims.size(WindowId(1)), Some(FOO));

    claims.release(ConnectionId(1), WindowId(1));

    assert_eq!(claims.size(WindowId(1)), Some(BAR));

    claims.release(ConnectionId(2), WindowId(1));

    assert_eq!(claims.size(WindowId(1)), None);
  }
}
