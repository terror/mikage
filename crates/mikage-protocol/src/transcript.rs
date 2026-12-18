use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Transcript(Vec<Item>);

impl Transcript {
  pub fn items(&self) -> &[Item] {
    &self.0
  }

  pub fn push(&mut self, event: AgentEvent) {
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
      }
      (_, AgentEvent::MessageChunk { text }) => {
        self.0.push(Item::Message { text });
      }
      (_, AgentEvent::ThoughtChunk { text }) => {
        self.0.push(Item::Thought { text });
      }
      (_, AgentEvent::ToolCall { id, status, title }) => {
        self.0.push(Item::ToolCall { id, status, title });
      }
      (_, AgentEvent::ToolCallUpdate { id, status, title }) => {
        let item = self.0.iter_mut().rev().find_map(|item| match item {
          Item::ToolCall {
            id: candidate,
            status,
            title,
          } if *candidate == id => Some((status, title)),
          _ => None,
        });

        let Some((current_status, current_title)) = item else {
          return;
        };

        if let Some(status) = status {
          *current_status = status;
        }

        if let Some(title) = title {
          *current_title = title;
        }
      }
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

    for event in [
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
    ] {
      transcript.push(event);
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
