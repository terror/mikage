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
    groups: &[Range<usize>],
    live: Option<usize>,
  ) -> Vec<Self> {
    let mut parts = Vec::new();

    let mut group = Vec::new();

    for &(index, item) in items {
      let part = match item {
        Item::Message { text } => Self::Message { index, text },
        Item::Plan { entries } => Self::Plan { entries, index },
        Item::Thought { .. } | Item::ToolCall { .. } => {
          let joined = group.first().is_none_or(|&(first, _)| {
            groups
              .iter()
              .any(|range| range.contains(&first) && range.contains(&index))
          });

          if !joined {
            Self::flush(&mut parts, &mut group, live);
          }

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

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn split() {
    let tool = Item::ToolCall {
      detail: ToolDetail::default(),
      id: "foo".into(),
      status: ToolCallStatus::Completed,
      title: "bar".into(),
    };

    let items = [tool.clone(), Item::Message { text: "foo".into() }, tool];

    assert_eq!(
      Part::split(
        &[(0, &items[0]), (2, &items[2])],
        &Transcript::from(items.to_vec()).groups(),
        None,
      )
      .iter()
      .filter_map(|part| match part {
        Part::Steps { first, .. } => Some(*first),
        Part::Message { .. } | Part::Plan { .. } => None,
      })
      .collect::<Vec<usize>>(),
      [0, 2],
    );
  }
}
