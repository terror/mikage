use super::*;

#[test]
fn config() {
  let server = Server::new();

  let args = |args: &[&'static str]| {
    ["config", "--server", server.address.as_str()]
      .into_iter()
      .chain(args.iter().copied())
      .map(str::to_owned)
      .collect::<Vec<String>>()
  };

  let config = |command: &[&'static str]| {
    server.mikage(
      &args(command)
        .iter()
        .map(String::as_str)
        .collect::<Vec<&str>>(),
    )
  };

  assert_eq!(config(&["get", "thread.harness"]), "claude-code\tdefault\n");

  config(&["set", "thread.harness", "codex"]);

  config(&["set", "harness.codex.option.model", "foo"]);

  config(&["set", "harness.reprobe", "10"]);

  assert_eq!(config(&["get", "thread.harness"]), "codex\tglobal\n");

  assert_eq!(
    config(&["list"]),
    indoc! {"
      thread.harness\tcodex\tglobal
      harness.codex.option.model\tfoo\tglobal
      harness.reprobe\t10\tglobal
    "},
  );

  config(&["unset", "harness.reprobe"]);

  assert_eq!(config(&["get", "harness.reprobe"]), "5\tdefault\n");

  assert_eq!(
    server.failure(
      &args(&["set", "harness.reprobe", "foo"])
        .iter()
        .map(String::as_str)
        .collect::<Vec<&str>>()
    ),
    "error: server error: setting `harness.reprobe` must be a whole number \
    of minutes from 1, not `foo`\n",
  );

  let mut log = serde_json::from_str::<Value>(&config(&[
    "log",
    "--json",
    "harness.reprobe",
  ]))
  .unwrap();

  for entry in log.as_array_mut().unwrap() {
    assert!(entry["at"].is_i64());
    assert!(entry["sequence"].is_u64());
    entry["at"] = Value::Null;
    entry["sequence"] = Value::Null;
  }

  assert_eq!(
    log,
    json!([
      {
        "at": null,
        "key": "harness.reprobe",
        "scope": "global",
        "sequence": null,
        "value": null,
      },
      {
        "at": null,
        "key": "harness.reprobe",
        "scope": "global",
        "sequence": null,
        "value": 10,
      },
    ]),
  );

  assert_eq!(
    config(&["schema"]),
    indoc! {"
      thread.harness\tharness\tclaude-code\tglobal,project\tfree\tThe harness new threads start with.
      harness.{harness}.option.{option}\ttext\t-\tglobal,project\tfree\tThe value new threads give one of the harness's options. Unset, the agent's own default applies.
      harness.reprobe\tminutes\t5\tglobal\tfree\tHow often serve checks every enabled harness again.
    "},
  );
}
