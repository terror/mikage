use super::*;

pub(crate) struct State {
  pub(crate) capacity: usize,
  pub(crate) claims: BTreeMap<WindowId, Vec<(u64, Size)>>,
  pub(crate) closed: bool,
  pub(crate) panes: HashMap<PaneId, Pane>,
}

impl State {
  pub(crate) fn claim(
    &mut self,
    connection: u64,
    window: WindowId,
    size: Option<Size>,
  ) -> Option<Size> {
    let claims = self.claims.entry(window).or_default();

    claims.retain(|&(owner, _)| owner != connection);

    claims.extend(size.map(|size| (connection, size)));

    let size = claims.last().map(|&(_, size)| size);

    if size.is_none() {
      self.claims.remove(&window);
    }

    size
  }

  pub(crate) fn disconnect(
    &mut self,
    connection: u64,
  ) -> Vec<(WindowId, Option<Size>)> {
    self
      .claims
      .iter()
      .filter(|(_, claims)| {
        claims.iter().any(|&(owner, _)| owner == connection)
      })
      .map(|(&window, _)| window)
      .collect::<Vec<WindowId>>()
      .into_iter()
      .map(|window| (window, self.claim(connection, window, None)))
      .collect()
  }

  pub(crate) fn pane(&mut self, id: PaneId) -> &mut Pane {
    self
      .panes
      .entry(id)
      .or_insert_with(|| Pane::new(self.capacity))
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

  fn state() -> State {
    State {
      capacity: 0,
      claims: BTreeMap::new(),
      closed: false,
      panes: HashMap::new(),
    }
  }

  #[test]
  fn disconnecting_releases_every_claim() {
    let mut state = state();

    state.claim(1, WindowId(1), Some(FOO));
    state.claim(1, WindowId(2), Some(FOO));
    state.claim(2, WindowId(2), Some(BAR));
    state.claim(2, WindowId(3), Some(BAR));

    assert_eq!(
      state.disconnect(2),
      [(WindowId(2), Some(FOO)), (WindowId(3), None)],
    );

    assert_eq!(state.disconnect(2), []);

    assert_eq!(
      state.disconnect(1),
      [(WindowId(1), None), (WindowId(2), None)],
    );

    assert!(state.claims.is_empty());
  }

  #[test]
  fn the_latest_claim_wins() {
    let mut state = state();

    assert_eq!(state.claim(1, WindowId(1), None), None);
    assert_eq!(state.claim(1, WindowId(1), Some(FOO)), Some(FOO));
    assert_eq!(state.claim(2, WindowId(1), Some(BAR)), Some(BAR));
    assert_eq!(state.claim(1, WindowId(1), Some(FOO)), Some(FOO));
    assert_eq!(state.claim(1, WindowId(1), None), Some(BAR));
    assert_eq!(state.claim(2, WindowId(1), None), None);

    assert!(state.claims.is_empty());
  }
}
