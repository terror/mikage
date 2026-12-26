use super::*;

#[derive(Clone, Copy)]
pub(crate) struct Layout<'a> {
  pub(crate) folds: bool,
  pub(crate) items: &'a [Item],
  pub(crate) last: Option<usize>,
  pub(crate) running: bool,
  pub(crate) transcript: &'a Transcript,
}

impl<'a> Layout<'a> {
  pub(crate) fn groups(&self) -> Vec<Range<usize>> {
    self.transcript.groups()
  }

  pub(crate) fn indexed(&self) -> Vec<(usize, &'a Item)> {
    self.items.iter().enumerate().collect()
  }

  pub(crate) fn inside(&self) -> Vec<(usize, &'a Item)> {
    self
      .items
      .iter()
      .enumerate()
      .filter(|(index, item)| {
        Some(*index) != self.last && !matches!(item, Item::Plan { .. })
      })
      .collect()
  }

  pub(crate) fn new(s: &'a State, id: RunId, run: &'a Run) -> Self {
    let running = run.state == RunState::Running;

    let transcript = if running {
      s.activity.transcript(id, run)
    } else {
      &run.transcript
    };

    let items = transcript.items();

    let work = items
      .iter()
      .filter(|item| {
        !matches!(
          item,
          Item::Compaction { .. } | Item::Message { .. } | Item::Plan { .. }
        )
      })
      .count();

    Self {
      folds: matches!(
        run.state,
        RunState::Completed { stop_reason }
          if run.steered.is_some() || stop_reason != StopReason::Cancelled
      ) && work > 0,
      items,
      last: items
        .iter()
        .rposition(|item| matches!(item, Item::Message { .. }))
        .filter(|_| !running),
      running,
      transcript,
    }
  }
}
