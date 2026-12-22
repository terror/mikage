use super::*;

#[derive(Serialize)]
#[serde(rename_all_fields = "camelCase", untagged)]
pub(crate) enum Data {
  Accepted {
    disposition: &'static str,
  },
  Commands {
    commands: [Entry; 2],
  },
  Levels {
    levels: [&'static str; 1],
  },
  Models {
    models: [Model; 2],
  },
  Null,
  Queue {
    follow_up: [&'static str; 0],
    steering: [&'static str; 0],
  },
  State {
    message_count: usize,
    model: Option<Model>,
    session_id: String,
    thinking_level: &'static str,
  },
  Text {
    text: String,
  },
}

impl Data {
  pub(crate) const CLEARED: Self = Self::Queue {
    follow_up: [],
    steering: [],
  };

  pub(crate) const COMMANDS: Self = Self::Commands {
    commands: [
      Entry {
        description: Some("bar"),
        name: "foo",
        source: "prompt",
      },
      Entry {
        description: None,
        name: "baz",
        source: "extension",
      },
    ],
  };

  pub(crate) const HANDLED: Self = Self::Accepted {
    disposition: "handled",
  };

  pub(crate) const LEVELS: Self = Self::Levels { levels: ["off"] };

  pub(crate) const QUEUED: Self = Self::Accepted {
    disposition: "queued",
  };

  pub(crate) const STARTED: Self = Self::Accepted {
    disposition: "started",
  };

  pub(crate) fn models() -> Self {
    Self::Models {
      models: ["foo", "baz"].map(|id| Model::new(id.into())),
    }
  }
}
