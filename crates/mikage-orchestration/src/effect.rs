use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub(crate) enum Effect {
  AddWorktree {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    thread: ThreadId,
  },
  Commit {
    message: String,
    push: bool,
    thread: ThreadId,
  },
  RemoveWorktree {
    thread: ThreadId,
  },
  StartTurn {
    harness: HarnessName,
    run: RunId,
    thread: ThreadId,
  },
}

impl Effect {
  pub(crate) fn failed(&self, message: &str) -> Vec<Event> {
    match self {
      Self::AddWorktree { thread, .. } => vec![Event::WorktreeFailed {
        message: message.into(),
        thread: *thread,
      }],
      Self::Commit { thread, .. } => vec![Event::WorktreeCommitFailed {
        commit: None,
        message: message.into(),
        thread: *thread,
      }],
      Self::RemoveWorktree { .. } => Vec::new(),
      Self::StartTurn { run, .. } => vec![Event::RunFailed {
        id: *run,
        message: message.into(),
        transcript: Transcript::default(),
      }],
    }
  }

  pub(crate) fn retryable(&self) -> bool {
    match self {
      Self::AddWorktree { .. } | Self::RemoveWorktree { .. } => true,
      Self::Commit { .. } | Self::StartTurn { .. } => false,
    }
  }

  pub(crate) fn thread(&self) -> ThreadId {
    match self {
      Self::AddWorktree { thread, .. }
      | Self::Commit { thread, .. }
      | Self::RemoveWorktree { thread }
      | Self::StartTurn { thread, .. } => *thread,
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_storage::{assert_format, assert_migrations, assert_samples},
  };

  #[test]
  fn formats() {
    let thread = "00000000-0000-0000-0000-000000000000".parse().unwrap();

    let effects = [
      Effect::AddWorktree {
        base: Some("foo".into()),
        thread,
      },
      Effect::Commit {
        message: "foo".into(),
        push: true,
        thread,
      },
      Effect::RemoveWorktree { thread },
      Effect::StartTurn {
        harness: "foo".parse().unwrap(),
        run: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        thread,
      },
    ]
    .iter()
    .map(|effect| serde_json::to_string(effect).unwrap())
    .collect::<Vec<String>>();

    assert_samples(
      &effects,
      &[serde_json::from_str::<Effect>(r#"{"type":"~"}"#).unwrap_err()],
    );

    assert_format("effects.jsonl", &effects);
  }

  #[test]
  fn migrations() {
    assert_migrations("effects.jsonl", |json| {
      serde_json::from_str::<Effect>(json).map(drop)
    });
  }

  #[test]
  fn retryable() {
    #[track_caller]
    fn case(effect: &Effect, expected: bool) {
      assert_eq!(effect.retryable(), expected);
    }

    let thread = ThreadId::generate();

    case(&Effect::AddWorktree { base: None, thread }, true);

    case(
      &Effect::Commit {
        message: "foo".into(),
        push: false,
        thread,
      },
      false,
    );
  }
}
