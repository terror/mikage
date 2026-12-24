use super::*;

pub(crate) const MIGRATIONS: &[Migration] = &[
  Migration::Additive("thread-triage"),
  Migration::Additive("commit-and-pull-request"),
  Migration::Additive("thread-forked"),
  Migration::Additive("harness-settings"),
  Migration::Additive("project-removed"),
  Migration::Additive("thread-reopened"),
  Migration::Additive("close-thread"),
  Migration::Additive("usage-recorded"),
  Migration::Additive("quota-updated"),
  Migration::Additive("worktree-cleanup"),
  Migration::Additive("rewind"),
  Migration::Additive("run-origin"),
  Migration::Additive("session-jobs"),
  Migration::Additive("worktree-branched"),
  Migration::Additive("keep-awake"),
  Migration::Additive("run-edited"),
  Migration::Additive("run-limited"),
  Migration::Additive("fresh-session"),
  Migration::Additive("settle-inactive"),
  Migration::Additive("commit-branch"),
  Migration::Additive("prompt-suggested"),
  Migration::Additive("side-chat-started"),
  Migration::Additive("worktree-fetch"),
  Migration::Additive("branch-prefix"),
  Migration::Additive("compaction"),
  Migration::Additive("retry"),
  Migration::Additive("pull-request-status"),
  Migration::Additive("upstream-and-sync"),
  Migration::Additive("clone"),
  Migration::Additive("thread-unread"),
  Migration::Additive("commit-files"),
  Migration::Additive("run-moved"),
  Migration::Additive("worktree-setup-progress"),
  Migration::Additive("delete-old-logs"),
  Migration::Additive("mcp-servers"),
  Migration::Additive("worktree-requested"),
  Migration::Additive("worktree-retried"),
  Migration::Events("clone-url-redacted", redact),
  Migration::Drop("settled-effects-dropped", "EFFECT_ID_TO_SETTLED_ENTRY"),
  Migration::Additive("fork-maker"),
];

fn redact(event: &mut Value) {
  if event["type"] == "clone-started"
    && let Some(url) = event["url"].as_str().and_then(CloneUrl::redacted)
  {
    event["url"] = url.into();
  }
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn redact() {
    #[track_caller]
    fn case(mut event: Value, expected: &Value) {
      super::redact(&mut event);

      assert_eq!(event, *expected);
    }

    case(
      json!({"type": "clone-started", "url": "https://foo:bar@baz/qux"}),
      &json!({"type": "clone-started", "url": "https://baz/qux"}),
    );

    case(
      json!({"type": "clone-started", "url": "https://foo@bar/baz"}),
      &json!({"type": "clone-started", "url": "https://bar/baz"}),
    );

    let other = json!({"type": "foo", "url": "https://foo:bar@baz/qux"});

    case(other.clone(), &other);
  }
}
