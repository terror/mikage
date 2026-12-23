use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step<'a> {
  Receipt(Receipt),
  Summary {
    activity: Activity,
    calls: Vec<Call<'a>>,
  },
  Thought {
    index: usize,
    live: bool,
    text: String,
  },
  Tool(Call<'a>),
}

impl<'a> Step<'a> {
  pub(crate) fn flatten(steps: Vec<Self>) -> Vec<Self> {
    steps
      .into_iter()
      .flat_map(|step| match step {
        Self::Summary { calls, .. } => {
          calls.into_iter().map(Self::Tool).collect::<Vec<Self>>()
        }
        Self::Receipt(_) | Self::Thought { .. } | Self::Tool(_) => vec![step],
      })
      .collect()
  }

  fn flush(steps: &mut Vec<Self>, pending: &mut Vec<Call<'a>>) {
    if pending.len() < 2 {
      steps.extend(pending.drain(..).map(Self::Tool));
      return;
    }

    let mut activity = Activity::default();

    for call in pending.iter() {
      activity.add(call.kind);
    }

    steps.push(Self::Summary {
      activity,
      calls: mem::take(pending),
    });
  }

  pub(crate) fn live(items: &[(usize, &Item)], running: bool) -> Option<usize> {
    if !running {
      return None;
    }

    if let Some((index, Item::Thought { .. })) = items.last() {
      return Some(*index);
    }

    items
      .iter()
      .rev()
      .find(|(_, item)| {
        matches!(
          item,
          Item::ToolCall {
            status: ToolCallStatus::InProgress,
            ..
          }
        )
      })
      .map(|(index, _)| *index)
  }

  pub(crate) fn plan(
    items: &[(usize, &'a Item)],
    receipts: Vec<Receipt>,
    live: Option<usize>,
  ) -> Vec<Self> {
    let mut steps = Vec::new();

    let mut pending = Vec::new();

    let mut receipts = receipts.into_iter().peekable();

    for (index, item) in items {
      let index = *index;

      while let Some(receipt) =
        receipts.next_if(|receipt| receipt.index <= index)
      {
        Self::flush(&mut steps, &mut pending);
        steps.push(Self::Receipt(receipt));
      }

      match item {
        Item::Compaction { .. }
        | Item::Message { .. }
        | Item::Plan { .. }
        | Item::Retry(_) => {}
        Item::Thought { text } => {
          Self::flush(&mut steps, &mut pending);
          steps.push(Self::Thought {
            index,
            live: live == Some(index),
            text: text.clone(),
          });
        }
        Item::ToolCall {
          detail,
          status,
          title,
          ..
        } => {
          let call = Call {
            detail,
            index,
            kind: WorkKind::of(detail.kind, title),
            live: live == Some(index),
            status: *status,
            title,
          };

          if call.status == ToolCallStatus::Completed
            && call.kind != WorkKind::Edit
            && !call.live
          {
            pending.push(call);
            continue;
          }

          Self::flush(&mut steps, &mut pending);

          steps.push(Self::Tool(call));
        }
      }
    }

    Self::flush(&mut steps, &mut pending);

    steps.extend(receipts.map(Self::Receipt));

    steps
  }

  pub(crate) fn works(steps: &[Self]) -> bool {
    steps
      .iter()
      .any(|step| matches!(step, Self::Summary { .. } | Self::Tool(_)))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn tool(status: ToolCallStatus, title: &str) -> Item {
    Item::ToolCall {
      detail: ToolDetail::default(),
      id: title.into(),
      status,
      title: title.into(),
    }
  }

  #[test]
  fn live() {
    let thought = Item::Thought { text: "foo".into() };

    let running = tool(ToolCallStatus::InProgress, "Read foo");

    let done = tool(ToolCallStatus::Completed, "Read bar");

    assert_eq!(Step::live(&[(3, &running), (4, &done)], true), Some(3));
    assert_eq!(Step::live(&[(3, &done), (4, &thought)], true), Some(4));
    assert_eq!(Step::live(&[(3, &done), (4, &thought)], false), None);
  }

  #[test]
  fn plan() {
    let items = [
      Item::Thought { text: "foo".into() },
      tool(ToolCallStatus::Completed, "Read foo"),
      tool(ToolCallStatus::Completed, "grep bar"),
      tool(ToolCallStatus::Completed, "Edit baz"),
      tool(ToolCallStatus::Completed, "Read qux"),
      tool(ToolCallStatus::InProgress, "Run quux"),
    ];

    let indexed = items.iter().enumerate().collect::<Vec<_>>();

    let mut explored = Activity::default();

    explored.add(WorkKind::Read);

    explored.add(WorkKind::Search);

    let detail = ToolDetail::default();

    let call = |index: usize, kind: WorkKind, title: &'static str| Call {
      detail: &detail,
      index,
      kind,
      live: false,
      status: ToolCallStatus::Completed,
      title,
    };

    let steps = Step::plan(&indexed, Vec::new(), Some(5));

    assert_eq!(
      steps,
      [
        Step::Thought {
          index: 0,
          live: false,
          text: "foo".into(),
        },
        Step::Summary {
          activity: explored,
          calls: vec![
            call(1, WorkKind::Read, "Read foo"),
            call(2, WorkKind::Search, "grep bar"),
          ],
        },
        Step::Tool(call(3, WorkKind::Edit, "Edit baz")),
        Step::Tool(call(4, WorkKind::Read, "Read qux")),
        Step::Tool(Call {
          live: true,
          status: ToolCallStatus::InProgress,
          ..call(5, WorkKind::Run, "Run quux")
        }),
      ],
    );
  }
}
