use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Batch {
  span: Option<(ThreadId, ThreadId)>,
  threads: BTreeSet<ThreadId>,
}

impl Batch {
  pub(crate) fn clear(&mut self) -> bool {
    !mem::take(self).threads.is_empty()
  }

  pub(crate) fn contains(&self, thread: ThreadId) -> bool {
    self.threads.contains(&thread)
  }

  pub(crate) fn extend(
    &mut self,
    to: ThreadId,
    order: &[ThreadId],
    from: Option<ThreadId>,
  ) {
    let span = if self.threads.is_empty() {
      from.map(|from| (from, from))
    } else {
      self.span
    };

    let range = |from: ThreadId, to: ThreadId| {
      let from = order.iter().position(|thread| *thread == from)?;

      let to = order.iter().position(|thread| *thread == to)?;

      Some(&order[from.min(to)..=from.max(to)])
    };

    let Some((anchor, added, dropped)) = span.and_then(|(anchor, lead)| {
      Some((anchor, range(anchor, to)?, range(anchor, lead)))
    }) else {
      self.threads.insert(to);
      self.span = Some((to, to));
      return;
    };

    for thread in dropped.into_iter().flatten() {
      self.threads.remove(thread);
    }

    self.threads.extend(added);

    self.span = Some((anchor, to));
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.threads.is_empty()
  }

  pub(crate) fn retain(&mut self, keep: impl Fn(ThreadId) -> bool) {
    self.threads.retain(|thread| keep(*thread));

    self.span = self
      .span
      .filter(|(anchor, lead)| keep(*anchor) && keep(*lead));
  }

  pub(crate) fn toggle(&mut self, thread: ThreadId, open: Option<ThreadId>) {
    if self.threads.is_empty()
      && let Some(open) = open
      && open != thread
    {
      self.threads.extend([open, thread]);
      self.span = Some((thread, thread));
    } else if self.threads.remove(&thread) {
      self.span = self
        .span
        .filter(|(anchor, _)| *anchor != thread)
        .map(|(anchor, _)| (anchor, anchor));
    } else {
      self.threads.insert(thread);
      self.span = Some((thread, thread));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn picked(batch: &Batch, order: &[ThreadId]) -> Vec<usize> {
    order
      .iter()
      .enumerate()
      .filter(|(_, thread)| batch.contains(**thread))
      .map(|(index, _)| index)
      .collect()
  }

  #[test]
  fn extend() {
    let order = iter::repeat_with(ThreadId::generate)
      .take(5)
      .collect::<Vec<ThreadId>>();

    let mut batch = Batch::default();

    batch.extend(order[3], &order, Some(order[1]));

    assert_eq!(picked(&batch, &order), [1, 2, 3]);

    batch.extend(order[0], &order, None);

    assert_eq!(picked(&batch, &order), [0, 1]);

    batch.toggle(order[4], None);

    batch.extend(order[3], &order, None);

    assert_eq!(picked(&batch, &order), [0, 1, 3, 4]);

    batch.toggle(order[4], None);

    batch.extend(order[2], &order, None);

    assert_eq!(picked(&batch, &order), [0, 1, 2, 3]);

    batch.extend(ThreadId::generate(), &order, None);

    assert_eq!(batch.threads.len(), 5);

    assert!(batch.clear());

    batch.extend(order[2], &order, None);

    assert_eq!(picked(&batch, &order), [2]);
  }

  #[test]
  fn retain() {
    let [foo, bar, baz] = [
      ThreadId::generate(),
      ThreadId::generate(),
      ThreadId::generate(),
    ];

    let mut batch = Batch::default();

    batch.extend(baz, &[foo, bar, baz], Some(foo));

    batch.retain(|thread| thread != baz);

    assert_eq!(
      batch,
      Batch {
        span: None,
        threads: [foo, bar].into(),
      },
    );
  }

  #[test]
  fn toggle() {
    let order = iter::repeat_with(ThreadId::generate)
      .take(3)
      .collect::<Vec<ThreadId>>();

    let mut batch = Batch::default();

    batch.toggle(order[2], Some(order[0]));

    assert_eq!(picked(&batch, &order), [0, 2]);

    batch.toggle(order[0], Some(order[0]));

    assert_eq!(picked(&batch, &order), [2]);

    batch.toggle(order[2], Some(order[0]));

    assert!(batch.is_empty());

    assert!(!batch.clear());

    batch.toggle(order[0], Some(order[0]));

    assert_eq!(picked(&batch, &order), [0]);
  }
}
