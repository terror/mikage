use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
  Summary {
    activity: Activity,
    tools: Vec<(usize, WorkKind, String)>,
  },
  Thought {
    index: usize,
    live: bool,
    text: String,
  },
  Tool {
    change: Option<Change>,
    index: usize,
    kind: WorkKind,
    live: bool,
    status: ToolCallStatus,
    title: String,
  },
}

impl Step {
  fn flush(
    steps: &mut Vec<Self>,
    pending: &mut Vec<(usize, WorkKind, String)>,
  ) {
    if pending.len() < 2 {
      steps.extend(pending.drain(..).map(|(index, kind, title)| Self::Tool {
        change: None,
        index,
        kind,
        live: false,
        status: ToolCallStatus::Completed,
        title,
      }));
      return;
    }

    let mut activity = Activity::default();

    for (_, kind, _) in pending.iter() {
      activity.add(*kind);
    }

    steps.push(Self::Summary {
      activity,
      tools: mem::take(pending),
    });
  }

  pub(crate) fn kept(&self) -> bool {
    matches!(
      self,
      Self::Tool {
        kind: WorkKind::Edit,
        ..
      } | Self::Tool {
        status: ToolCallStatus::Failed,
        ..
      }
    )
  }

  pub(crate) fn live(items: &[Item], running: bool) -> Option<usize> {
    if !running {
      return None;
    }

    if let Some(Item::Thought { .. }) = items.last() {
      return Some(items.len() - 1);
    }

    items.iter().rposition(|item| {
      matches!(
        item,
        Item::ToolCall {
          status: ToolCallStatus::InProgress,
          ..
        }
      )
    })
  }

  pub(crate) fn plan(
    items: &[(usize, &Item)],
    live: Option<usize>,
  ) -> Vec<Self> {
    let mut steps = Vec::new();

    let mut pending = Vec::new();

    for (index, item) in items {
      let index = *index;

      match item {
        Item::Message { .. } | Item::Plan { .. } => {}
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
          let kind = WorkKind::of(detail.kind, title);

          let live = live == Some(index);

          if *status == ToolCallStatus::Completed
            && kind != WorkKind::Edit
            && !live
          {
            pending.push((index, kind, title.clone()));
            continue;
          }

          Self::flush(&mut steps, &mut pending);

          steps.push(Self::Tool {
            change: Change::new(&detail.content),
            index,
            kind,
            live,
            status: *status,
            title: title.clone(),
          });
        }
      }
    }

    Self::flush(&mut steps, &mut pending);

    steps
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

    assert_eq!(Step::live(&[running.clone(), done.clone()], true), Some(0));
    assert_eq!(Step::live(&[done.clone(), thought.clone()], true), Some(1));
    assert_eq!(Step::live(&[done, thought], false), None);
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

    assert_eq!(
      Step::plan(&indexed, Some(5)),
      [
        Step::Thought {
          index: 0,
          live: false,
          text: "foo".into(),
        },
        Step::Summary {
          activity: explored,
          tools: vec![
            (1, WorkKind::Read, "Read foo".into()),
            (2, WorkKind::Search, "grep bar".into()),
          ],
        },
        Step::Tool {
          change: None,
          index: 3,
          kind: WorkKind::Edit,
          live: false,
          status: ToolCallStatus::Completed,
          title: "Edit baz".into(),
        },
        Step::Tool {
          change: None,
          index: 4,
          kind: WorkKind::Read,
          live: false,
          status: ToolCallStatus::Completed,
          title: "Read qux".into(),
        },
        Step::Tool {
          change: None,
          index: 5,
          kind: WorkKind::Run,
          live: true,
          status: ToolCallStatus::InProgress,
          title: "Run quux".into(),
        },
      ],
    );
  }
}
