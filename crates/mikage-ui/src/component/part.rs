use super::*;

pub(crate) enum Part<'a> {
  Compaction {
    index: usize,
    state: &'a CompactionState,
  },
  Message {
    index: usize,
    text: &'a str,
  },
  Plan {
    entries: &'a [PlanEntry],
    index: usize,
  },
  Retry {
    index: usize,
    retry: &'a Retry,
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
    receipts: &mut Peekable<vec::IntoIter<Receipt>>,
    until: usize,
    live: Option<usize>,
  ) {
    let receipts =
      iter::from_fn(|| receipts.next_if(|receipt| receipt.index <= until))
        .collect::<Vec<Receipt>>();

    let first = group
      .first()
      .map(|(index, _)| *index)
      .or_else(|| receipts.first().map(|receipt| receipt.index));

    if let Some(first) = first {
      parts.push(Self::Steps {
        first,
        steps: Step::plan(group, receipts, live),
      });

      group.clear();
    }
  }

  pub(crate) fn split(
    items: &[(usize, &'a Item)],
    receipts: Vec<Receipt>,
    groups: &[Range<usize>],
    live: Option<usize>,
  ) -> Vec<Self> {
    let mut parts = Vec::new();

    let mut group = Vec::new();

    let mut receipts = receipts.into_iter().peekable();

    for &(index, item) in items {
      let part = match item {
        Item::Compaction { state, .. } => Self::Compaction { index, state },
        Item::Message { text } => Self::Message { index, text },
        Item::Plan { entries } => Self::Plan { entries, index },
        Item::Retry(retry) => Self::Retry { index, retry },
        Item::Thought { .. } | Item::ToolCall { .. } => {
          let joined = group.first().is_none_or(|&(first, _)| {
            groups
              .iter()
              .any(|range| range.contains(&first) && range.contains(&index))
          });

          if !joined {
            Self::flush(&mut parts, &mut group, &mut receipts, index - 1, live);
          }

          group.push((index, item));

          continue;
        }
      };

      Self::flush(&mut parts, &mut group, &mut receipts, index, live);

      parts.push(part);
    }

    Self::flush(&mut parts, &mut group, &mut receipts, usize::MAX, live);

    parts
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn split() {
    #[track_caller]
    fn case(
      items: &[(usize, &Item)],
      groups: &[Range<usize>],
      receipts: &[usize],
      expected: &[(usize, &str)],
    ) {
      let receipts = receipts
        .iter()
        .map(|index| Receipt {
          answer: None,
          index: *index,
          key: String::new(),
          label: String::new(),
          prompt: String::new(),
        })
        .collect();

      assert_eq!(
        Part::split(items, receipts, groups, None)
          .iter()
          .map(|part| match part {
            Part::Compaction { index, .. } => (*index, "compaction".to_owned()),
            Part::Message { index, .. } => (*index, "message".to_owned()),
            Part::Plan { index, .. } => (*index, "plan".to_owned()),
            Part::Retry { index, .. } => (*index, "retry".to_owned()),
            Part::Steps { first, steps } => (
              *first,
              Step::flatten(steps.clone())
                .iter()
                .map(|step| match step {
                  Step::Receipt(_) => 'r',
                  _ => 't',
                })
                .collect::<String>(),
            ),
          })
          .collect::<Vec<(usize, String)>>(),
        expected
          .iter()
          .map(|(index, part)| (*index, (*part).to_owned()))
          .collect::<Vec<(usize, String)>>(),
      );
    }

    let tool = Item::ToolCall {
      detail: ToolDetail::default(),
      id: "foo".into(),
      status: ToolCallStatus::Completed,
      title: "bar".into(),
    };

    let message = Item::Message { text: "foo".into() };

    let items = [
      tool.clone(),
      message.clone(),
      tool.clone(),
      tool,
      message.clone(),
      message,
    ];

    let groups = Transcript::from(items.to_vec()).groups();

    let all = items.iter().enumerate().collect::<Vec<(usize, &Item)>>();

    let folded = [all[0], all[2], all[3]];

    case(&folded, &groups, &[], &[(0, "t"), (2, "tt")]);
    case(
      &folded,
      &groups,
      &[0, 1, 2, 3, 4],
      &[(0, "rtr"), (2, "rtrtr")],
    );
    case(
      &all,
      &groups,
      &[1, 2, 5, 6],
      &[
        (0, "tr"),
        (1, "message"),
        (2, "rtt"),
        (4, "message"),
        (5, "r"),
        (5, "message"),
        (6, "r"),
      ],
    );
  }
}
