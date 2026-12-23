use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct History {
  cursor: usize,
  entries: Vec<Selection>,
}

impl History {
  const LIMIT: usize = 50;

  pub(crate) fn forget(&mut self, keep: impl Fn(Selection) -> bool) {
    let mut kept = Vec::<Selection>::new();

    let mut cursor = 0;

    for (index, entry) in self.entries.iter().enumerate() {
      if keep(*entry) && kept.last() != Some(entry) {
        kept.push(*entry);
      }

      if index == self.cursor {
        cursor = kept.len().saturating_sub(1);
      }
    }

    self.cursor = cursor;
    self.entries = kept;
  }

  pub(crate) fn peek(&self, forward: bool) -> Option<Selection> {
    self.entries.get(self.target(forward)?).copied()
  }

  fn push(&mut self, selection: Selection) {
    self.entries.truncate(self.cursor + 1);
    self.entries.push(selection);

    if self.entries.len() > Self::LIMIT {
      self.entries.remove(0);
    }

    self.cursor = self.entries.len() - 1;
  }

  pub(crate) fn step(&mut self, forward: bool) -> Option<Selection> {
    let selection = self.peek(forward)?;

    self.cursor = self.target(forward)?;

    Some(selection)
  }

  fn target(&self, forward: bool) -> Option<usize> {
    if forward {
      Some(self.cursor + 1).filter(|index| *index < self.entries.len())
    } else {
      self.cursor.checked_sub(1)
    }
  }

  pub(crate) fn visit(&mut self, from: Selection, to: Selection) {
    if self.entries.get(self.cursor) != Some(&from) {
      self.push(from);
    }

    if from != to {
      self.push(to);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn thread() -> Selection {
    Selection::Thread(ThreadId::generate())
  }

  #[test]
  fn bounded() {
    let threads = iter::repeat_with(thread)
      .take(History::LIMIT + 2)
      .collect::<Vec<Selection>>();

    let mut history = History::default();

    for pair in threads.windows(2) {
      history.visit(pair[0], pair[1]);
    }

    assert_eq!(history.entries, threads[2..]);

    assert_eq!(history.peek(false), Some(threads[History::LIMIT]));
  }

  #[test]
  fn forget() {
    let (foo, bar) = (thread(), thread());

    let mut history = History::default();

    history.visit(Selection::Inbox, foo);
    history.visit(foo, bar);
    history.visit(bar, foo);
    history.visit(foo, Selection::Automations);

    assert_eq!(history.step(false), Some(foo));

    history.forget(|selection| selection != bar);

    assert_eq!(
      history,
      History {
        cursor: 1,
        entries: vec![Selection::Inbox, foo, Selection::Automations],
      },
    );

    history.forget(|selection| selection != foo);

    assert_eq!(
      history,
      History {
        cursor: 0,
        entries: vec![Selection::Inbox, Selection::Automations],
      },
    );
  }

  #[test]
  fn travel() {
    let (foo, bar) = (thread(), thread());

    let mut history = History::default();

    assert_eq!(history.step(false), None);

    history.visit(Selection::None, foo);
    history.visit(foo, foo);
    history.visit(foo, bar);

    assert_eq!(history.peek(true), None);
    assert_eq!(history.step(false), Some(foo));
    assert_eq!(history.step(false), Some(Selection::None));
    assert_eq!(history.step(false), None);
    assert_eq!(history.step(true), Some(foo));

    history.visit(foo, Selection::Inbox);

    assert_eq!(history.step(true), None);
    assert_eq!(history.step(false), Some(foo));
  }
}
