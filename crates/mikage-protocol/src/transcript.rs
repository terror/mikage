use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Transcript(Vec<Item>);

impl Transcript {
  #[must_use]
  pub fn groups(&self) -> Vec<Range<usize>> {
    let mut groups = Vec::new();

    let mut group = None::<Range<usize>>;

    for (index, item) in self.0.iter().enumerate() {
      match item {
        Item::Compaction { .. } | Item::Message { .. } | Item::Retry(_) => {
          groups.extend(group.take());
        }
        Item::Plan { .. } => {}
        Item::Thought { .. } | Item::ToolCall { .. } => {
          group = Some(group.map_or(index, |group| group.start)..index + 1);
        }
      }
    }

    groups.extend(group);

    groups
  }

  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  pub fn items(&self) -> &[Item] {
    &self.0
  }

  pub fn messages(&self) -> impl DoubleEndedIterator<Item = &str> {
    self.0.iter().filter_map(|item| match item {
      Item::Message { text } => Some(text.as_str()),
      Item::Compaction { .. }
      | Item::Plan { .. }
      | Item::Retry(_)
      | Item::Thought { .. }
      | Item::ToolCall { .. } => None,
    })
  }

  pub fn push(&mut self, event: AgentEvent) -> Option<usize> {
    let last = self.0.len().checked_sub(1);

    match (self.0.last_mut(), event) {
      (
        Some(Item::Message { text }),
        AgentEvent::MessageChunk { text: chunk },
      )
      | (
        Some(Item::Thought { text }),
        AgentEvent::ThoughtChunk { text: chunk },
      ) => {
        text.push_str(&chunk);
        last
      }
      (_, AgentEvent::Compaction { id, state }) => {
        let current =
          self
            .0
            .iter_mut()
            .enumerate()
            .rev()
            .find_map(|(index, item)| match item {
              Item::Compaction {
                id: candidate,
                state,
              } if *candidate == id => Some((index, state)),
              _ => None,
            });

        if let Some((index, current)) = current {
          *current = state;
          return Some(index);
        }

        self.0.push(Item::Compaction { id, state });
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::MessageChunk { text }) => {
        self.0.push(Item::Message { text });
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::Retry(retry)) => {
        let current =
          self
            .0
            .iter_mut()
            .enumerate()
            .rev()
            .find_map(|(index, item)| match item {
              Item::Retry(current) if current.retrying() => {
                Some((index, current))
              }
              _ => None,
            });

        if let Some((index, current)) = current {
          *current = retry;
          return Some(index);
        }

        self.0.push(Item::Retry(retry));
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::ThoughtChunk { text }) => {
        self.0.push(Item::Thought { text });
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::Plan { entries }) => {
        if let Some(index) = self
          .0
          .iter()
          .rposition(|item| matches!(item, Item::Plan { .. }))
        {
          self.0[index] = Item::Plan { entries };
          return Some(index);
        }

        self.0.push(Item::Plan { entries });
        Some(self.0.len() - 1)
      }
      (
        _,
        AgentEvent::ToolCall {
          detail,
          id,
          status,
          title,
        },
      ) => {
        self.0.push(Item::ToolCall {
          detail,
          id,
          status,
          title,
        });
        Some(self.0.len() - 1)
      }
      (
        _,
        AgentEvent::ToolCallUpdate {
          detail,
          id,
          status,
          title,
        },
      ) => {
        let (index, current_detail, current_status, current_title) = self
          .0
          .iter_mut()
          .enumerate()
          .rev()
          .find_map(|(index, item)| match item {
            Item::ToolCall {
              detail,
              id: candidate,
              status,
              title,
            } if *candidate == id => Some((index, detail, status, title)),
            _ => None,
          })?;

        current_detail.merge(detail);

        if let Some(status) = status {
          *current_status = status;
        }

        if let Some(title) = title {
          *current_title = title;
        }

        Some(index)
      }
    }
  }

  pub fn set(&mut self, index: usize, item: Item) -> bool {
    match index.cmp(&self.0.len()) {
      Ordering::Less => {
        self.0[index] = item;
        true
      }
      Ordering::Equal => {
        self.0.push(item);
        true
      }
      Ordering::Greater => false,
    }
  }

  pub(crate) fn settle(&mut self) {
    self.0.iter_mut().for_each(Item::settle);
  }

  pub(crate) fn settled(&self) -> bool {
    self.0.iter().all(Item::settled)
  }
}

impl From<Vec<Item>> for Transcript {
  fn from(items: Vec<Item>) -> Self {
    Self(items)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn groups() {
    #[track_caller]
    fn case(items: &str, expected: &[(usize, usize)]) {
      let transcript = Transcript::from(
        items
          .chars()
          .map(|c| match c {
            'm' => Item::Message { text: "foo".into() },
            'p' => Item::Plan {
              entries: Vec::new(),
            },
            'r' => Item::Retry(Retry {
              attempt: 1,
              limit: None,
              reason: "foo".into(),
              state: RetryState::Recovered,
            }),
            't' => Item::Thought { text: "foo".into() },
            'x' => Item::Compaction {
              id: "foo".into(),
              state: CompactionState::Running,
            },
            _ => Item::ToolCall {
              detail: ToolDetail::default(),
              id: "foo".into(),
              status: ToolCallStatus::Completed,
              title: "bar".into(),
            },
          })
          .collect::<Vec<Item>>(),
      );

      assert_eq!(
        transcript
          .groups()
          .into_iter()
          .map(|group| (group.start, group.end))
          .collect::<Vec<(usize, usize)>>(),
        expected,
      );
    }

    case("", &[]);
    case("m", &[]);
    case("tcc", &[(0, 3)]);
    case("mtcmcm", &[(1, 3), (4, 5)]);
    case("tpcpm", &[(0, 3)]);
    case("pmcp", &[(2, 3)]);
    case("cxc", &[(0, 1), (2, 3)]);
    case("crc", &[(0, 1), (2, 3)]);
  }

  #[test]
  fn push() {
    let retry = |attempt, state| Retry {
      attempt,
      limit: Some(3),
      reason: "foo".into(),
      state,
    };

    let mut transcript = Transcript::default();

    for (event, expected) in [
      AgentEvent::ThoughtChunk { text: "foo".into() },
      AgentEvent::ThoughtChunk { text: "bar".into() },
      AgentEvent::ToolCall {
        detail: ToolDetail::default(),
        id: "baz".into(),
        status: ToolCallStatus::Pending,
        title: "qux".into(),
      },
      AgentEvent::MessageChunk { text: "foo".into() },
      AgentEvent::ToolCallUpdate {
        detail: ToolDetail::default(),
        id: "baz".into(),
        status: Some(ToolCallStatus::Completed),
        title: None,
      },
      AgentEvent::ToolCallUpdate {
        detail: ToolDetail::default(),
        id: "baz".into(),
        status: None,
        title: Some("bob".into()),
      },
      AgentEvent::ToolCallUpdate {
        detail: ToolDetail::default(),
        id: "qux".into(),
        status: Some(ToolCallStatus::Failed),
        title: None,
      },
      AgentEvent::MessageChunk { text: "bar".into() },
      AgentEvent::ThoughtChunk { text: "baz".into() },
      AgentEvent::Plan {
        entries: vec![PlanEntry {
          content: "foo".into(),
          status: PlanStatus::Pending,
        }],
      },
      AgentEvent::Plan {
        entries: vec![PlanEntry {
          content: "foo".into(),
          status: PlanStatus::Completed,
        }],
      },
      AgentEvent::Compaction {
        id: "foo".into(),
        state: CompactionState::Running,
      },
      AgentEvent::MessageChunk { text: "foo".into() },
      AgentEvent::Compaction {
        id: "foo".into(),
        state: CompactionState::Stopped,
      },
      AgentEvent::Retry(retry(1, RetryState::Retrying { wait: None })),
      AgentEvent::MessageChunk { text: "bar".into() },
      AgentEvent::Retry(retry(2, RetryState::Recovered)),
      AgentEvent::Retry(retry(1, RetryState::Retrying { wait: Some(1) })),
    ]
    .into_iter()
    .zip([
      Some(0),
      Some(0),
      Some(1),
      Some(2),
      Some(1),
      Some(1),
      None,
      Some(2),
      Some(3),
      Some(4),
      Some(4),
      Some(5),
      Some(6),
      Some(5),
      Some(7),
      Some(8),
      Some(7),
      Some(9),
    ]) {
      assert_eq!(transcript.push(event), expected);
    }

    assert_eq!(
      transcript.items(),
      [
        Item::Thought {
          text: "foobar".into(),
        },
        Item::ToolCall {
          detail: ToolDetail::default(),
          id: "baz".into(),
          status: ToolCallStatus::Completed,
          title: "bob".into(),
        },
        Item::Message {
          text: "foobar".into(),
        },
        Item::Thought { text: "baz".into() },
        Item::Plan {
          entries: vec![PlanEntry {
            content: "foo".into(),
            status: PlanStatus::Completed,
          }],
        },
        Item::Compaction {
          id: "foo".into(),
          state: CompactionState::Stopped,
        },
        Item::Message { text: "foo".into() },
        Item::Retry(retry(2, RetryState::Recovered)),
        Item::Message { text: "bar".into() },
        Item::Retry(retry(1, RetryState::Retrying { wait: Some(1) })),
      ],
    );
  }
}
