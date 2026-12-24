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
      worktree.branch-prefix\tmikage\tdefault
      logs.delete-old\t30\tdefault
      worktree.delete-merged\tfalse\tdefault
      worktree.delete-unchanged\tfalse\tdefault
      thread.harness\tcodex\tglobal
      worktree.keep\tuncommitted\tdefault
      agents.keep-awake\ttrue\tdefault
      harness.codex.option.model\tfoo\tglobal
      harness.reprobe\t10\tglobal
      thread.settle-inactive\t7\tdefault
      worktree.start-from-remote\ttrue\tdefault
      text.suggestions\ttrue\tdefault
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

  let harnesses = server.repository.with_file_name("foo.toml");

  fs::write(
    &harnesses,
    "[foo]\nenv = { BAR_KEY = \"baz\" }\nprogram = \"qux\"\n",
  )
  .unwrap();

  config(&["import", harnesses.to_str().unwrap()]).success();

  config(&["get", "harness.foo.program"])
    .stdout("qux\tglobal\n")
    .success();

  config(&["get", "harness.foo.secret.BAR_KEY"])
    .stdout("true\tglobal\n")
    .success();

  config(&["set", "mcp.foo.command", "bar"]).success();

  config(&["set", "mcp.foo.secret.BAZ", "qux"]).success();

  config(&["get", "mcp.foo.secret.BAZ"])
    .stdout("true\tglobal\n")
    .success();

  config(&["set", "mcp.foo.url", "https://foo"])
    .stderr(
      "error: server error: setting `mcp.foo.url` cannot be set while \
      `mcp.foo.command` is: an MCP server has a command or a URL, not both\n",
    )
    .failure();

  let schema = config(&["schema"]).read();

  assert_eq!(
    schema.lines().next(),
    Some(
      "harness.{harness}.args\tlist\t-\tglobal\task\t\
      The arguments the harness's program starts with, as a JSON array. \
      Unset, the built-in arguments apply.",
    ),
  );

  assert_eq!(
    schema
      .lines()
      .map(|line| line.rsplit_once('\t').unwrap().0)
      .collect::<Vec<&str>>(),
    [
      "harness.{harness}.args\tlist\t-\tglobal\task",
      "harness.{harness}.base\tharness\t-\tglobal\task",
      "worktree.branch-prefix\tbranch-prefix\tmikage\tglobal,project\tfree",
      "worktree.cleanup\tcleanup\t-\tproject\task",
      "worktree.delete-inactive\tdays\t-\tglobal,project\task",
      "logs.delete-old\tdays\t30\tglobal\task",
      "worktree.delete-merged\tbool\tfalse\tglobal,project\task",
      "worktree.delete-unchanged\tbool\tfalse\tglobal,project\task",
      "harness.{harness}.enabled\tbool\t-\tglobal\task",
      "harness.{harness}.env.{variable}\tvariable\t-\tglobal\task",
      "harness.{harness}.favorites\tlist\t-\tglobal\tfree",
      "thread.harness\tharness\tclaude-code\tglobal,project\tfree",
      "harness.{harness}.hidden\tlist\t-\tglobal\tfree",
      "worktree.keep\tkeep\tuncommitted\tglobal,project\task",
      "agents.keep-awake\tbool\ttrue\tglobal\tfree",
      "harness.{harness}.label\ttext\t-\tglobal\tfree",
      "mcp.{server}.args\tlist\t-\tglobal\towner",
      "mcp.{server}.command\ttext\t-\tglobal\towner",
      "mcp.{server}.enabled\tbool\t-\tglobal\towner",
      "mcp.{server}.env.{variable}\tvariable\t-\tglobal\towner",
      "mcp.{server}.header.{header}\tsecret\t-\tglobal\towner",
      "mcp.{server}.secret.{variable}\tsecret\t-\tglobal\towner",
      "mcp.{server}.url\turl\t-\tglobal\towner",
      "harness.{harness}.option.{option}\ttext\t-\tglobal,project\tfree",
      "harness.{harness}.program\ttext\t-\tglobal\task",
      "harness.reprobe\tminutes\t5\tglobal\tfree",
      "harness.{harness}.secret.{variable}\tsecret\t-\tglobal\towner",
      "thread.settle-inactive\tdays\t7\tglobal,project\tfree",
      "worktree.start-from-remote\tbool\ttrue\tglobal,project\tfree",
      "text.suggestions\tbool\ttrue\tglobal,project\tfree",
      "text.summaries\tbool\ttrue\tglobal,project\tfree",
      "text.harness\tharness\t-\tglobal,project\tfree",
      "harness.{harness}.text-model\ttext\t-\tglobal,project\tfree",
      "text.titles\tbool\ttrue\tglobal,project\tfree",
    ],
  );
}
