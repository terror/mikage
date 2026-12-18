use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Transcript(Vec<Item>);

impl Transcript {
  pub fn is_empty(&self) -> bool {
    self.0.is_empty()
  }

  pub fn items(&self) -> &[Item] {
    &self.0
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
      (_, AgentEvent::MessageChunk { text }) => {
        self.0.push(Item::Message { text });
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::ThoughtChunk { text }) => {
        self.0.push(Item::Thought { text });
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::ToolCall { id, status, title }) => {
        self.0.push(Item::ToolCall { id, status, title });
        Some(self.0.len() - 1)
      }
      (_, AgentEvent::ToolCallUpdate { id, status, title }) => {
        let (index, current_status, current_title) = self
          .0
          .iter_mut()
          .enumerate()
          .rev()
          .find_map(|(index, item)| match item {
            Item::ToolCall {
              id: candidate,
              status,
              title,
            } if *candidate == id => Some((index, status, title)),
            _ => None,
          })?;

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
  fn push() {
    let mut transcript = Transcript::default();

    for (event, expected) in [
      AgentEvent::ThoughtChunk { text: "foo".into() },
      AgentEvent::ThoughtChunk { text: "bar".into() },
      AgentEvent::ToolCall {
        id: "baz".into(),
        status: ToolCallStatus::Pending,
        title: "qux".into(),
      },
      AgentEvent::MessageChunk { text: "foo".into() },
      AgentEvent::ToolCallUpdate {
        id: "baz".into(),
        status: Some(ToolCallStatus::Completed),
        title: None,
      },
      AgentEvent::ToolCallUpdate {
        id: "baz".into(),
        status: None,
        title: Some("bob".into()),
      },
      AgentEvent::ToolCallUpdate {
        id: "qux".into(),
        status: Some(ToolCallStatus::Failed),
        title: None,
      },
      AgentEvent::MessageChunk { text: "bar".into() },
      AgentEvent::ThoughtChunk { text: "baz".into() },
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
          id: "baz".into(),
          status: ToolCallStatus::Completed,
          title: "bob".into(),
        },
        Item::Message {
          text: "foobar".into(),
        },
        Item::Thought { text: "baz".into() },
      ],
    );
  }
}
