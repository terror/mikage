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
      (_, AgentEvent::ToolCall { id, title }) => {
        self.0.push(Item::ToolCall { id, title });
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
        title: "qux".into(),
      },
      AgentEvent::MessageChunk { text: "foo".into() },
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
          title: "qux".into(),
        },
        Item::Message {
          text: "foobar".into(),
        },
        Item::Thought { text: "baz".into() },
      ],
    );
  }
}
