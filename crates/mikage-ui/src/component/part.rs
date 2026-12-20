use super::*;

pub(crate) enum Part<'a> {
  Message {
    index: usize,
    text: &'a str,
  },
  Plan {
    entries: &'a [PlanEntry],
    index: usize,
  },
  Steps {
    first: usize,
    steps: Vec<Step<'a>>,
  },
}

impl<'a> Part<'a> {
  fn flush(
    parts: &mut Vec<Self>,
    group: &mut Vec<(usize, &'a Item)>,
    live: Option<usize>,
  ) {
    if let Some(&(first, _)) = group.first() {
      parts.push(Self::Steps {
        first,
        steps: Step::plan(group, live),
      });

      group.clear();
    }
  }

  pub(crate) fn split(
    items: &[(usize, &'a Item)],
    live: Option<usize>,
  ) -> Vec<Self> {
    let mut parts = Vec::new();

    let mut group = Vec::new();

    for &(index, item) in items {
      let part = match item {
        Item::Message { text } => Self::Message { index, text },
        Item::Plan { entries } => Self::Plan { entries, index },
        Item::Thought { .. } | Item::ToolCall { .. } => {
          group.push((index, item));
          continue;
        }
      };

      Self::flush(&mut parts, &mut group, live);

      parts.push(part);
    }

    Self::flush(&mut parts, &mut group, live);

    parts
  }
}
