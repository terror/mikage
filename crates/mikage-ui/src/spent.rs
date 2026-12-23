use super::*;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Spent {
  pub(crate) cost: BTreeMap<String, f64>,
  pub(crate) turn: Tokens,
}

impl Spent {
  pub(crate) fn new(model: &mikage_protocol::State, thread: ThreadId) -> Self {
    let mut total = UsageTotal::default();

    let mut turn = UsageTotal::default();

    let last = model
      .thread_usage(thread)
      .next_back()
      .map(|entry| entry.run);

    for entry in model.thread_usage(thread) {
      total.add(&entry.usage);

      if Some(entry.run) == last {
        turn.add(&entry.usage);
      }
    }

    Self {
      cost: total.cost,
      turn: turn.tokens,
    }
  }
}
