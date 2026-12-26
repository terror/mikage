use super::*;

pub(crate) struct Drawer {
  pub(crate) active: u32,
  pub(crate) cell: f32,
  pub(crate) groups: Vec<Group>,
  pub(crate) height: f32,
  next: u32,
  pub(crate) visibility: Visibility,
}

impl Default for Drawer {
  fn default() -> Self {
    Self {
      active: 0,
      cell: Terminal::CELL_WIDTH,
      groups: Vec::new(),
      height: Self::HEIGHT,
      next: 1,
      visibility: Visibility::Hidden,
    }
  }
}

impl Drawer {
  pub(crate) const HEIGHT: f32 = 280.0;

  pub(crate) const MAX_SPLIT: usize = 4;

  pub(crate) const MIN_HEIGHT: f32 = 180.0;

  pub(crate) fn activate(&mut self, id: u32) {
    if self.terminal(id).is_some() {
      self.active = id;
    }
  }

  pub(crate) fn add(&mut self, terminal: Terminal) {
    self.active = terminal.id;

    self.groups.push(Group {
      split: Split::SideBySide,
      terminals: vec![terminal],
    });

    self.visibility = Visibility::Shown;
  }

  pub(crate) fn close(&mut self, id: u32) {
    let ids = self.ids();

    let Some(position) = ids.iter().position(|other| *other == id) else {
      return;
    };

    for group in &mut self.groups {
      group.terminals.retain(|terminal| terminal.id != id);
    }

    self.groups.retain(|group| !group.terminals.is_empty());

    if self.active == id {
      let ids = self.ids();

      self.active = ids
        .get(position.min(ids.len().saturating_sub(1)))
        .copied()
        .unwrap_or_default();
    }

    if self.groups.is_empty() {
      self.visibility = Visibility::Hidden;
    }
  }

  pub(crate) fn count(&self) -> usize {
    self.groups.iter().map(|group| group.terminals.len()).sum()
  }

  pub(crate) fn group(&self) -> Option<&Group> {
    self.groups.iter().find(|group| {
      group
        .terminals
        .iter()
        .any(|terminal| terminal.id == self.active)
    })
  }

  pub(crate) fn ids(&self) -> Vec<u32> {
    self
      .groups
      .iter()
      .flat_map(|group| group.terminals.iter().map(|terminal| terminal.id))
      .collect()
  }

  pub(crate) fn jobs(&self) -> usize {
    self
      .groups
      .iter()
      .flat_map(|group| &group.terminals)
      .filter(|terminal| terminal.busy())
      .count()
  }

  pub(crate) fn measure(&mut self, cell: f32) {
    self.cell = cell;

    for terminal in self
      .groups
      .iter_mut()
      .flat_map(|group| group.terminals.iter_mut())
    {
      terminal.refit(cell);
    }
  }

  pub(crate) fn next_id(&mut self) -> u32 {
    let id = self.next;
    self.next += 1;
    id
  }

  pub(crate) fn pump(&mut self) -> bool {
    let mut changed = false;

    for terminal in self
      .groups
      .iter_mut()
      .flat_map(|group| group.terminals.iter_mut())
    {
      changed |= terminal.pump();
    }

    let exited = self
      .groups
      .iter()
      .flat_map(|group| group.terminals.iter())
      .filter(|terminal| terminal.exited())
      .map(|terminal| terminal.id)
      .collect::<Vec<u32>>();

    for id in exited {
      self.close(id);
      changed = true;
    }

    changed
  }

  pub(crate) fn split(&mut self, terminal: Terminal, split: Split) {
    let active = self.active;

    let Some(group) = self.groups.iter_mut().find(|group| {
      group.terminals.iter().any(|terminal| terminal.id == active)
    }) else {
      self.add(terminal);
      return;
    };

    group.split = split;

    let index = group
      .terminals
      .iter()
      .position(|terminal| terminal.id == active)
      .map_or(group.terminals.len(), |index| index + 1);

    self.active = terminal.id;

    group.terminals.insert(index, terminal);

    self.visibility = Visibility::Shown;
  }

  pub(crate) fn splittable(&self) -> bool {
    self
      .group()
      .is_none_or(|group| group.terminals.len() < Self::MAX_SPLIT)
  }

  pub(crate) fn terminal(&self, id: u32) -> Option<&Terminal> {
    self
      .groups
      .iter()
      .flat_map(|group| group.terminals.iter())
      .find(|terminal| terminal.id == id)
  }

  pub(crate) fn terminal_mut(&mut self, id: u32) -> Option<&mut Terminal> {
    self
      .groups
      .iter_mut()
      .flat_map(|group| group.terminals.iter_mut())
      .find(|terminal| terminal.id == id)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn drawer(ids: &[u32]) -> Drawer {
    let mut drawer = Drawer::default();

    for id in ids {
      drawer.split(Terminal::canned(*id, ""), Split::SideBySide);
    }

    drawer
  }

  #[test]
  fn close() {
    let mut drawer = drawer(&[1, 2]);

    drawer.add(Terminal::canned(3, ""));

    drawer.close(2);

    assert_eq!((drawer.ids(), drawer.active), (vec![1, 3], 3));

    drawer.activate(1);

    drawer.close(1);

    assert_eq!((drawer.ids(), drawer.active), (vec![3], 3));

    drawer.close(3);

    assert_eq!(
      (drawer.ids(), drawer.active, drawer.visibility),
      (Vec::new(), 0, Visibility::Hidden),
    );
  }

  #[test]
  fn split() {
    let mut drawer = drawer(&[1, 2]);

    drawer.activate(1);

    drawer.split(Terminal::canned(3, ""), Split::Stacked);

    assert_eq!(
      (drawer.ids(), drawer.active, drawer.group().unwrap().label()),
      (vec![1, 3, 2], 3, "Stacked"),
    );

    assert!(drawer.splittable());

    drawer.split(Terminal::canned(4, ""), Split::SideBySide);

    assert!(!drawer.splittable());

    drawer.close(4);

    drawer.close(3);

    drawer.close(2);

    assert_eq!(drawer.group().unwrap().label(), "Single");
  }
}
