use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Cleanup {
  pub entries: Vec<CleanupEntry>,
  pub id: CleanupId,
  pub pending: BTreeSet<ThreadId>,
}

impl Cleanup {
  #[must_use]
  pub fn bytes(&self) -> Bytes {
    Bytes(
      self
        .entries
        .iter()
        .map(|entry| match entry.outcome {
          CleanupOutcome::Removed { bytes } => bytes,
          CleanupOutcome::Failed { .. } | CleanupOutcome::Kept { .. } => 0,
        })
        .sum(),
    )
  }

  #[must_use]
  pub fn done(&self) -> bool {
    self.pending.is_empty()
  }

  #[must_use]
  pub fn summary(&self) -> String {
    let count = |outcome: fn(&CleanupOutcome) -> bool| {
      self
        .entries
        .iter()
        .filter(|entry| outcome(&entry.outcome))
        .count()
    };

    let removed =
      count(|outcome| matches!(outcome, CleanupOutcome::Removed { .. }));

    let kept = count(|outcome| matches!(outcome, CleanupOutcome::Kept { .. }));

    let failed =
      count(|outcome| matches!(outcome, CleanupOutcome::Failed { .. }));

    if failed == 0 {
      format!("{removed} removed, {kept} kept")
    } else {
      format!("{removed} removed, {kept} kept, {failed} failed")
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn summary() {
    #[track_caller]
    fn case(outcomes: &[CleanupOutcome], summary: &str, bytes: &str) {
      let cleanup = Cleanup {
        entries: outcomes
          .iter()
          .map(|outcome| CleanupEntry {
            outcome: outcome.clone(),
            path: "foo".into(),
            thread: ThreadId::generate(),
          })
          .collect(),
        id: CleanupId::generate(),
        pending: BTreeSet::new(),
      };

      assert_eq!(cleanup.summary(), summary);

      assert_eq!(cleanup.bytes().to_string(), bytes);
    }

    let failed = CleanupOutcome::Failed {
      message: "foo".into(),
    };

    let kept = CleanupOutcome::Kept {
      reason: "bar".into(),
    };

    case(&[], "0 removed, 0 kept", "0 B");
    case(
      &[
        CleanupOutcome::Removed { bytes: 1500 },
        CleanupOutcome::Removed { bytes: 500 },
        kept,
      ],
      "2 removed, 1 kept",
      "2.0 KB",
    );
    case(&[failed], "0 removed, 0 kept, 1 failed", "0 B");
  }
}
