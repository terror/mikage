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

  config(&["schema"])
    .stdout(indoc! {"
      harness.{harness}.args\tlist\t-\tglobal\task\tThe arguments the harness's program starts with, as a JSON array. Unset, the built-in arguments apply.
      harness.{harness}.base\tharness\t-\tglobal\task\tThe built-in harness an added one copies: its driver, program, arguments and environment. Unset, an added harness is a local ACP command.
      worktree.branch-prefix\tbranch-prefix\tmikage\tglobal,project\tfree\tStarts the branch of each new worktree, before a name made from the thread's title. For example, mikage or mikage/ produces mikage/add-search. Leave empty for no prefix.
      worktree.cleanup\tcleanup\t-\tproject\task\tWhether this project's worktrees are cleaned up with the rules for all projects, never, or with its own rules. Unset, the rules for all projects apply.
      worktree.delete-inactive\tdays\t-\tglobal,project\task\tRemove worktrees after their threads have been inactive for this many days. Branches and thread history are kept.
      logs.delete-old\tdays\t30\tglobal\task\tDelete an agent session's logs this many days after it ends. Current logs are kept.
      worktree.delete-merged\tbool\tfalse\tglobal,project\task\tRemove worktrees and their branches once the branch's commits are included in the default branch.
      worktree.delete-unchanged\tbool\tfalse\tglobal,project\task\tRemove worktrees with no commits beyond the default branch. This applies only to settled or archived threads.
      harness.{harness}.enabled\tbool\t-\tglobal\task\tWhether the harness is probed and offered for new work. Unset, built-in harnesses follow their default and added ones are on.
      harness.{harness}.env.{variable}\tvariable\t-\tglobal\task\tAn environment variable the harness starts with. Unset, the built-in value applies, if any.
      harness.{harness}.favorites\tlist\t-\tglobal\tfree\tModels starred in the picker, as a JSON array of model values.
      thread.harness\tharness\tclaude-code\tglobal,project\tfree\tThe harness new threads start with.
      harness.{harness}.hidden\tlist\t-\tglobal\tfree\tModels left out of the picker, as a JSON array of model values.
      worktree.keep\tkeep\tuncommitted\tglobal,project\task\tWhich local changes keep a worktree from being removed: uncommitted changes, edited tracked files, or any local files except node_modules.
      agents.keep-awake\tbool\ttrue\tglobal\tfree\tStop the computer from going to sleep while agents are working, and let it sleep once they finish. Closing a laptop lid still puts it to sleep.
      harness.{harness}.label\ttext\t-\tglobal\tfree\tThe name the app shows for the harness.
      mcp.{server}.args\tlist\t-\tglobal\towner\tThe arguments an MCP server's command starts with, as a JSON array.
      mcp.{server}.command\ttext\t-\tglobal\towner\tThe executable that runs an MCP server over stdin and stdout, a name on PATH or a path. Every new agent session gets the server beside mikage's own.
      mcp.{server}.enabled\tbool\t-\tglobal\towner\tWhether new agent sessions get the MCP server. Unset, they do.
      mcp.{server}.env.{variable}\tvariable\t-\tglobal\towner\tAn environment variable an MCP server's command starts with.
      mcp.{server}.header.{header}\tsecret\t-\tglobal\towner\tA header sent to an MCP server's URL, whose value serve keeps in DATA/secrets.json instead of the event log.
      mcp.{server}.secret.{variable}\tsecret\t-\tglobal\towner\tAn environment variable an MCP server's command starts with, whose value serve keeps in DATA/secrets.json instead of the event log.
      mcp.{server}.url\turl\t-\tglobal\towner\tThe address of an MCP server reached over streamable HTTP. Every new session of an agent that supports it gets the server beside mikage's own.
      harness.{harness}.option.{option}\ttext\t-\tglobal,project\tfree\tThe value new threads give one of the harness's options. Unset, the agent's own default applies.
      harness.{harness}.program\ttext\t-\tglobal\task\tThe executable the harness runs, a name on PATH or a path. Unset, the built-in program applies.
      harness.reprobe\tminutes\t5\tglobal\tfree\tHow often serve checks every enabled harness again.
      harness.{harness}.secret.{variable}\tsecret\t-\tglobal\towner\tAn environment variable the harness starts with, whose value serve keeps in DATA/secrets.json instead of the event log.
      thread.settle-inactive\tdays\t7\tglobal,project\tfree\tMove threads to Settled after this many days without activity. Sending a message brings one back.
      worktree.start-from-remote\tbool\ttrue\tglobal,project\tfree\tUses the latest commit of the base branch's tracked remote branch, even if its name differs. Otherwise uses the same-named branch on origin. Uses your local branch if that remote branch is missing or cannot be fetched.
      text.suggestions\tbool\ttrue\tglobal,project\tfree\tShow a predicted next message in the empty composer after a turn. Tab uses it. Each one is an extra request to the harness that writes titles.
      text.summaries\tbool\ttrue\tglobal,project\tfree\tWhether a small model labels each finished group of agent steps with a short summary.
      text.harness\tharness\t-\tglobal,project\tfree\tThe harness that writes titles, summaries and suggested prompts. Unset, each thread's own harness does. Another vendor's harness sees your prompts, the agent's answers and the titles of tool calls.
      harness.{harness}.text-model\ttext\t-\tglobal,project\tfree\tThe model the harness writes titles, summaries and suggested prompts with. Unset, the harness's default text model applies.
      text.titles\tbool\ttrue\tglobal,project\tfree\tWhether a small model titles new threads from their first prompt.
    "})
    .success();
}
