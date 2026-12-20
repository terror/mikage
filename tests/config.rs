use super::*;

#[test]
fn config() {
  let server = Server::new();

  let config = |args: &[&str]| server.cli("config").args(args);

  config(&["get", "thread.harness"])
    .stdout("claude-code\tdefault\n")
    .success();

  config(&["set", "thread.harness", "codex"]).success();

  config(&["set", "harness.codex.option.model", "foo"]).success();

  config(&["set", "harness.reprobe", "10"]).success();

  config(&["set", "text.titles", "false"]).success();

  config(&["get", "thread.harness"])
    .stdout("codex\tglobal\n")
    .success();

  config(&["list"])
    .stdout(indoc! {"
      thread.harness\tcodex\tglobal
      harness.codex.option.model\tfoo\tglobal
      harness.reprobe\t10\tglobal
      text.summaries\ttrue\tdefault
      text.titles\tfalse\tglobal
    "})
    .success();

  config(&["unset", "harness.reprobe"]).success();

  config(&["get", "harness.reprobe"])
    .stdout("5\tdefault\n")
    .success();

  config(&["set", "harness.reprobe", "foo"])
    .stderr(
      "error: server error: setting `harness.reprobe` must be a whole number \
      of minutes from 1, not `foo`\n",
    )
    .failure();

  assert_eq!(
    scrub(
      config(&["log", "--json", "harness.reprobe"]).json(),
      &["at", "sequence"],
    ),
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

  config(&["schema"])
    .stdout(indoc! {"
      thread.harness\tharness\tclaude-code\tglobal,project\tfree\tThe harness new threads start with.
      harness.{harness}.option.{option}\ttext\t-\tglobal,project\tfree\tThe value new threads give one of the harness's options. Unset, the agent's own default applies.
      harness.reprobe\tminutes\t5\tglobal\tfree\tHow often serve checks every enabled harness again.
      text.summaries\tbool\ttrue\tglobal,project\tfree\tWhether a small model labels each finished group of agent steps with a short summary.
      text.harness\tharness\t-\tglobal,project\tfree\tThe harness that writes titles and summaries. Unset, each thread's own harness does. Another vendor's harness sees the first prompt and the titles of tool calls.
      harness.{harness}.text-model\ttext\t-\tglobal,project\tfree\tThe model the harness writes titles and summaries with. Unset, the harness's default text model applies.
      text.titles\tbool\ttrue\tglobal,project\tfree\tWhether a small model titles new threads from their first prompt.
    "})
    .success();
}
