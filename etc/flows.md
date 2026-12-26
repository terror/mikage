Flows
=====

This file lists every user-facing feature and end-to-end flow mikage has today,
the behaviour each one guarantees, and how to check it. Every flow has a stable
id, such as `thread.create`, that tests, commits and pull requests can cite. A
change that alters a behaviour listed here updates its entry in the same commit;
a new feature adds one.

Sections: [Verification layers](#verification-layers) ·
[Server and storage](#server-and-storage) ·
[Command line](#command-line) ·
[Projects](#projects) ·
[Threads](#threads) ·
[Runs and streaming](#runs-and-streaming) ·
[Harnesses and models](#harnesses-and-models) ·
[Approvals and questions](#approvals-and-questions) ·
[Delegation and tasks](#delegation-and-tasks) ·
[Automations](#automations) ·
[MCP tools](#mcp-tools) ·
[Worktrees and diffs](#worktrees-and-diffs) ·
[Desktop app](#desktop-app)

Each entry has:

- **Behaviour**: what a user or agent can observe: inputs, outputs, state
  changes and error messages, quoted verbatim where the code has them.
- **Verify**: the CLI commands, protocol messages or UI script steps that
  exercise the flow.
- **Coverage**: the existing tests that exercise it, as `path::test`, or none.
  Flows with none, or with their riskiest path untested, are listed under
  [coverage debt](roadmap.md#coverage-debt) in the roadmap.

Verification layers
-------------------

1. **unit**: white-box tests inside the crates, run with `cargo nextest run
   --workspace` (CI runs them on Linux and macOS). Orchestrator tests use
   `Fixture` in `crates/mikage-orchestration/src/fixture.rs`, whose harnesses
   `foo` and `bar` run the fake agent below and `auth` runs it failing
   `session/new` as not signed in. `Fixture::wait` waits on state with a 5
   second deadline, and dropping a `Fixture` checks that replaying the event
   log reproduces the live state. In debug builds every orchestrator commit
   also checks `State::check`. UI tests drive `State` and `view::key` directly
   or through `rune::Runtime`, seeded from the scenes in
   `crates/mikage-ui/src/scene.rs`.
2. **e2e**: the `integration` test binary in the root crate's `tests/` directory
   (part of `just test` and CI). `Server` in `tests/server.rs` creates a temporary data
   directory and git repository, starts the real `mikage serve` on port 0
   (`Server::restart` kills it and starts it again on the same address), and
   drives it with the `mikage` CLI. It sets `MIKAGE_HARNESSES` to a
   `harnesses.toml` that points every built-in harness, and its `text`
   command, at the fake agent, and puts a `caffeinate` that does nothing on
   `PATH`.
3. **UI script**: the desktop app run headlessly, `mikage-desktop --realtime --script
   FILE.json`, optionally with `--video OUT.mp4` and `--tree OUT.json`, against
   a live server. `tests/ui.rs` does this through `Server::ui` and reads the
   `--tree` output with `Tree::texts(KEY)`. These tests are slow, so only the
   `e2e` nextest profile runs them; run them locally with `just e2e`, which
   builds `mikage-desktop` first. They do not run in CI. An event that names a
   key waits for it, and `UiScript::hold` keeps the app open until
   `Server::release`.

### Fake agent

The fake ACP agent is the `fake` module of `mikage-provider-acp`, built only
with that crate's `fake` feature. `tests/fake_agent.rs` makes it a program, the
example `fake-agent`, which the e2e and UI layers point harnesses at. `cargo
nextest run --workspace` and `-p mikage` build it; `cargo build --example
fake-agent` builds it alone. `Fixture` and the ACP adapter tests run it as a task
in the test's process, over in-memory pipes (`Fake::acp`). It answers
`initialize`, `session/new` (reporting a `select` option `foo` with values `foo` and `baz`),
`session/load` (replaying a message `history` and the slash command `foo`),
`session/set_config_option` and `session/cancel`, and logs each method it
receives to stderr. `FAKE_AGENT_INITIALIZE` replaces its `initialize` result,
`FAKE_AGENT_ERROR` makes `session/new` fail with that error, and
`FAKE_AGENT_MODES` makes `session/new` report it as session modes (an ACP
`modes` object) instead of config options (answering `session/set_mode`).
`FAKE_AGENT_CATEGORY` gives option `foo` that category.
`FAKE_AGENT_IGNORE=VALUE` makes it never answer a `session/set_config_option`
that sets that value.
`FAKE_AGENT_AUTH=PATH` makes it a signed-out agent until `PATH` exists: its
`initialize` advertises `auth/status` and the sign-in methods `foo` (agent) and
`baz` (terminal, argument `login`), `auth/status` answers `unauthenticated`, or
`authenticated` with the accounts `bar` and `foo` (active), `session/new` fails
with `auth_required`, and `authenticate`, or running it with the argument
`login`, creates `PATH`; an `authenticate` that cannot create `PATH` fails
with `foo`. A method it does not know gets the JSON-RPC error `Method not
found`; an unknown setting, argument or notification makes it exit 1. The
last text of the prompt picks what it does:

| Prompt | Agent does |
| --- | --- |
| `foo`, `bar`, `baz`, `<task_result ...`, `Continue where you left off.` | message `bar`, `end_turn` |
| anything else | answers the prompt with the JSON-RPC error `` unknown scenario `PROMPT` `` |
| `wait` | message `wait`, then holds until `session/cancel`, answering `cancelled` |
| `wake [once\|hold\|stuck]` | message `bar`, `end_turn`; the next `session/set_config_option` then makes it work unprompted: background command `baz` in the list of running work from the prompt until then, a late update for tool call `bar`, a notice without a message id, finished work named `baz` if the session asked for it, `bar` written to `foo` in its working directory and a finished `Read foo`. `once` (the default) adds message `woken` and a session cost of 0.50 USD, which ends it; `hold` waits for `session/cancel`, then sends message `stopped` and the cost; `stuck` ignores it |
| `hang FIFO` | opens FIFO, starts `sleep 60` holding it too, writes `hang` to it, then waits for that child without reading its input; FIFO reaches its end once both are gone |
| `ask [TEXT]` | message `ask`, permission `bar` with options `allow` and `reject`; ends `end_turn` for `allow`, `refusal` for `reject`, `cancelled` when declined. With TEXT, asks a second permission at once, then message TEXT, and ends after both answers |
| `late` | message `late`, then on `session/cancel` asks permission `bar`; ends `cancelled` once declined |
| `expire` | permission `bar`, then `end_turn` without waiting |
| `tool` | writes `bar` to `foo` in its working directory, reports an edit tool call with the diff, `end_turn` |
| `steps` | three finished read tool calls (`Read foo`, `Read bar`, `Read baz`), message `foo`, one more (`Read qux`), `end_turn` |
| `commands` | reports slash command `foo` described `bar`, `end_turn` |
| `config` | reports option `foo` set to `foo`, `end_turn` |
| `mode MODE` | reports the current mode as MODE, `end_turn` |
| `option` | message of option `foo`'s current value, `end_turn` |
| `echo` | one message of every text block of the prompt joined by spaces, `end_turn` |
| `flood N` | N messages `bar`, `end_turn` |
| `link [TEXT]` | one message of every `resource_link` URI of the prompt joined by spaces, `end_turn` |
| `crash` | message `bar`, then exits |
| `fail` | answers the prompt with the JSON-RPC error `foo` |
| `fault` | message `fault`, then on `session/cancel` answers the prompt with the JSON-RPC error `foo` |
| `retry` | the raw `api_retry` message (attempt 1 of 3, HTTP 529 `overloaded`, 2000.5 ms) if the session asked for raw messages, then messages `bar` and `baz`, `end_turn` |
| `exhaust` | the same `api_retry` message, message `bar`, then answers the prompt with the JSON-RPC error `foo` |
| `reconnect` | two `session_info_update`s carrying a Codex error that will be retried (`Reconnecting... 2/5` with details `foo`, then `Waiting`), message `bar`, `end_turn` |
| `limit [TIME]` | answers the prompt with the JSON-RPC error `-32003` (quota exceeded) and message `foo`, resetting at TIME |
| `stuck` | message `stuck`, then ignores `session/cancel`; the turn ends only with its session |
| `mcp TOOL` | calls TOOL on the mikage MCP server it was given, answers with the result text |
| `servers` | one message of the other MCP servers it was given, as JSON, `end_turn` |
| `quota` | pushes the same `quota/status_update` twice (pool `foo`, meter `bar` 1% used of a five-hour window), then 2% used, then message `bar` and `end_turn` |
| `compact` | when the client advertised `session.compaction`: context `53000` of `200000`, compaction `foo` in progress, the raw `compact_boundary` message (53000 tokens before, 8000 after) if the session asked for raw messages, the compaction completed, context `8000` of `200000`, message `bar`, `end_turn`; otherwise only `end_turn` |
| `usage [COST]` | reports context `53000` of `200000` and, with COST, a running session cost of COST USD, message `bar`, then `end_turn` with usage of 2 input, 4 output, 8 cache read and 16 cache write tokens (30 in all) for model `foo` |

Run with the first argument `text`, it is a one-shot text command instead: it
reads the prompt from stdin and prints `{"title":"Foo bar"}`, or
`{"summaries":["Foo 1",...]}` with one entry per `Group N` line, or
`{"model":"MODEL"}` (the `--model` argument) when the prompt has the word
`model`. The word `fail` makes it print `foo` to stderr and exit 1, and
`hang` makes it never answer. `--output-last-message PATH` writes the reply
to PATH instead.

The fake Pi is the `fake` module of `mikage-provider-pi`, built only with that
crate's `fake` feature. It speaks RPC mode in memory (`Fake::pi`) for the Pi
adapter tests and the `Fixture` tests of native steering. `--version` prints
`1.2.3`. `FAKE_PI_MODEL` is its model, `foo` when unset, none when empty. An
unknown command, argument or `steer` makes it exit 1. The text of a `prompt`
picks what it does, and all but `ask`, `fault`, `late`, `wait` and `write` then
settle:

| Prompt | Pi does |
| --- | --- |
| `foo`, `bar`, `baz` | streams `bar` |
| anything else | rejects the prompt with `` unknown scenario `PROMPT` `` |
| `/foo` | answers `handled` once a `steer` is queued; rejects the prompt with `foo` if aborted first |
| `ask` | streams `ask`, opens a `confirm` dialog and settles when it is answered |
| `compact` | starts a compaction and ends it with 53000 tokens before and an estimated 8000 after, then streams `bar` |
| `echo` | streams the whole prompt |
| `error`, `length` | ends the message with that stop reason, `error` with the message `bar` |
| `exhaust` | ends a message with `error`, starts retry 1 of 3 (2000 ms, `foo`), does both again as retry 2, ends a third message with `error` and ends the retry as failed with `bar` |
| `fault` | streams `fault` without answering the prompt, and rejects it with `foo` once aborted |
| `late` | streams `late` and, once aborted, opens a dialog and settles when it is answered |
| `model` | streams the current model id |
| `retry` | ends a message with `error`, starts retry 1 of 3 (2000 ms, `foo`), streams `bar`, ends a message with `stop` and ends the retry as successful; then does it all again without streaming |
| `tool` | runs `read` on `foo`, with result `bar` |
| `usage` | streams `bar`, ends the message with the current model and usage of 2 input, 4 output, 8 cache read, 16 cache write and 1 reasoning tokens costing 0.5 |
| `wait` | streams `wait` and holds until `abort` |
| `wake` | streams `bar`, settles, then starts again unprompted and streams `woken` |
| `write` | opens the `confirm` dialog the extension opens before a tool call, streams `bar` if it is confirmed, and settles when it is answered |

A `steer` of `foo`, `bar`, `baz` or `wait` is queued and read at once, with a
`queue_update` for each, and then does what the prompt does. `hold` stays
queued. `ask` opens a dialog and is read once it is answered.

The fake `gh` is `FakeGh` in `mikage-orchestration`, built only for tests and
with that crate's `fixture` feature. It is signed in to `github.com` only,
answers the exact commands mikage runs, and remembers the pull request it
created; any other command exits 1 with `` unknown command `gh COMMAND` ``.
`Fixture` tests give it to the orchestrator in memory. `tests/fake_gh.rs` makes
it a program, the example `fake-gh`, which `Server::new` puts on `PATH` as `gh`
and which keeps its pull request in the file `FAKE_GH` names.

### e2e setup

Verify blocks for the server and CLI assume a setup like the one `Server::new`
builds: `MIKAGE_HARNESSES` names a `harnesses.toml` that points the built-in
harness names at the fake agent (see `server.harness-config`).

```sh
cargo build --example fake-agent
AGENT=$PWD/target/debug/examples/fake-agent
DATA=$(mktemp -d) REPO=$(mktemp -d) ADDR=127.0.0.1:7399
git -C $REPO init -q
git -C $REPO -c user.name=foo -c user.email=foo@bar \
  commit -q --allow-empty -m foo
for h in antigravity claude-code codex cursor fx kiro opencode pi; do
  printf '[%s]\nprogram = "%s"\ntext = { program = "%s", args = ["text"] }\n' \
    $h $AGENT $AGENT
done > $REPO.toml
MIKAGE_HARNESSES=$REPO.toml mikage --data $DATA serve --address $ADDR &
t() { mikage --data $DATA thread --server $ADDR "$@"; }
```

The CLI prints errors as `error: MESSAGE` followed by one `       └─ SOURCE`
line per cause, and exits 1. An error the server returns reads `error: server
error: MESSAGE`.

### UI script setup

The app connects to `MIKAGE_ADDRESS` (default `127.0.0.1:7271`) using the token
in `MIKAGE_DATA` (default the platform data directory joined with `mikage`). It
keeps a server whose `hello` build matches the modification time of the
`mikage` binary next to `mikage-desktop`. A server of another build that the app
started itself is shut down and replaced by
`mikage --data $MIKAGE_DATA serve --address $MIKAGE_ADDRESS`; one started by
hand is left running behind a notice (see `app.connect`). Start the server from
the same `target` directory, or let the app start it:

```sh
MIKAGE_DATA=$DATA MIKAGE_ADDRESS=$ADDR target/debug/mikage-desktop \
  --realtime --script flow.json --tree flow.tree.json --video flow.mp4
```

A script is a JSON array of timed steps that target element keys:

```json
[
  {"t": 0.5, "type": "tap", "key": "thread-ID"},
  {"t": 0.8, "type": "tap", "key": "composer"},
  {"t": 1.0, "type": "type", "text": "foo"},
  {"t": 1.3, "type": "key", "name": "Enter"},
  {"t": 1.6, "type": "move", "key": "thread-ID"},
  {"t": 2.0, "type": "key", "name": "k", "cmd": true}
]
```

`tap` presses an element, `double-click` and `secondary-click` click it those
ways, `move` hovers it, `drag` pulls it by `dx` and `dy` over `dur` seconds,
`type` enters text into the focused field, and `key` presses a named key (`Enter`, `Escape`, `Up`, `Down`, `Tab`,
`Backspace` or a character); `"cmd": true` is Command on macOS, `"shift": true`
adds Shift and `"alt": true` adds Option. `--duration SECONDS` ends the run and
`--size 1280x720` sets the window. Keys that embed ids, such as `thread-ID` or `approval-ID`, are read
from an earlier `--tree` dump or from `t list --json`. Assertions read the
`--tree` output. `--scene NAME` starts the app from a seeded scene with no
server. The scenes are the functions listed in `scene::SCENES` in
`crates/mikage-ui/src/scene.rs`, each named after its function, with `-` for
`_`, such as `approval`, `demo`, `inspector` and `welcome`. A scene lists the same
rows in the same order every time it is built
(`crates/mikage-ui/src/scene.rs::deterministic`). `MIKAGE_THEME=ID`
shows any scene under a built-in theme (`app.settings`), such as `moss`; the scene
still takes its mode from `--theme dark` or `--theme light`.

A run against a server asks GitHub for the latest release like any launch
(`app.settings.about`). `{"update-check": "manual"}` in
`$MIKAGE_CONFIG/settings.json` keeps it off the network, which is how
`Server::new` starts the app. Scenes and the demo never ask, and no run
with `MIKAGE_CONFIG` or `MIKAGE_DATA` set can update the app (`app.update`).

Server and storage
------------------

**`server.serve`** Start the control plane.

Behaviour:

- `mikage serve` opens the data directory (`--data DIR`, else `MIKAGE_DATA`,
  else the platform data directory joined with `mikage`), creates `DIR/logs`, opens
  `DIR/mikage.redb`, loads harnesses (`server.harness-config`), starts probing
  every harness (`harness.probe`), binds the MCP listener (`mcp.listener`) and
  the WebSocket server, then prints to stderr `listening on ws://ADDRESS` and
  `serving MCP on http://127.0.0.1:PORT/mcp`.
- `--address` falls back to `MIKAGE_ADDRESS`, then `127.0.0.1:7271`;
  `--mcp-address` defaults to
  `127.0.0.1:0` (any free port). A taken address fails with `` error: failed to
  bind `ADDRESS` ``.
- Both addresses must be loopback: `127.0.0.0/8`, `[::1]`, or an IPv4 loopback
  address mapped into IPv6, which is served as the IPv4 one. The token travels
  unencrypted, so `serve` refuses any other address before it opens the data
  directory, with `` refusing to listen on `ADDRESS`, which other machines can
  reach: use a loopback address such as `127.0.0.1` ``.
- The server holds a lock on `DIR/mikage.redb` while it runs, so a second
  `serve` on the same data directory waits up to 2 seconds for it, in case the
  server that holds it is exiting, then fails with `` error: another mikage
  server is using `DIR/mikage.redb` `` instead of sharing the log.
- The build fingerprint sent in the `hello` message (`server.auth`) is the
  modification time, in nanoseconds, of the running `mikage` executable.

Verify:

```sh
mikage --data $DATA serve --address $ADDR 2> serve.log &
grep 'listening on ws://127.0.0.1:7399' serve.log
```

Coverage:

- `tests/thread.rs::lifecycle` and every e2e test start `serve` with `--address`
  and `--mcp-address` and wait for `serving MCP on`; the default addresses and
  `failed to bind` have none
- `crates/mikage-protocol/src/loopback.rs::from_str` (which addresses are
  refused)
- `crates/mikage-storage/src/store.rs::lock` (the data directory lock, and the
  wait for it)

**`server.auth`** Authenticate WebSocket clients.

Behaviour:

- On first start the server creates `DIR/token`, and `DIR` if it is missing:
  32 lowercase hex characters, mode `0600`. Later runs reuse it, trimming
  whitespace. It is written to a temporary file and renamed into place, so a
  client never reads a partial one.
- Clients only read the token. The CLI and the app find the server and the
  token the same way (`mikage-client`): a flag, then `MIKAGE_ADDRESS` and
  `MIKAGE_DATA`, then the defaults above. A CLI client command run before any
  server fails with `` error: failed to read server token `DIR/token`: is
  `mikage serve` running? `` and creates nothing.
- The handshake must carry `Authorization: Bearer TOKEN`; otherwise it is
  rejected with HTTP 401. A connection that has not finished its handshake
  after 30 seconds, twice the heartbeat, is closed; the server logs `error:
  connection from ADDRESS: websocket handshake timed out`.
- After an accepted handshake the server's first message is
  `{"type":"hello","build":FINGERPRINT,"pid":PID,"version":VERSION}`: the
  build fingerprint (`server.serve`), the server's process id and its package
  version. `Client::connect` waits for it within the handshake timeout and
  fails with `` expected hello from `ADDRESS` `` if anything else comes
  first. When nothing accepts the connection it fails with `` failed to
  connect to `ADDRESS`: is `mikage serve` running? ``, followed by the
  OS error once.

Verify: connect with no header and expect 401; connect with the token and read
the `hello`. In e2e, `t list` succeeding proves the CLI read the same token.

Coverage:

- `tests/thread.rs::lifecycle` (the CLI, given only `MIKAGE_ADDRESS` and
  `MIKAGE_DATA`, reads the token the server wrote)
- `tests/thread.rs::token` (a client with no token fails and writes none)
- `crates/mikage-server/src/server.rs::unauthorized`
- `crates/mikage-server/src/server.rs::heartbeat` (a connection that never
  starts the handshake is closed, paused time)
- `crates/mikage-server/src/server.rs::shutdown` (asserts the `hello`, as every
  server test's connection does)
- `crates/mikage-server/src/token.rs::load_or_generate`
- `crates/mikage-client/src/client.rs::client` (sends the bearer header and
  reads the `hello`)
- `crates/mikage-client/src/client.rs::unreachable`

**`server.commands`** Run commands over the WebSocket.

Behaviour:

- A client sends `{"type":"command","id":N,"command":{...}}`.
  Commands on one connection run concurrently, and each runs to its end even
  if the connection drops. Success answers
  `{"type":"response","id":N,"response":{...}}`; failure answers
  `{"type":"error","id":N,"message":"..."}` with the error's display text
  followed by each underlying cause, separated by `: `, for example
  ``failed to invoke `git status`: No such file or directory (os error 2)``.
- Every command and its fields are in `crates/mikage-protocol/src/command.rs`;
  each is described under its flow.
- A message that does not parse but has a numeric `id`, such as a command
  this server does not know, is answered with
  `{"type":"error","id":N,"message":"failed to deserialize client message:
  CAUSE"}` and the connection stays open. One without an `id` closes the
  connection; the server logs `error: connection from ADDRESS: failed to
  deserialize client message`.
- A connection that cannot be accepted, such as when the process is out of file
  descriptors, is logged and the server keeps running; so does the MCP listener.

Verify: covered through the CLI flows; the raw protocol is exercised by the unit
test below.

Coverage:

- `crates/mikage-server/src/server.rs::disconnect` (a command outlives its
  connection)
- `crates/mikage-server/src/server.rs::rpc` (also a message that does not
  parse)
- `crates/mikage-protocol/src/client_message.rs::serialization`
- `crates/mikage-protocol/src/server_message.rs::serialization`

**`server.machine`** Report how busy the server's machine is.

Behaviour: `machine` answers the host name up to its first `.`, the number of
cores, the share of CPU in use since the last request, and the used and total
bytes of memory and of the disk that holds the data directory. Nothing is
recorded in the log.

Verify: the protocol `machine`; in the app, `app.details`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::machine`

**`server.subscribe`** Replay and follow the event log.

Behaviour:

- `{"type":"subscribe","id":N,"after":K}` sends every stored event with sequence
  greater than K (all when `after` is null) as `{"type":"event",...}` with
  `sequence` and `at` (unix milliseconds), then one `{"type":"tail",...}` per
  run that is streaming (the transcript so far) and one
  `{"type":"setup-tail",...}` per thread whose setup command has printed
  (`worktree.setup`), then
  `{"type":"response","id":N,"response":{"type":"done"}}`.
- After that it forwards new events, `{"type":"update",...}` messages (one
  per agent stream delta, see `run.stream`) and `setup-tail` messages as
  they happen, in the order the server produced them, so a run's updates
  arrive before its `run-completed`.
- A subscriber that falls more than 1024 events and updates behind is
  disconnected, as is a connection whose socket stops reading: each
  connection queues at most 1024 outgoing messages, and a live event or
  update that finds the queue full drops the connection (the server logs
  `error: connection from ADDRESS: client fell behind`).
- The server sends every connection a WebSocket ping every 15 seconds. The
  `mikage-client` `Client` treats a connection that delivers no frame for 30
  seconds, or a handshake that takes longer (``timed out connecting to
  `ADDRESS```), as dead: it closes it, fails pending requests with `connection
  closed` and ends its notifications, so a half-open socket after sleep or a
  network change, or a stopped server, drops like a closed one.
- `Subscription` in `mikage-client` (used by the app and `thread watch`)
  reconnects when the connection drops and resubscribes with `after` set to
  the last event it applied. It skips events it already applied and, on a gap
  in `sequence`, drops the connection and resubscribes, so consumers see every
  sequence once and in order. A failed reconnect reports `Disconnected`, then
  retries after 1 second, doubling up to 30 seconds, and only to a server of
  the same build as the one it expects (the app's own, or else the first server
  it reached). A server of another build reports `Mismatch`, `Newer` or
  `Older` by comparing fingerprints, and retrying continues; each change
  between connected, `Disconnected` and `Mismatch` is reported once.

Verify: `t watch --json THREAD` prints `tail`, `event` and `update` lines; a
second `t list` after a run shows the same state.

Coverage:

- `tests/thread.rs::lifecycle` (every CLI command replays the log)
- `crates/mikage-client/src/subscription.rs::lag` (a subscriber 1100 events
  behind is disconnected and resumes with no gap or duplicate)
- `crates/mikage-client/src/subscription.rs::gap` (a gap resubscribes after
  the last applied event; duplicates are skipped)
- `crates/mikage-client/src/subscription.rs::backoff` (the retry delay doubles
  up to 30 seconds)
- `crates/mikage-client/src/subscription.rs::mismatch` (a reconnect to a newer
  build reports `Mismatch(Newer)`)
- `crates/mikage-protocol/src/skew.rs::new` (fingerprints compare as numbers)
- `crates/mikage-server/src/server.rs::lag` (a connection that never reads is
  dropped)
- `crates/mikage-server/src/server.rs::heartbeat` (pings every interval, paused
  time)
- `crates/mikage-client/src/client.rs::heartbeat` (a ping keeps the connection;
  2 intervals of silence end it, paused time)
- `crates/mikage-client/src/client.rs::connect_timeout` (a server that accepts
  and never answers the handshake)
- `crates/mikage-server/src/server.rs::rpc` (replay after a sequence, then live)
- `crates/mikage-server/src/server.rs::ordered` (updates before `run-completed`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::subscribe`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session` (tails and updates)

**`server.receipts`** Make retried commands idempotent.

Behaviour:

- The tools that take a `request_id` (`commit_changes`, `create_automation`,
  `create_pull_request`, `delegate_task`, `send_message`) turn it into a command
  id, and such a command is executed once. Repeating it with the
  same id, even while the first is still running, returns the stored response
  without running it again: the receipt is stored in the same transaction as
  the command's events, and a second commit with it is refused.

Verify: call `delegate_task` twice with the same `request_id`; both results name
the same task and `t list` shows one child thread.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::receipts`
- `crates/mikage-storage/src/store.rs::receipt`
- `crates/mikage-tools/src/delegate_task.rs::delegate` (same `request_id` twice)

**`server.shutdown`** Stop the server from a client.

Behaviour: `{"type":"shutdown","id":N}` is answered with `done` and the server
stops accepting connections and exits `serve`. The desktop app uses this to
replace a stale server (`app.connect`). However it stops, the server first
answers the commands it was sent, for up to a second, and closes each
connection.

Verify: send `shutdown`; the `serve` process exits 0.

Coverage:

- `crates/mikage-server/src/server.rs::shutdown` (a command still running is
  answered)
- `tests/restart.rs::full_disk`

**`server.recover`** Restart without losing state.

Behaviour:

- Every state change is an event in `DIR/mikage.redb`; restarting replays them.
- On open, runs still `running` fail with `server restarted`, pending approvals
  expire with reason `server restarted`, and running sessions end. Queued runs
  stay queued, and a paused queue stays paused (`run.resume`). Anything pending
  that no effect is left to finish (a queued run, a worktree being added or set
  up, a commit, a cleanup), which logs from older versions can hold, fails with
  `server restarted` too.
- Effects (`worktree.add`, `worktree.remove`, turn starts) that were in flight
  go back to pending and run again, so a thread created just before a crash
  still gets its worktree. Nothing runs until the MCP tools are being served,
  so the agent of a turn that was queued has them.
- `serve` starts every harness process (ACP agents, pi and text commands) in
  its own process group, held open by a watchdog `sh` that reads a pipe from
  `serve`. When `serve` exits for any reason, `SIGKILL` included, the pipe
  closes and the watchdog ends the group: `SIGTERM`, then `SIGKILL` once the
  group is empty or a second has passed. That second lets Claude Code stop the
  background commands it runs in groups of their own. Ending a session ends its
  group the same way.
- Once a write to `DIR/mikage.redb` fails, for example because the disk is full,
  nothing more can be recorded, so within a second `serve` exits 1 with
  `error: the database can no longer be written: free some disk space or check
  the disk, then start mikage again`, which the app shows (`app.connect`).
- When a part of the server that must keep running stops by itself (a panic in
  the effect loop, the schedule, the cleanup sweep or the follow-up of ended
  runs), `serve` exits 1 with `error: a part of the server stopped
  unexpectedly: start mikage again; its log has the details`. A panic in one
  effect fails that effect with `effect panicked`, and the thread goes on.

Verify: `t send $THREAD ask`, kill `serve` while the approval waits, restart
it, then `t show THREAD` ends with `[failed: server restarted]` and no
approval line. `mkfifo held; cat held &`, `t send $THREAD "hang $PWD/held"`,
`kill -9` `serve`; `cat` prints `hang` and ends, so nothing holds `held`.

Coverage:

- `tests/restart.rs::full_disk`
- `tests/restart.rs::restart` (state survives a restart and the thread takes new
  runs)
- `tests/restart.rs::tools` (a queued run's agent has its MCP tools)
- `tests/restart.rs::watch` (a run in flight fails with `server restarted`)
- `tests/restart.rs::restart_mid_approval` (a run and approval in flight)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::recover`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::effect_panic`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::crash_commit` (a panic while
  recording ends the effect loop)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::effects_resume_after_restart`
  (a paused run's turn does not start)
- `crates/mikage-storage/src/store.rs::reopen`
- `tests/restart.rs::orphans` (`SIGKILL` mid-run leaves no agent process)
- `crates/mikage-provider/src/child_process.rs::group`
- `crates/mikage-provider/src/child_process.rs::kill` (a process may clean up; one
  that ignores `SIGTERM` is killed)
- `crates/mikage-provider/src/process_group.rs::drop`

**`storage.integrity`** Reject invalid events and other schemas.

Behaviour:

- Every event is applied to the state before it is written; when one does not
  apply, or the write fails, none of its commit's events are stored, the state
  is restored to what the log holds, and the command fails with the error,
  for example ``thread `ID` is closed`` or ``session `ID` has a running run``.
- A new database gets the current schema version, the number of migrations in
  `migrations::MIGRATIONS`. An older database is migrated forward on open: each
  migration past its version rewrites stored events or effects as JSON, all in
  the write transaction that reads the version and sets the new one, so a
  failed migration changes nothing. A row a migration leaves as it was is not
  written again. A newer database fails to open with
  ``database `PATH` has schema version `N`, but this mikage reads up to `M`:
  upgrade mikage``, and a file without a version with ``database `PATH` has
  no schema version: remove it to start over``.
- `crates/mikage-orchestration/fixtures/vN.jsonl` holds a sample of every
  stored event, effect and kept response, and of every variant of the enums
  inside them, as written at version N. A shape that differs
  from the current version's fixture fails until a migration bumps the version
  and `just bless` writes the new fixture in place of the old one. Every
  migration has its own name, so two branches that each add one conflict
  instead of merging into a single entry. `just bless` also adds new names to
  `crates/mikage-storage/fixtures/migrations.txt`, and a name already there
  cannot move, change or go.
- In debug builds, after every orchestrator commit `State::check` asserts that
  no approval is pending outside a running run of its session and that no
  thread has two running runs; a violation panics with `commit broke an
  invariant: MESSAGE`.

Verify: unit only.

Coverage:

- `crates/mikage-storage/src/store.rs::invalid_events_are_not_persisted`
- `crates/mikage-storage/src/store.rs::migrate` (also a newer version)
- `crates/mikage-storage/src/migration.rs::names` (no name is used twice, and
  the blessed ones keep their place)
- `crates/mikage-storage/src/store.rs::schema_version_missing`
- `crates/mikage-orchestration/src/formats.rs::formats`
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `crates/mikage-protocol/src/state/tests.rs::check`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::replay` (replaying the log
  reproduces the live state; every `Fixture` checks it when dropped)

**`server.effects`** Run side effects in order, with retries.

Behaviour:

- Worktree creation, worktree removal and turn starts are queued in an outbox.
  Effects for one thread run one at a time in the order queued; effects for
  different threads run concurrently. A turn's effect lasts until the run ends,
  so a thread's runs never overlap. Generated text (`thread.title`,
  `run.summaries`, `run.suggestion`) runs in one lane of its own, shared by
  every thread, one request at a time, and is not retried. Clones
  (`project.clone`) run in another, one at a time, so a long clone never holds
  up generated text.
- Worktree effects are retried up to 5 attempts, waiting 100 ms doubled per
  attempt; each retry runs as soon as its wait ends. A final failure marks the
  worktree failed with the error text and its causes (`worktree.add`).
- A turn start is not retried: its run fails with the error text, for example ``
  `auth` is not signed in `` or ``worktree for thread `ID` failed: MESSAGE``.
- An effect's final failure is also logged to standard error. An effect that
  has settled leaves the outbox and is not kept.
- An effect's outcome is recorded as events when it settles. An event the state
  no longer accepts by then, such as a fork's changed files when the fork was
  closed while its worktree was being added, is logged to standard error and
  left out; the rest of the outcome is recorded. Whatever that leaves pending
  with no effect left to finish it (a worktree, a commit, a clone, a cleanup,
  queued runs) fails with the rejection's message, such as a clone whose
  project was removed before it was recorded: `` project `ID` not found ``.

Verify: send two prompts to one thread; the second stays `queued` until the
first ends (`run.queue`).

Coverage:

- `crates/mikage-storage/src/store.rs::outbox`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::retry`
- `crates/mikage-orchestration/src/effect.rs::lane`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::title` (while a clone
  waits)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::queue`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::unauthenticated`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::retry` (counts the attempts;
  the failure keeps the cause)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fork` (a fork closed
  while its worktree is added still gets it recorded)
- `crates/mikage-orchestration/src/log.rs::settle` (a clone whose outcome is
  rejected fails)
- `crates/mikage-orchestration/src/timing.rs::backoff`
- `tests/thread.rs::concurrent` (four threads at once, two runs in one)

**`server.keep-awake`** Keep the computer awake while agents work.

Behaviour:

- On macOS, `serve` runs `caffeinate -i` while at least one run is running, so
  the computer does not go to sleep, and ends it once none is. A run that waits
  for an approval still counts. Closing a laptop lid still puts it to sleep.
  The app does not need to be open. On other platforms it does nothing.
- `agents.keep-awake` (default `true`, global only; `settings.configure`) turns
  it off. Turning it off or on takes effect at once, also while runs are
  running.
- `caffeinate` runs in a process group like a harness's (`server.recover`), so
  it ends with `serve`, `SIGKILL` included.
- If `caffeinate` cannot start, `serve` logs `error: failed to keep the computer
  awake: ERROR` and runs go on.

Verify: `t send $THREAD wait`; `pgrep -P PID caffeinate`, with the PID of
`serve`, prints one process and `pmset -g assertions` lists it, until `t cancel
$THREAD` or `mikage config set agents.keep-awake false`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::keep_awake` (one hold for
  overlapping runs, released when the last one ends or the setting is turned
  off)
- `crates/mikage-provider/src/child_process.rs::group`
- `tests/restart.rs::orphans` (a process group ends with `serve`)

**`server.harness-config`** Configure harnesses.

Behaviour:

- Built-in harnesses, all ACP but Pi: `antigravity` (`agy acp` with
  `AGY_CLI_DISABLE_AUTO_UPDATE=true`), `claude-code` (`npx -y
  @agentclientprotocol/claude-agent-acp`, instructions via the MCP server),
  `codex` (`npx -y @agentclientprotocol/codex-acp`), `cursor` (`cursor-agent
  acp`), `fx` (`fx acp`), `kiro` (`kiro-cli acp --agent-engine=v3
  --auth-method=cli`), `opencode` (`opencode acp`) and `pi` (`pi --mode rpc`,
  Pi driver). Their labels are `Antigravity`, `Claude`, `Codex`, `Cursor`,
  `fx`, `Kiro`, `OpenCode` and `Pi`. `antigravity` is broken below 1.5.1,
  `fx` unsupported below 0.0.13, `kiro` unsupported below 2.27.0 and `pi`
  broken below 0.84.3. A built-in whose program is not installed probes as
  `missing` (`harness.probe`). `claude-code` and `codex` also carry a
  `text` command for one-shot text generation (`harness.text`). They come
  from the `harnesses.toml` compiled into `mikage`; `MIKAGE_HARNESSES=PATH`
  replaces them with another file of the same form, which tests use to point
  them at the fake agent.
- Everything else is settings in the log (`settings.configure`), global
  only: `harness.NAME.program`, `.args` (a JSON array), `.env.VARIABLE`,
  `.secret.VARIABLE`, `.label`, `.enabled` and `.text-model` override one
  field of a built-in, key by key, so a built-in keeps its `text` command,
  `versions` and driver whatever else changes. A name that is not built in
  becomes a harness once it has `harness.NAME.program` or
  `harness.NAME.base`: with `base` it copies that built-in (driver, `text`,
  `versions`, defaults) under its own name; without, it is a local ACP command
  with prompt instructions. `base` on a built-in fails with
  `` harness `NAME` is built in ``, and a base that is not built in with
  `` harness `NAME` is not built in ``.
- A `secret` key's value goes to `DIR/secrets.json` (mode 0600, written to a
  temporary file and renamed into place, or into its target when it is a
  symlink), never the log: the change is recorded as `true` and the harness
  gets the variable from the file when it starts. Clearing the key removes it
  from the file. The file changes only when the log accepts the whole change. A
  secret whose value is not text fails with `` setting `KEY` takes the
  secret as text ``.
- Changes apply at once: each harness whose configuration changed is probed
  again (`harness.probe`), one turned off records `disabled`, and one whose
  last key was cleared records `harness-removed {harness}`, dropping its
  probe. Running sessions keep the process they started with.
- A disabled harness is not probed: `serve` records it as `disabled`, the app
  leaves it out of the picker rail and the automation form (unless the thread
  is locked to it), and a send, delegation, automation or session on it fails
  with `` harness `NAME` is disabled ``.
- `versions` maps `broken`, `unsupported` and `limited` to version ranges,
  comma-separated comparisons such as `">=1.14.19, <2"`; the probe's version
  (its first run of digits and dots) gets the first verdict whose range holds it,
  in that order, or `supported` (`harness.probe`).
- Harness names are lowercase ASCII words of letters and digits joined by single
  hyphens; anything else fails with `` invalid harness name `NAME` ``.

Verify: `mikage config set harness.foo.program $AGENT`; `foo` turns `ready` in
Settings → Providers without a restart.

Coverage:

- `src/harness_config.rs::harness`
- `src/harness_config.rs::harnesses`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::configure_harnesses`
  (a copy with a label and a secret, the secrets file, turning off, removing,
  errors, a rejected change leaving the file alone)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::probe_config`
- `crates/mikage-orchestration/src/harnesses.rs::set_secrets` (a failed save
  changes nothing)
- `crates/mikage-orchestration/src/secrets.rs::save`
- `crates/mikage-protocol/src/state/tests.rs::harnesses`
- `crates/mikage-provider/src/version.rs::from_str`
- `crates/mikage-provider/src/version_range.rs::contains`

**`server.mcp-servers`** Give every agent the user's MCP servers.

Behaviour:

- A server is settings in the log (`settings.configure`), global only, under
  `mcp.NAME`: `.command` with `.args` (a JSON array), `.env.VARIABLE` and
  `.secret.VARIABLE`, or `.url` (`http://` or `https://`) with
  `.header.HEADER`, and `.enabled` (on unless `false`). A name exists as a
  server once it has a command or a URL; it cannot have both, which fails with
  `` setting `KEY` cannot be set while `OTHER` is: an MCP server has a
  command or a URL, not both ``. Arguments and variables apply to a command,
  headers to a URL.
- NAME starts with a lowercase letter and holds at most 48 lowercase letters,
  digits, `-` and `_`; anything else fails with `` invalid MCP server name
  `NAME` ``, and `mikage` with `` MCP server name `mikage` is reserved ``.
  A header name is at most 128 letters, digits, `-` and `_`.
- `secret` and `header` values go to `DIR/secrets.json` like a harness's
  secrets (`server.harness-config`), under `mcp.NAME.env` and
  `mcp.NAME.header`: the log records `true`, and clearing the key removes
  the value from the file.
- Every session opened afterwards gets the enabled servers beside mikage's own
  (`harness.session`), secrets filled in: an ACP agent in `session/new` and
  `session/load` (`harness.acp`), Pi through its extension (`harness.pi`).
  Running sessions keep what they started with, and one-shot text generation
  (`harness.text`) gets none.
- Every `mcp.NAME.*` key has risk `owner`: only a person changes it, in
  Settings → Tools (`app.settings.tools`) or with `mikage config`
  (`cli.config`). The `configure_settings` tool refuses each one in every
  permission mode (`mcp.configure_settings`), and no other tool sends
  `configure-settings`, so an agent cannot give itself, or a later session, a
  command to run.

Verify: `mikage config set mcp.foo.command $SERVER`, then `t send $THREAD
servers` on a new thread prints the server; `mikage config set
mcp.foo.enabled false` and a new thread prints `[]`.

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::mcp_servers` (the list, a
  command and a URL together, names)
- `crates/mikage-protocol/src/mcp_name.rs::from_str`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::mcp_servers` (a session
  gets a command and a URL server with their secrets and not one turned off;
  the secrets file; no secret in the database)
- `crates/mikage-orchestration/src/secret_owner.rs::from_str`
- `crates/mikage-tools/src/configure_settings.rs::mcp_servers` (every key
  refused, with and without a session, in every mode)
- `tests/config.rs::config` (`mikage config set` and `schema`)
- `crates/mikage-provider/src/version_range.rs::from_str_error`
- `crates/mikage-provider/src/versions.rs::support`
- `crates/mikage-protocol/src/harness_name.rs::from_str`

**`server.logs`** Keep agent logs, and remove old ones.

Behaviour:

- Each session's agent writes its stderr to `DIR/logs/SESSION.log`. The Pi
  driver also writes its extension to `DIR/logs/SESSION.ts`. When the app
  starts the server, the server's own stderr is appended to `DIR/serve.log`.
- When `serve` starts, and once a day after that (`Timing::logs`), it deletes
  the `.log` and `.ts` files in `DIR/logs` of sessions that ended more than
  `logs.delete-old` days ago (default 30, `off` for never, global only;
  `settings.configure`). A running session's files are never deleted. A
  session's age counts from the record that ended it; a file whose session the
  log does not know, or whose end has no time, counts from when the file was
  last written. Files not named after a session id are left alone. A file
  that cannot be deleted is named in `serve.log` and tried again next time.
- In the same pass, when `DIR/serve.log` is over 10 MiB its last 10 MiB are
  copied to `DIR/serve.log.1`, replacing the last copy, and `serve.log` is
  emptied.
- `mikage cleanup --logs` lists what the next pass would delete (`cli.cleanup`).

Verify: after a run with a fake agent that writes to stderr, read
`$DATA/logs/*.log`. Then `touch -t 200001010000 $DATA/logs/$SESSION.log` for
a session id the server does not know: `mikage cleanup --logs` lists the file,
and it is gone after `serve` starts again.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::session` (asserts the log
  holds the agent's stderr)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::logs` (a running session's
  log stays, an ended session's `.log` and `.ts` and an unknown session's log
  go after the set days and not before, `off` keeps everything, other files
  stay; `serve.log` rotates only over the limit)
- `tests/thread.rs::cleanup` (`--logs` lists an old log and leaves it; the next
  `serve` removes it)

Command line
------------

These entries cover what the `mikage` CLI adds on top of the protocol: argument
handling, output formats and local errors. Thread and run commands read state by
subscribing and replaying the whole event log, so `THREAD` ids are checked
locally before anything is sent. `--server` (else `MIKAGE_ADDRESS`, else
`127.0.0.1:7271`) is accepted anywhere after `thread`, and `--data` falls
back to `MIKAGE_DATA`.

**`cli.thread-new`** `mikage thread new [--repository DIR] [--base REV |
--checkout] [--json] TITLE`

Behaviour:

- Opens the project containing `--repository` (default the current directory,
  which a relative path is also resolved against; `project.open`), creates a
  thread titled TITLE (`thread.create`), and prints the thread id, or
  `{"thread":"ID"}` with `--json`. It returns before the worktree is ready.
- A directory outside git fails with `error: server error: failed to open git
  repository: Could not find a git repository in "DIR" or in any of its
  parents`.
- An unknown `--base` fails with `` error: server error: no branch or commit
  named `REV` ``.
- With `--checkout` the thread works in the project's own checkout instead of a
  new worktree (`thread.checkout`).

Verify:

```sh
THREAD=$(t new --repository $REPO foo)
t new --repository $REPO --base nope foo   # exits 1
```

Coverage:

- `tests/thread.rs::lifecycle` (from a relative `--repository`; `--base`,
  `--json` and errors have none)

**`cli.automation`** `mikage automation [--server ADDRESS] SUBCOMMAND`

Behaviour:

- `add [--cron EXPR | --every MINUTES | --at TIMESTAMP] [--thread THREAD |
  --repository PATH | --no-project] [--harness NAME] [--title TITLE] [--json]
  PROMPT` saves an automation (`automation.create`) and prints its id, or
  `{"automation": ID}` with `--json`. Exactly one schedule flag is required;
  `--at` takes an RFC 3339 timestamp with an offset. `--thread` makes that
  thread the automation's; without it the first run starts its thread in the
  project at `--repository` (default: the current directory), or with
  `--no-project` without a project (`project.scratch`, opened on first use).
  The harness defaults to the thread's harness, else the default harness
  (`settings.configure`); the title
  to the prompt's first line, cut to 60 characters.
- `edit [--cron EXPR | --every MINUTES | --at TIMESTAMP] [--harness NAME]
  [--title TITLE] [--prompt PROMPT] AUTOMATION` replaces the given fields of
  its spec and keeps the rest (`update-automation`, `automation.create`); it
  prints nothing. An unknown id fails with ``automation `ID` not found``.
- `list [--json]` prints one line per automation in id order: `ID  STATUS
  NEXT  SCHEDULE  TITLE`, where STATUS is `active` or `paused`, NEXT is the
  next run as an RFC 3339 UTC timestamp or `-`, and SCHEDULE is `cron EXPR`,
  `every N minutes` or `once at TIMESTAMP`. `--json` prints an array of
  objects with `id`, `next` (milliseconds), `paused`, `runs`, `skipped`,
  `spec` and `thread` (null before the first run starts one).
- `run [--json] AUTOMATION` runs it now and prints the thread id, or `{"run":
  RUN, "thread": THREAD}` with `--json`. `pause`, `resume` and `remove`
  take an id and print nothing (`automation.manage`). Server errors print as
  `error: server error: MESSAGE`.

Verify: as `automation.create`; `t show $(mikage automation run ID)` ends
`[EndTurn]`.

Coverage:

- `tests/automation.rs::automation` (`--no-project` runs in a thread
  without a project)

**`cli.cleanup`** `mikage cleanup [--logs] [--server ADDRESS]`

Behaviour:

- Runs worktree cleanup now (`worktree.cleanup`), waits for every
  removal it queued and prints `N removed, N kept` (with `, N failed` when any
  failed) and then `SIZE recovered`, for example `1 removed, 0 kept` and `139 B
  recovered`. A cleanup that is already running is waited for instead of starting
  another. With no rule on, it exits 1 with `no worktree cleanup rule is on: turn
  one on in Settings → Worktrees`.
- `--logs` removes nothing and runs no worktree cleanup. It prints the logs in
  the data directory that `serve` would delete on its next pass
  (`server.logs`), one `PATH<tab>SIZE` line each in path order, then `N
  removable, SIZE`, for example `0 removable, 0 B`. It reads the files of
  `--data`, so it is for the machine the server runs on.

Verify: `mikage config set worktree.delete-unchanged true`, archive a thread
that has no session, then `mikage cleanup` prints `1 removed, 0 kept` and the
thread's worktree is gone.

Coverage:

- `tests/thread.rs::cleanup`

**`cli.config`** `mikage config [--server ADDRESS] SUBCOMMAND`

Behaviour:

- `get [--scope SCOPE] [--json] KEY` prints `VALUE\tSOURCE`, where SOURCE is
  the scope the value came from (`global`, `project:ID`) or `default`
  (`settings.configure`). `--json` prints `{"key", "source", "value"}`.
  A key with no value and no default fails with
  `` error: setting `KEY` has no value ``.
- `list [--scope SCOPE] [--json]` prints `KEY\tVALUE\tSOURCE` for every
  key with a value at SCOPE, keys without parameters first, or a JSON array.
- `set [--scope SCOPE] KEY VALUE` and `unset [--scope SCOPE] KEY` send
  `configure-settings` and print nothing. VALUE is parsed by the key's kind.
- `schema [--json]` prints `KEY\tKIND\tDEFAULT\tSCOPES\tRISK\tDESCRIPTION`
  per definition, or the definitions as JSON.
- `log [--json] [KEY]` lists `setting-changed` events newest first as
  `AT\tSCOPE\tKEY\tVALUE` (`-` for a cleared value), or a JSON array of
  `{"at", "key", "scope", "sequence", "value"}`.
- SCOPE is `global` (the default) or `project:ID`; an unknown project fails
  with `` error: project `ID` not found ``, an unknown key with
  `` unknown setting `KEY` ``, and a value the server rejects with
  `error: server error: MESSAGE`.

Verify: `mikage config set harness.reprobe 10 && mikage config get harness.reprobe`
prints `10\tglobal`.

Coverage:

- `tests/config.rs::config`

**`cli.thread-list`** `mikage thread list [--json]`

Behaviour:

- Prints one line per thread in id order: `ID  STATUS  TITLE`, where STATUS is
  padded to 7 columns. It is `waiting` when an approval or question is pending
  and `running` when the last run is queued or running; else `archived`,
  `closed` or `snoozed`; else `limited` when the thread is at a usage limit
  (`run.limit`), `paused` when the queue is paused, `failed` when
  the worktree or the last run failed, `stopped` when the worktree's setup or
  the last run was cancelled and `idle` for the rest.
- `--json` prints an array of thread objects with `id`, `running` and the thread
  fields `base`, `changes`, `config`, `harness`, `parent`, `pinned`, `project`,
  `setup` (its stages, `worktree.add`), `state` (`open` or `closed`), `title`,
  `viewed`, `worktree` and `worktree_state` (`{"type":"adding"}`,
  `{"type":"setup"}`, `{"type":"ready"}`, `{"type":"cancelled"}` or
  `{"type":"failed","message":...}`).

Verify: `t list` after `cli.thread-new` shows `ID  idle     foo`.

Coverage:

- `tests/thread.rs::lifecycle` (`idle`, `closed`)
- `tests/thread.rs::cancel` (`running`, `stopped`)
- `tests/thread.rs::limit` (`limited`)
- `crates/mikage-tools/src/status.rs::of` (`paused`, `failed`, `waiting`)
- `tests/thread.rs::triage` (`--json` `pinned`; other fields have none)

**`cli.thread-show`** `mikage thread show [--json] THREAD`

Behaviour:

- Prints the title, the worktree path, `[worktree failed: MESSAGE]` when it
  could not be set up or `[worktree setup cancelled]` when its setup was
  cancelled, then for each run of the thread's
  conversation (a fork's inherited runs first, `thread.fork`) a blank line, `> PROMPT`, a `+ PATH` line per attachment, the run's assistant
  messages, and its state: `[EndTurn]` (or
  another stop reason in this spelling: `Cancelled`, `MaxTokens`,
  `MaxTurnRequests`, `Other`, `Refusal`), `[failed: MESSAGE]`,
  `[limited: MESSAGE]`, with `, resets TIME` or `, resumes TIME` when the time is
  known (`run.limit`), `[cancelled]`,
  `[queued]` or `[running]`.
- Then one line per pending approval of the thread's sessions: `? TITLE:
  OPTION, OPTION`, listing option ids.
- `--json` prints the thread object with `id` and `runs`, each run carrying
  `attachments`, `id`, `origin`, `prompt`, `session`, `state`, `thread` and
  `transcript`.
- An unknown id fails with ``error: thread `ID` not found``.

Verify: `t show $THREAD` after a run whose fake agent answers `bar` prints `>
foo`, `bar`, `[EndTurn]`.

Coverage:

- `tests/thread.rs::lifecycle`
- `tests/thread.rs::cancel`
- `tests/thread.rs::attach` (`+ PATH`)
- `tests/thread.rs::limit` (`[limited: ...]`)
- `tests/restart.rs::restart`
- `tests/restart.rs::restart_mid_approval` (`[failed: ...]`)
- `tests/approval.rs::approve` (the approval line)
- `--json`: none

**`cli.thread-send`** `mikage thread send [--harness NAME] [--json] [--attach
PATH]... [--fresh | --steer] THREAD PROMPT`

Behaviour:

- Queues PROMPT as a run in THREAD with harness NAME (default: the thread's
  harness, else the default harness, `settings.configure`; `run.send`) and prints the run id, or `{"run":"ID"}` with `--json`. It returns
  at once; use `cli.thread-watch` to follow the run.
- Each `--attach PATH` (a relative one from the current directory) attaches
  that file to the run (`run.send`). The server applies the attachment limits
  to the files as they are; nothing is scaled.
- `--fresh` starts a new session for PROMPT, without the earlier messages
  (`run.fresh`). A PROMPT of `/clear` is sent as text.
- `--steer` steers the thread's running run with PROMPT, which runs next
  (`run.steer`).
- Errors: ``error: thread `ID` not found`` and ``error: prompt is N
  characters; the limit is 120000`` (local), ``error: server error:
  harness `NAME` not found``, `` error: server error: thread `ID` uses harness
  `OTHER` ``, ``error: server error: thread `ID` is closed``, and a refused
  attachment, as in `error: server error: 'NAME' is empty or could not be
  read.`

Verify: `RUN=$(t send $THREAD foo)`.

Coverage:

- `tests/thread.rs::lifecycle` (default harness; errors have none)
- `tests/thread.rs::attach` (a relative path, and an empty file refused)
- `tests/restart.rs::restart` (`--fresh`)

**`cli.thread-watch`** `mikage thread watch [--json] THREAD`

Behaviour:

- Prints the streamed assistant text of the thread's in-flight runs, then
  follows new message chunks until the thread has no running run and no queued
  run that will start: none is queued, or its queue is paused (`run.resume`).
  Then it prints a newline and exits 0. With nothing running or about to start
  it exits at once.
- `--json` prints one JSON line per server message: the thread's tails, every
  event (events are not filtered by thread), and the thread's updates.
- When the server restarts or drops it, it reconnects (`server.subscribe`) and
  prints the events after the last one it saw, such as the run failing with
  `server restarted`. A server of another build ends it with `connection
  closed`.

Verify: `t send $THREAD foo; t watch $THREAD` prints the fake agent's answer and
exits.

Coverage:

- `tests/restart.rs::watch` (`--json` across a restart mid-run)
- `tests/thread.rs::watch` (a turn that has gone quiet, then a queue paused
  at a usage limit)
- `tests/restart.rs::restart`, `tests/ui.rs::send` and `tests/ui.rs::transcript`
  use it to wait for a run

**`cli.thread-approve`** `mikage thread approve THREAD OPTION`

Behaviour:

- Answers the thread's pending approval by selecting OPTION (`approval.resolve`).
  Choosing a reject option is how to decline.
- With no pending approval it fails with ``error: thread `ID` has no pending
  approval``. An option the approval does not offer fails with ``error: server
  error: approval `ID` has no option `OPTION```.

Verify: `t send $THREAD ask`, wait for `t show $THREAD` to end with `? bar:
allow, reject`, then `t approve $THREAD allow`; `t show` ends with
`[EndTurn]` (`[Refusal]` for `reject`).

Coverage:

- `tests/approval.rs::approve` (the unknown-option error has none)

**`cli.thread-cancel`** `mikage thread cancel [--run RUN] THREAD`

Behaviour:

- Cancels RUN, or else the thread's oldest queued or running run (`run.cancel`).
- With nothing to cancel it fails with ``error: thread `ID` has no running
  run``. Cancelling a finished run fails with ``error: server error: run `ID` is
  not running``.

Verify: `t send $THREAD wait` (the fake agent holds it), `t cancel $THREAD`,
then `t show` ends with `[Cancelled]`.

Coverage:

- `tests/thread.rs::cancel` (oldest active run; `--run` and the `has no running
  run` error have none)

**`cli.thread-close`** `mikage thread close THREAD`

Behaviour: closes the thread (`thread.close`), which cancels its queued runs,
stops its running run and ends its running sessions. Afterwards `t list` shows it as `closed` and its worktree is
removed unless another open thread shares it or it has uncommitted changes.

Verify: `t close $THREAD && t list`.

Coverage:

- `tests/thread.rs::lifecycle` (closes a thread with a live session; worktree
  removal is not asserted)

**`cli.thread-reopen`** `mikage thread reopen THREAD`

Behaviour: reopens a closed thread (`thread.reopen`). Afterwards `t list` shows
it as `idle` and its worktree is restored from its kept branch. An open thread exits 1 with ``thread `ID` is open``.

Verify: `t close $THREAD && t reopen $THREAD && t list` shows `ID  idle     foo`.

Coverage:

- `tests/thread.rs::lifecycle`

**`cli.thread-commit`** `mikage thread commit [--branch BRANCH] [--message
MESSAGE] [--push] THREAD`

Behaviour: commits the thread's changes (`worktree.commit`), with a generated
message unless `--message` is given, waits for the commit and prints its hash.
`--branch` commits only when the thread is on BRANCH, and is needed to commit to
the default branch.
A failed commit exits 1 with its message.

Verify: `t commit $THREAD` after a fake agent writes a file.

Coverage:

- `tests/thread.rs::commit`

**`cli.thread-pr`** `mikage thread pr [--message MESSAGE] THREAD`

Behaviour: commits, pushes and opens a pull request for the thread
(`worktree.pull-request`), waits, and prints the pull request's URL. A
failure exits 1 with its message.

Verify: `t pr $THREAD` with `gh` authenticated and an `origin` on GitHub.

Coverage:

- `tests/thread.rs::commit`

**`cli.thread-rename`** `mikage thread rename THREAD TITLE`

Behaviour: renames the thread (`thread.rename`). `t list` shows the new title.

Verify: `t rename $THREAD bar && t list` shows `ID  idle     bar`.

Coverage:

- `tests/thread.rs::triage`

**`cli.thread-pin`** `mikage thread pin THREAD`, `mikage thread unpin THREAD`

Behaviour: pins or unpins the thread (`thread.pin`). `t list --json` shows
`pinned`.

Verify: `t pin $THREAD && t list --json` shows `"pinned":true`.

Coverage:

- `tests/thread.rs::triage`

**`cli.thread-triage`** `mikage thread archive THREAD`, `mikage thread
unarchive THREAD`, `mikage thread snooze [--minutes N | --until TIME] THREAD`,
`mikage thread wake THREAD`, `mikage thread delete THREAD`

Behaviour: archives or unarchives the thread (`thread.archive`), snoozes it
for N minutes, until an RFC 3339 TIME or, with neither, indefinitely
(`thread.snooze`), wakes it, or deletes it (`thread.delete`). `t list`
shows `snoozed` and `archived`, and no longer lists a deleted thread.

Verify: `t snooze --until 2100-01-01T00:00:00Z $THREAD && t list` shows `ID
snoozed  bar`; `t wake $THREAD && t archive $THREAD && t list` shows `ID
archived  bar`; `t unarchive $THREAD && t delete $THREAD && t list` prints
nothing.

Coverage:

- `tests/thread.rs::triage`

**`cli.thread-resume`** `mikage thread resume [--at-reset | --cancel] THREAD`

Behaviour: continues a thread that is at a usage limit (`run.limit-resume`):
now, with `--at-reset` when the limit resets, and `--cancel` calls that off.

Verify: `t send $THREAD 'limit 2100-01-01T00:00:00Z'`, then `t resume
--at-reset $THREAD`; `t show` ends with `[limited: foo, resumes
2100-01-01T00:00:00Z]`.

Coverage:

- `tests/thread.rs::limit`

**`cli.thread-rewind`** `mikage thread rewind [--files] THREAD RUN`

Behaviour: rewinds THREAD to before RUN (`thread.rewind`), restoring the
worktree too with `--files`, and prints RUN's prompt. A RUN that is not in
THREAD fails with ``thread `ID` has no run `RUN```.

Verify: `RUN=$(t send $THREAD tool)`, wait for it, then `t rewind --files
$THREAD $RUN` prints `tool`, `foo` is gone from the worktree and `t show`
no longer lists the run.

Coverage:

- `tests/thread.rs::rewind`

**`cli.thread-fork`** `mikage thread fork [--run RUN] [--json] THREAD`

Behaviour: forks THREAD from RUN's response, or from its latest finished run
without `--run` (`thread.fork`), and prints the new thread's id (`--json`:
`{"thread": ID}`). A RUN that is not in THREAD fails with ``thread `ID` has
no run `RUN```.

Verify: `RUN=$(t send $THREAD tool)`, wait for it, then `FORK=$(t fork $THREAD
--run $RUN)` and `t send $FORK baz`; `t show $FORK` lists `tool` then `baz`,
and `foo` in the fork's worktree reads `bar`.

Coverage:

- `tests/thread.rs::fork`

**`cli.thread-config`** `mikage thread config [--json] THREAD [OPTION VALUE]`

Behaviour:

- Without OPTION, prints the options of the thread's most recent session that
  reported any, one per line: `ID<TAB>CURRENT<TAB>VALUE VALUE ...`; `--json`
  prints the options array. A thread whose sessions reported none prints
  nothing.
- With OPTION and VALUE, sets the option (`harness.config`). OPTION without
  VALUE is a usage error.

Verify: after a run, `t config $THREAD` prints `foo<TAB>foo<TAB>foo baz`; `t
config $THREAD foo baz` then `t config $THREAD` prints `foo<TAB>baz<TAB>foo
baz`.

Coverage:

- `tests/thread.rs::lifecycle` (`--json` has none)

**`cli.project`** `mikage project [--server ADDRESS] SUBCOMMAND`

Behaviour:

- `list [--json]` prints one line per project in id order: `ID  THREADS
  NAME  ROOT`. `--json` prints an array of objects with `id`, `name`,
  `root`, `scratch` and `threads`.
- `remove [--force] PROJECT` removes a project by id or root
  (`project.remove`) and prints nothing. An unknown project fails with
  `` error: project `PROJECT` not found ``; one with threads or automations
  fails without `--force`.

Verify:

```sh
t project list
t project remove $REPO            # exits 1 while it has threads
t project remove --force $REPO
```

Coverage:

- `tests/thread.rs::triage` (list, refusal, removal by root)

**`cli.run`** `mikage run [--checkout] [--harness NAME] [--repository DIR]
PROMPT`

Behaviour:

- Opens the project, creates a thread titled with PROMPT's first line, cut to
  60 characters, sends PROMPT to it (`run.send`) with NAME (default: the
  default harness, `settings.configure`), and streams assistant text to stdout.
  Each tool call prints `→ TITLE` on a new line. With `--checkout` the thread
  works in the project's own checkout (`thread.checkout`).
- When the session asks for approval it prints the title and numbered options,
  then `choice (blank to decline):` (or `answer (blank to decline):` for a
  question) and reads a line from stdin. A number in range selects that option;
  a question takes the text; anything else, including a blank line, declines.
  Several approvals open at once are asked one after another, oldest first.
- Ctrl-C cancels the run, also at the approval prompt. An approval answered
  elsewhere stops waiting for its answer. A Ctrl-C that arrives after the run
  settled, or an answer to an approval that was answered elsewhere or expired
  a moment before, is ignored: the result is still printed and the session
  ended.
- When the run ends it ends the session and prints `STOP_REASON: WORKTREE` (for
  example `EndTurn: DIR/worktrees/ID`) or `cancelled`. A failed run prints
  `error: run failed: MESSAGE` on its own line and exits 1.
- When the prompt is refused (``error: server error: harness `NAME` not
  found``, `error: server error: prompt is empty`) or the session cannot start,
  it deletes the thread it created and exits 1.

Verify:

```sh
mikage --data $DATA run --server $ADDR --repository $REPO foo
```

Coverage:

- `tests/run.rs::approvals` (two open at once)
- `tests/run.rs::run` (a turn with no approvals)
- `tests/run.rs::interrupt` (Ctrl-C at the approval prompt)
- `tests/run.rs::settled` (a Ctrl-C and an answer that arrive after the
  approval was answered elsewhere and the run settled)
- `tests/run.rs::errors` (no thread left behind, and a failed run)
- `src/subcommand/run.rs::response` (parsing the answer typed at the approval
  prompt)
- `src/subcommand/run.rs::report` (the line printed when the run ends)

**`cli.usage`** `mikage usage [--server ADDRESS] [--json]`

Behaviour: prints one line per harness and model with all recorded usage
(`run.usage`): `HARNESS  MODEL  TOKENS  COST`, the model `-` when unknown, the
cost as `AMOUNT CURRENCY` per currency to two decimals, or `-` when the harness
reported none. `--json` prints a list of `harness`, `model`, `cost` (a map from
currency to amount), `tokens` by kind and `unpriced` (tokens with no reported
cost).

Verify: `mikage run 'usage 0.5'`, then `mikage usage` prints
`claude-code  foo  30  0.50 USD`.

Coverage: `tests/usage.rs::usage`

**`cli.mcp-bridge`** `mikage mcp-bridge`

Behaviour: serves the mikage MCP tools over stdin and stdout by proxying to
`MIKAGE_MCP_URL` with `MIKAGE_MCP_TOKEN` (`mcp.bridge`). A missing variable
fails with ``error: `MIKAGE_MCP_URL` is not set`` or ``error: `MIKAGE_MCP_TOKEN`
is not set``.

Verify: `env -u MIKAGE_MCP_URL mikage mcp-bridge` exits 1 with that message.

Coverage: none.

Projects
--------

**`project.open`** Open a git repository as a project.

Behaviour:

- `open-project {root}` discovers the top level of the repository containing
  ROOT and answers `project-opened` with the project id. The project is named
  after the top-level directory.
- Opening the same repository again, from any directory inside it, returns the
  existing project and records nothing.
- After that mikage uses only that directory and its threads' worktrees. If one
  is no longer a repository the command fails; it never falls back to a
  repository further up.
- A thread's worktree can be opened as a project too, for example by running
  `mikage thread new` in it. From then on it is the project's folder, which
  mikage never resets or removes (`worktree.remove`).
- A path outside git fails with `failed to open git repository: Could not find
  a git repository in "ROOT" or in any of its parents`, and a repository
  with no commits, which cannot hold worktrees or checkpoints, with `` git
  repository `ROOT` has no commits: commit once before opening it ``.

Verify: `t new --repository $REPO/sub foo` twice; `t list --json` shows one
`project` id for both threads.

Coverage:

- `tests/thread.rs::lifecycle` (opened from a relative subdirectory)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::subscribe` (second open
  returns the same id)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::errors` (no commits)
- `crates/mikage-orchestration/src/repository.rs::discover`
- `crates/mikage-orchestration/src/repository.rs::discover_error`
- `crates/mikage-orchestration/src/repository.rs::open` (no search upwards)

**`project.scratch`** Start threads without a project.

Behaviour:

- `open-scratch` creates `$DATA/scratch` on first use, as a git repository
  with one empty commit, records `scratch-created` and answers `project-opened`.
  Later calls answer the same project and record nothing.
- The scratch project is named `No project`. Its threads get worktrees like any
  other project's, so checkpoints, rewind and diffs work unchanged.
- At most one scratch project exists; a second `scratch-created` is rejected
  with `scratch project ID already exists`.

Verify: in the app, ⌥⌘N, send `hello`; `ls $DATA/scratch` is a repository and
the thread's worktree is under `$DATA/worktrees`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::scratch`
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`project.create`** Create a new repository as a project.

Behaviour:

- `create-project {root}` makes the folder ROOT, with its parents, starts a
  git repository in it with one empty commit, the way the scratch project
  starts (`project.scratch`), opens it (`project.open`) and answers
  `project-opened`.
- A leading `~` in ROOT is the home directory of the server. Any other
  relative path fails with `` `ROOT` is not an absolute path ``.
- A ROOT that exists and is not an empty folder fails with `` `ROOT`
  already exists and is not empty ``; nothing in it is touched.
- Tools may not send it (`mcp.add_project`).

Verify: in the app, ⌘O, `New project`, a name, Enter; `git -C ROOT log`
shows the one commit.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::create_project`
- `crates/mikage-tools/src/gate.rs::person_only`

**`project.clone`** Clone a repository as a project.

Behaviour:

- `clone-project {root, url}` records `clone-started`, answers
  `clone-started` with the clone id and clones in the background, as the
  `clone` effect. ROOT follows the rules of `project.create`; a project or
  a running clone already at ROOT is refused too.
- Only `https://`, `ssh://` (and `user@host:path`) and `git://` URLs are
  cloned. Anything else, including `http://`, `file://`, a local path and
  remote helpers such as `ext::`, fails with `` `URL` cannot be cloned:
  only https, ssh and git URLs are allowed ``. A URL that is empty, starts
  with `-` or holds whitespace is not a URL at all (`` invalid clone URL
  `URL` ``).
- A URL may carry no credentials, because `clone-started` stores the URL in
  the event log and every client reads it. One with a user name or a password
  before the host (`https://TOKEN@HOST/PATH`,
  `https://USER:PASSWORD@HOST/PATH`) is refused with `Remove the credentials
  from the clone URL and use a Git credential helper instead.`, in the app's
  form too. An `ssh://` or `git://` URL keeps its user name, as ssh needs
  one (`ssh://git@HOST/PATH`, and `git@HOST:PATH`), and is refused only with
  a password: `Remove the password from the clone URL and use a Git credential
  helper instead.`. A log written before this rule loses them from its
  `clone-started` events when it is opened (`storage.integrity`): the user
  name and password of an https URL, the password of an ssh one.
- Git runs as `git clone --progress --no-recurse-submodules -- URL ROOT` with
  `GIT_ALLOW_PROTOCOL=git:https:ssh`, which also binds redirects, and cannot
  prompt: `GIT_TERMINAL_PROMPT=0`, no askpass and no credential helper
  window. A repository that needs a password it does not have fails. It runs
  with `LC_ALL=C`, as every git command of the server does, so its progress
  and errors read the same whatever the machine's language.
- Progress is recorded as `clone-progressed` with a stage (`connecting`,
  `counting`, `receiving`, `resolving`, `checking-out`) and a percentage in
  steps of 5.
- When git succeeds the folder is opened (`project.open`) and
  `clone-finished` removes the clone. When it fails, `clone-failed` keeps
  the last 20 lines of git's message until the clone is dismissed.
- `cancel-clone {clone}` records `clone-cancelled`: a running clone's git
  is ended, and git removes what it had downloaded; a failed one is
  dismissed. An unknown id fails with `` clone `ID` not found ``.
- After a clone that was cancelled or failed, ROOT is removed if that clone
  made it, also when git was ended before it could tidy up, so the next clone
  to ROOT is not refused for a folder that is not empty. A folder that was
  there before the clone is left as git leaves it.
- A clone that a restart interrupted runs again (invariant 4), and fails if
  the first attempt left files behind.
- Tools may not send it (`mcp.add_project`), and there is no CLI command.

Verify: in the app, ⌘O, `Clone from URL`, a URL, Enter (`app.project.open`).

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::clone_project` (a refused
  transport, a clone, a folder that is not empty, a failure, a cancel)
- `crates/mikage-orchestration/src/clone_job.rs::command` (the arguments and
  environment)
- `crates/mikage-orchestration/src/clone_job.rs::progress`
- `crates/mikage-orchestration/src/clone_job.rs::cancel` (a clone that has
  written files leaves nothing behind)
- `crates/mikage-orchestration/src/clone_job.rs::failure` (the end of a long
  message)
- `crates/mikage-protocol/src/clone_url.rs::from_str` (also a user name or
  a password in an https URL, the user name ssh keeps)
- `crates/mikage-storage/src/migrations.rs::redact` (stored credentials are
  removed, also a user name alone)
- `crates/mikage-protocol/src/clone_url.rs::transport`
- `crates/mikage-protocol/src/state/tests.rs::clones`
- `crates/mikage-tools/src/gate.rs::person_only`

**`project.branches`** List branches to start a thread from.

Behaviour: `branches {project}` answers local and remote-tracking branches, most
recently committed first, leaving out the branches mikage made for threads
(`worktree.branch-name`) and
`.../HEAD` aliases, plus the `current` branch (null when HEAD is detached) and
the `default` one: what the remote's `HEAD` names, else the first of
`init.defaultBranch`, `main` and `master` that exists, else null. The app's
branch chip (`app.composer.branch`) and its question before a commit
(`app.details`) use it. With a `thread` it lists the branches that thread can
switch to instead (`worktree.switch`).

Verify: unit; in the app, click `branch` on the project hero and read the menu.

Coverage:

- `crates/mikage-orchestration/src/repository.rs::trunk` (the default branch)

**`project.files`** List files for `@` mentions.

Behaviour: `files {project, thread?}` answers the sorted, de-duplicated paths
from `git ls-files --cached --others --exclude-standard` in the thread's
worktree, or in the project root when no thread is given. Ignored files are left
out; untracked ones are included.

Verify: unit; in the app, type `@` in the composer (`app.composer.slash`).

Coverage:

- `crates/mikage-orchestration/src/repository.rs::files`

**`project.file`** Read a file of a thread's worktree.

Behaviour: `read-file {path, thread}` answers `file {contents, size}`: the
file's size in bytes and its `text`, or `binary` when the bytes are not UTF-8
or hold a NUL. At most the first 1 MiB is read; a longer file is cut there, at
the end of a character, and marked `truncated`. PATH is relative to the
thread's worktree: an empty or absolute path, or one with a `..`
component, fails with `` `PATH` is outside the worktree ``, and so does one
that a symbolic link leads out of the worktree. A directory or special file
fails with `` `PATH` is a directory or special file, not a regular file ``,
and a missing or unreadable one with `` failed to read `PATH` ``. Only a
person can ask for it; the gate refuses the command to tools.

Verify: unit; in the app, ⌘P and choose a file (`app.file`).

Coverage:

- `crates/mikage-orchestration/src/worktree_path.rs::load`

**`project.remove`** Remove a project.

Behaviour:

- `remove-project {project, force}` records `project-removed`. Without
  `force`, a project with threads (archived ones included) or automations
  fails with `` project `ID` has threads or automations: remove it with
  force to delete them ``.
- With `force`, it refuses while any of its threads has a running run
  (`` thread `ID` has a running run ``). Otherwise it cancels their queued
  runs and ends their running sessions, those of threads created meanwhile
  too, then in one commit deletes every thread (`thread.delete`), deletes the project's automations, then removes the
  project. Each distinct worktree gets one `delete-worktree` effect, which
  keeps a worktree with uncommitted changes. The project's settings overrides
  are dropped; files in the project folder are not touched.
- The scratch project can be removed; `open-scratch` creates it again.
  Opening the same root again creates a new project.

Verify: `t project remove --force $REPO`; `t list` and `t project list` no
longer show it.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::remove_project`
- `crates/mikage-protocol/src/state/tests.rs::remove_project`
- `crates/mikage-protocol/src/state/tests.rs::errors`

Threads
-------

**`thread.create`** Create a thread with its own worktree.

Behaviour:

- `create-thread {project, title, placement}` answers `thread-created` at once.
  `placement` is `{type: worktree, base?}`, described here, or `{type:
  checkout}` (`thread.checkout`); there is no default. The thread starts with `worktree_state` `adding` and worktree path
  `DIR/worktrees/THREAD`.
- A queued effect then fetches the base's remote branch when
  `worktree.start-from-remote` is on (`worktree.start-from-remote`), runs
  `git worktree add -b BRANCH PATH [BASE]`, with a branch named after the
  thread (`worktree.branch-name`), in
  the project root, clones paths (`worktree.clone`), runs setup commands
  (`worktree.setup`), and records
  `worktree-added` with `base` set to the new worktree's HEAD commit, `branch`
  its current branch and `remote` the project's `origin` remote (else its
  first remote, else none); the state becomes `ready`.
- `base` may be any branch, tag or commit; it is resolved to a commit when the
  command runs. An unknown one fails the command with `` no branch or commit
  named `REV` `` and creates nothing.
- Sessions for the thread wait until the worktree is no longer pending
  (`harness.session`).

Verify:

```sh
THREAD=$(t new --repository $REPO foo)
sleep 1; t list --json   # worktree_state {"type":"ready"}, base = HEAD
git -C $REPO worktree list | grep mikage/foo
```

Coverage:

- `tests/thread.rs::lifecycle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::base`
- `crates/mikage-server/src/server.rs::rpc`
- `crates/mikage-orchestration/src/repository.rs::worktree`
- `crates/mikage-protocol/src/state/tests.rs::worktree`

**`thread.checkout`** Let a thread work in the project's own checkout.

Behaviour:

- `create-thread` with `placement {type: checkout}` makes a thread whose
  worktree path is the project's root. Only a person can ask for it, in the app
  (`app.composer.placement`) or with `--checkout` (`cli.thread-new`,
  `cli.run`); no agent tool offers it. `No project` is refused with `a thread
  without a project needs a new worktree`, and a repository without commits with
  `` git repository `PATH` has no commits: commit once before opening it ``.
- The `worktree.add` effect only records `base` (its `HEAD` commit), `branch`
  and `remote`: nothing is cloned and no setup command runs. mikage does not own
  the directory (`worktree.remove`), so rewinding, settling, reopening, deleting
  and cleanup leave its files, index, `HEAD`, branches and stash as they are.
  `thread.rewind` with `files` is refused.
- Checkpoints (`run.checkpoint`) add objects and `refs/mikage/checkpoints` refs
  to the repository and nothing else, also in the middle of a merge or rebase.
- Threads in one checkout run at the same time, as in the reference app; the app
  says so (`app.composer.strip`). A commit waits for its own thread's turn and
  fails while another thread there has a queued or running run
  (`worktree.commit`).
- While a thread in a checkout is open, the server looks every second for a
  switched branch, a new commit or a changed index and refreshes `diff.changes`,
  so `branch` follows what the person does outside mikage.
- A thread delegated with a shared workspace works in its parent's checkout; a
  fork gets a new worktree.

Verify: `t new --repository $REPO --checkout foo`; `t list --json` shows
`worktree` at the repository, and `git -C $REPO worktree list` one entry.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout` (staged, unstaged,
  untracked, ignored and stashed changes through the thread's whole life)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout_bases` (two threads
  started at different commits)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout_follows`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout_refused`
- `tests/thread.rs::checkout`

**`thread.close`** Close (settle) a thread.

Behaviour:

- `close-thread {thread}` cancels the thread's queued runs, then stops its
  running run like `run.cancel` and waits up to 10 seconds for it to end
  (`[Cancelled]`). It then ends its running sessions (`harness.session-end`; a
  run that ignored the stop fails with `session ended`), ending any a turn
  start opens meanwhile and waiting for any already ending, then marks the
  thread `closed`, cancelling anything queued since in the same commit. The
  worktree is removed only after every harness process of the thread is gone. Closed threads accept
  no new sessions, configuration or tasks (``thread `ID` is closed``).
- Sending to a closed thread (`run.send`, or an agent's message) reopens it
  (`thread.reopen`) in the same commit as the run: the thread is `open` again and its worktree pending
  while it is restored from its kept branch (`worktree.add`),
  before the run starts.
- The state rejects closing a thread with a running session (``thread `ID` has
  running sessions``).
- Unless another open thread shares the worktree or it is a project's folder,
  it queues its removal
  (`worktree.remove`), which keeps a worktree with uncommitted changes. The
  thread's branch is kept.

Verify: `cli.thread-close`; `test ! -e $DATA/worktrees/$THREAD`.

Coverage:

- `tests/thread.rs::lifecycle`
- `crates/mikage-ui/src/view/tests.rs::settle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session` (worktree removed)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::close_while_ending`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::settle_cancels_queue` (a
  running run is stopped, a queued one is cancelled)
- `tests/thread.rs::settle_kills_harness` (a run that ignores the stop fails, and
  the harness process and its child are gone)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::settle_keeps_uncommitted_worktree`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_wakes_parent`
  (shared worktree kept)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::reopen` (send reopens and
  restores the worktree)
- `crates/mikage-protocol/src/state/tests.rs::reopen`
- `crates/mikage-protocol/src/state/tests.rs::errors` (`is closed`, `has running
  sessions`)

**`thread.reopen`** Reopen (un-settle) a closed thread.

Behaviour:

- `reopen-thread {thread}` marks the thread `open` and queues restoring its
  worktree from its kept branch (`worktree.add`) in one commit; the worktree
  is pending until it is ready, with the branch's committed contents. That is
  the branch the worktree was last seen on (`diff.changes`), for a thread that
  shared a worktree the branch of the thread it shared with, or else the
  branch mikage made for it (`worktree.branch-name`). It keeps its base, so the diff still shows the thread's
  committed work.
- A thread whose worktree was never added, because the attempt failed or was
  cancelled, is added as it was first asked for (`worktree.add`): from the
  chosen base, after the fetch, with the files of the fork point.
- Reopening an open thread fails with ``thread `ID` is open`` and commits
  nothing; an unknown thread fails with ``thread `ID` not found``.

Verify: `cli.thread-reopen`; `test -e $DATA/worktrees/$THREAD`.

Coverage:

- `tests/thread.rs::lifecycle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::reopen_thread` (worktree
  restored on the branch the agent switched to, with a committed file and the
  same base, `is open`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::reopen_shared`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::reopen_unadded` (a chosen
  base and a fork whose first attempt was cancelled; a checkout that exists
  keeps its files)
- `crates/mikage-protocol/src/state/tests.rs::errors` (`is open`)

**`thread.settle-inactive`** Settle threads nobody has used for a while.

Behaviour:

- When `serve` starts and every hour, before `worktree.cleanup`, it marks
  `closed` each open thread without activity for `thread.settle-inactive` days
  (default 7, 1 to 3650, or `off`; global, project; `settings.configure`).
  Activity is the latest of the thread's creation, its newest run being queued
  and a run ending.
- It never settles a thread that is archived, pinned or snoozed, has a queued
  (also behind a paused queue) or running run, will resume when a usage limit
  resets, however far off that is (`run.limit-resume`), has a pending approval
  or question, background jobs (`run.jobs`), a worktree being added or set up, a
  commit in progress, an unread answer, failure or limit (`thread.view`), a
  child thread, at any depth, with a queued or running run or such a resume, or
  an automation that will run in it.
- A thread at a usage limit that is not set to resume settles like one whose run
  failed: once the person has seen it, counted from the end of the limited run.
- A thread that was reopened, unarchived or woken from a snooze stays open
  until its next run, and then for the full time again.
- It ends the thread's idle session while holding its worktree, so no turn
  starts in that session, then checks every rule again in the commit that
  closes the thread. A message sent meanwhile keeps the thread open and runs in
  a new session; a resume scheduled meanwhile keeps it open too.
- Unlike `thread.close`, it leaves the worktree, ignored files included, and
  the branch alone: only the cleanup rules remove them (`worktree.cleanup`).
  Each thread is one commit and queues no effects.
- A thread that cannot be settled logs `` error: failed to settle thread `ID`:
  CAUSE `` and the rest go on.

Verify: `mikage config get thread.settle-inactive` prints `7\tdefault`;
`mikage config set thread.settle-inactive off` turns it off.

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::settles` (each rule, the setting,
  the end of the last run)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::settle_inactive` (a live
  session, ignored files kept, a reopened thread)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::send_while_settling`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::resume_while_settling`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_sweeps_inactive`
  (the periodic sweep)

**`thread.rename`** Rename a thread.

Behaviour:

- `rename-thread {thread, title}` trims the title and records it. Open and
  closed threads can be renamed.
- A title that is empty after trimming fails with ``thread `ID` title is
  empty``; an unknown thread with ``thread `ID` not found``.

Verify: `cli.thread-rename`.

Coverage:

- `tests/thread.rs::triage`
- `crates/mikage-protocol/src/state/tests.rs::apply`
- `crates/mikage-protocol/src/state/tests.rs::decide` (trims)
- `crates/mikage-protocol/src/state/tests.rs::errors` (`title is empty`, `not found`)

**`thread.title`** Title a thread from its first prompt.

Behaviour:

- When the user sends the first run of a thread whose title is still the
  prompt's first line, cut to 60 characters (what the app gives a new
  thread), the same commit queues a title generation. It runs beside the
  turn, not after it: text generations share one queue across the server,
  apart from the threads' queues, and run one at a time.
- It asks `text.harness`, else the run's harness, with
  `harness.NAME.text-model` (`harness.text`), for a title of 2-5 words and at
  most 50 characters, from the prompt (cut to 2,000 characters, head and tail
  kept), the attachment names and the project name. A reply with no usable
  title, or a generation that fails or outlives 30 seconds, leaves the title
  as it is, and `serve` logs `` error: failed to title thread `ID`: CAUSE ``.
- The title is recorded as `thread-titled`: `t list`, the sidebar and the
  header show it, the app with a short crossfade and no change of layout.
- A thread the user renamed (`thread.rename`) keeps its name:
  `thread-titled` after `thread-renamed` fails with ``thread `ID` was
  renamed``, so a rename during generation wins. A thread created with a
  title other than its first prompt's first line, delegated children,
  automation runs and later runs are not titled. `text.titles` `false` turns
  titling off.
- The web demo titles a new thread a moment after its first prompt, from the
  scripted turn.

Verify:

```sh
THREAD=$(t new --repository $REPO baz)
t send $THREAD baz
sleep 1; t list   # THREAD  idle     Foo bar
```

Coverage:

- `tests/thread.rs::title`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::title` (a failing
  generator, an explicit title and `text.titles` `false` leave titles as they
  are; one queue)
- `crates/mikage-protocol/src/state/tests.rs::apply` (a rename marks the
  thread renamed)
- `crates/mikage-protocol/src/state/tests.rs::errors` (`was renamed`,
  `title is empty`, `not found`)

**`thread.pin`** Pin a thread to the top of the sidebar.

Behaviour:

- `pin-thread {pinned, thread}` sets or clears an open thread's `pinned` mark. Closing a thread (`thread.close`) unpins it.
- Pinning a closed thread fails with ``thread `ID` is closed``, pinning twice
  with ``thread `ID` is already pinned`` and unpinning a thread that is not
  pinned with ``thread `ID` is not pinned``.

Verify: `cli.thread-pin`.

Coverage:

- `tests/thread.rs::triage`
- `crates/mikage-protocol/src/state/tests.rs::reopen` (closing unpins)
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`thread.archive`** Archive a thread out of the sidebar.

Behaviour:

- `archive-thread {archived, thread}` sets or clears the `archived` mark of an
  open or closed thread. Archiving keeps the thread's
  worktree, sessions, pin and snooze.
- Archiving a thread with a queued or running run fails with ``thread `ID`
  has a running run``, archiving twice with ``thread `ID` is already
  archived`` and unarchiving a thread that is not with ``thread `ID` is not
  archived``.

Verify: `cli.thread-triage`.

Coverage:

- `tests/thread.rs::triage`
- `crates/mikage-protocol/src/state/tests.rs::triage`
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`thread.snooze`** Hide a thread until a time.

Behaviour:

- `snooze-thread {thread, until}` sets an open thread's `snoozed` time;
  snoozing again replaces it. `9999-12-31T23:59:59Z` is indefinite.
  Without `until` it clears the time and wakes the thread.
- `serve` wakes each thread whose time has come from the same timer as
  automations (`automation.fire`), committing `thread-woke`; a new
  snooze resets the timer. A failed wake logs `` error: failed to wake thread
  `ID`: CAUSE ``.
- A permission request in the thread wakes it, and closing it clears the
  snooze.
- Snoozing a closed thread fails with ``thread `ID` is closed`` and waking
  one that is not snoozed with ``thread `ID` is not snoozed``.

Verify: `cli.thread-triage`.

Coverage:

- `tests/thread.rs::triage`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::snooze` (wakes at the
  time, not before)
- `crates/mikage-protocol/src/state/tests.rs::triage` (an approval wakes,
  closing clears)
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`thread.delete`** Delete a thread and its history.

Behaviour:

- `delete-thread {thread}` cancels the thread's queued runs, ends its live
  sessions and commits `thread-deleted`, which drops the thread, its runs,
  sessions, approvals and tasks from `State`; its children lose their parent,
  its forks lose their origin and inherited conversation (`thread.fork`), and
  automations forget it. The log keeps the events.
- The same commit queues removing the worktree, as settling does
  (`thread.close`): a worktree another open thread shares is kept, and one
  with local changes is kept with `` keeping worktree `PATH` of thread
  `ID`: it has local changes ``. The branch is kept; the thread's
  checkpoint refs are always deleted.
- A thread with a running run fails with ``thread `ID` has a running run``.

Verify: `cli.thread-triage`.

Coverage:

- `tests/thread.rs::triage`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delete_thread` (running
  run, queued run cancelled, shared worktree)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delete_worktree` (dirty
  worktree kept)
- `crates/mikage-protocol/src/state/tests.rs::delete`
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`thread.rewind`** Rewind a thread to before a run ("Edit from here").

Behaviour:

- `rewind {run, files}` marks RUN and every run of its thread that ran after
  it `rewound`. Rewound runs stay in the log but are hidden from `t show`, the
  app's transcript, `read_thread` and the handoff (`run.handoff`).
- The runs are marked first. An effect in the thread's lane (`server.effects`)
  then ends the session and restores the files, so a prompt sent meanwhile waits
  for it. The command answers when the effect is done; if the files cannot be
  restored after its retries, it fails with `failed to rewind the files: ERROR`
  and the runs stay rewound.
- It ends the thread's live session and clears `native` on the thread's
  sessions, so the next prompt opens a fresh session instead of resuming one
  whose context still holds the rewound turns. ACP and Pi offer no way to cut an
  agent's history back to a turn (`session/load` replays all of it), so the
  fresh session's first turn carries the kept turns as a handoff instead.
- It clears the thread's context window (`State::context`), which measured the
  ended session, until the next report (`run.usage`).
- With `files` true the worktree is restored to RUN's checkpoint
  (`run.checkpoint`): tracked and untracked files match the moment RUN started
  (files created since are removed, ignored files are untouched), the index is
  reset to `HEAD`, and `HEAD` and the branch stay where they are, so commits
  made since remain. A worktree that cleanup removed is brought back first, and
  no run starts in the checkout until its files are restored. The thread's
  `changes` are refreshed.
- Fails with ``run `ID` not found``, ``run `ID` is already rewound``,
  ``thread `ID` has a queued or running run``, ``thread `ID` is closed``,
  and, with `files`, ``run `ID` has no checkpoint``, ``thread `ID` shares
  its worktree with a queued or running run`` (a delegated task or a side chat
  working in the same checkout), ``thread `ID` shares its worktree with a side
  chat, so its files cannot be restored; delete the side chat or rewind only the
  conversation`` (`thread.side-chat`) or `` `PATH` is a project's folder or not a
  worktree mikage made, so its files cannot be rewound `` (`worktree.remove`).

Verify: `cli.thread-rewind`; in the app, `app.rewind`.

Coverage:

- `tests/thread.rs::rewind`
- `tests/ui.rs::rewind`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::rewind` (files restored,
  session ended, handoff without rewound turns, no checkpoint, already rewound)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::rewind_race` (a prompt sent
  during a rewind; files that cannot be restored)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::rewind_shared`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::side_chat` (refused until
  the side chat is deleted)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::worktree_opened_as_project`
  (files refused, the conversation rewound)
- `crates/mikage-orchestration/src/repository.rs::checkpoint` (restore)
- `crates/mikage-protocol/src/state/tests.rs::rewind`
- `crates/mikage-protocol/src/state/tests.rs::steer` (after a steer)
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `crates/mikage-tools/src/read_thread.rs::read`

**`thread.fork`** Fork a thread from one of its responses.

Behaviour:

- `fork-thread {thread, run, maker}` creates a thread titled `TITLE fork` in
  the same project and commits `thread-forked {id, run, maker}` with it,
  answering `thread-created`. Without `run` it forks from the thread's latest
  finished run that is not rewound.
- `maker` is the thread whose agent made the fork (`mcp.fork_thread`), kept as
  the fork's `maker`. The app and the CLI send none, so a fork a person makes
  has none, nor does one from before it was recorded. It is not a `parent`:
  the two cannot message each other for it and it adds no delegation depth.
  Deleting the source keeps it; deleting the maker clears it and the fork
  stays, belonging to no agent.
- The fork's `fork` holds the source thread and the conversation it inherits:
  the source's own conversation up to and including RUN (a fork of a fork
  inherits through it), recorded when it is forked, so later rewinds of the
  source do not change it. It takes the source's harness and options
  (`harness.lock`). `State::conversation` lists the inherited runs, then the
  fork's own runs that are not rewound; `t show`, `read_thread` and the app
  show that conversation.
- No native session is forked (ACP `session/fork` is unstable): the fork's
  first session gets the inherited conversation as a handoff (`run.handoff`).
- The fork gets its own worktree (`worktree.add`) on its own branch
  (`worktree.branch-name`), cut
  from the commit HEAD was on when RUN ended, with the files restored to RUN's
  end checkpoint (`run.checkpoint`), so the turn's changes and everything
  uncommitted before it are uncommitted changes in the fork. A run without an
  end checkpoint forks from the source worktree's current HEAD.
- Fails with ``run `ID` not found`` for a run of another thread, ``thread
  `ID` has no finished run to fork``, ``run `ID` is not finished``,
  ``run `ID` is already rewound`` and ``thread `ID` is closed`` (the
  fork itself must be open).
- A thread can have at most 4 open forks with it as `maker`; one more fails
  with ``thread `ID` already has 4 open forks made by its agent: settle one
  before forking again``, whichever thread is forked. It is checked in the
  commit that makes the fork, so two calls at once cannot both take the last
  place. Settled, archived and deleted forks do not count. A fork without a
  `maker` neither counts nor is limited.

Verify: `cli.thread-fork`; in the app, `app.fork`; agents, `mcp.fork_thread`.

Coverage:

- `tests/thread.rs::fork`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fork` (worktree at the
  checkpoint, handoff with the inherited turns, fork of a fork, errors, the
  limit on an agent's open forks)
- `crates/mikage-protocol/src/state/tests.rs::fork` (snapshot, harness and
  options, source deleted, maker deleted)
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`thread.side-chat`** Ask a side question while a thread keeps working.

Behaviour:

- `start-side-chat {thread, text, attachments}` creates a thread whose parent is
  THREAD, commits `side-chat-started {id}` with it and answers `thread-created`.
  With a prompt the same commit queues it, titled like any first prompt
  (`thread.title`); without one the thread is `Side chat` until its first
  message.
- A side chat is a thread with its own session and queue, so it answers while
  the parent's run goes on and never waits for it. Nothing is added to the
  parent's conversation. Its `fork` has `side` set and holds the parent's
  finished runs that are not rewound; it takes the parent's harness and options
  (`harness.lock`).
- It works in the parent's checkout with the parent's access; no worktree is
  added, except to bring back one that cleanup removed. Its first session gets
  the parent's turns so far, the running one marked `Assistant (still
  working)`, and is told to leave files, git and running processes as they are
  unless the message asks for changes (`run.handoff`).
- While either is working, the other cannot restore files (`thread.rewind`) or
  commit (`worktree.commit`). Restoring also fails once the other has run a tool
  that can write (an edit, a delete, a move, a command or one of an unknown
  kind), until the side chat is deleted, since the checkout may hold its
  changes. One that only read or searched blocks nothing.
- A settled parent is reopened. Fails with ``thread `ID` has not started`` when
  the parent has no harness yet.
- Only a person can start one. Its agent cannot message the parent and the
  parent's agent cannot message it (`mcp.send_message`).

Verify: in the app, `app.side-chat`; or `start-side-chat` over the protocol,
then `t show --json` on both threads.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::side_chat` (answers while
  the parent runs, handoff, shared worktree, no prompt, restore refused, not
  started)
- `crates/mikage-protocol/src/state/tests.rs::side_chat` (inherited runs,
  harness and options, errors)
- `crates/mikage-protocol/src/state/tests.rs::side_chat_conflict`

**`thread.view`** Track what the user has read.

Behaviour:

- A thread is unread when its newest finished run (completed, failed, limited or
  cancelled) is later than the last run recorded by `view-thread {thread, run}`.
  Viewing an older run than the recorded one, or the same run twice, records
  nothing.
- `mark-unread {thread}` forgets the recorded run, so the thread's newest
  finished run is unread again until it is viewed. On a thread with nothing
  recorded it does nothing. Only a person may send it.
- The app drives this (`app.unread`); the CLI never marks threads viewed.

Verify: `view-thread` over the protocol, then `t list --json` shows `viewed` set
to the run; `mark-unread` clears it.

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::decide`
- `crates/mikage-protocol/src/state/tests.rs::unread`

Runs and streaming
------------------

**`run.send`** Queue a prompt in a thread.

Behaviour:

- `send {thread, harness, text, attachments, mode}` records a `queued` run
  (origin `user`) and answers `run-queued`. MODE is `queue`, `steer`, which
  steers the thread's running run with the prompt and runs it next
  (`run.steer`), or `fresh`, which runs it in a new session (`run.fresh`). In
  every mode the thread's pending approvals are declined. `attachments` (optional) are absolute
  paths on the server's machine, each checked to be a file (``attachment `PATH`
  is not a file``), then against the attachment limits below, and kept on the
  run; the harness reads them when the turn
  starts (`harness.acp`, `harness.pi`), and a file it cannot read then fails
  the run with ``failed to read attachment `PATH`: REASON``. Its turn starts when the thread's earlier effects
  finish: the thread's live session is reused, or a new one is started with
  HARNESS (`harness.session`).
- Fails with ``harness `NAME` not found``, `` thread `ID` uses harness `OTHER`
  `` (`harness.lock`), ``thread `ID` not found`` or, when TEXT is blank and
  there are no attachments, `prompt is empty`. On a closed thread it reopens
  the thread first (`thread.close`).
- The attachment limits are `Attachment::admit`'s, for the server and for the
  composer (`app.composer.attach`), and the first one a message breaks is the
  error, naming the file by its NAME:

  | Limit | Refusal |
  | --- | --- |
  | 100 files | `You can attach up to 100 files per message.` |
  | An image type that cannot be sent: `.arw`, `.cr2`, `.cr3`, `.icns`, `.jp2`, `.jxl`, `.nef`, `.orf`, `.psd`, `.raf`, `.rw2`, `.tga`, `.xbm` | `'NAME' is not a supported image type. Attach GIF, JPEG, PNG, or WebP images.` |
  | An empty file | `'NAME' is empty or could not be read.` |
  | 10 MiB for an image (`.gif`, `.jpeg`, `.jpg`, `.png`, `.webp`) | `'NAME' exceeds the 10 MB attachment limit.` |
  | 2 GiB for any other file | `'NAME' exceeds the 2 GB attachment limit.` |
  | 80 MiB of images | `Images can total up to 80 MiB per message. Use smaller images or send fewer at once.` |
- TEXT is at most 120,000 characters (`PromptText`). `mikage-client` refuses a
  longer one with `prompt is N characters; the limit is 120000` before sending;
  the server cannot read such a `send` and answers it with an error
  (`server.commands`).
- If the session cannot start, the run fails with the error text
  (`server.effects`).

Verify: `cli.thread-send` then `cli.thread-watch`.

Coverage:

- `tests/thread.rs::lifecycle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::queue`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::send_declines_approvals`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::attachments` (a missing
  file and an empty one)
- `crates/mikage-protocol/src/attachment.rs::admit` (every limit and its
  message)
- `crates/mikage-provider/src/content.rs::read`
- `tests/thread.rs::attach`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::diff` (sends to a thread
  with a live session)
- `crates/mikage-protocol/src/state/tests.rs::queue`
- `crates/mikage-protocol/src/prompt_text.rs::from_str` (the length limit)

**`run.queue`** Serialise runs within a thread.

Behaviour: a run sent while another run of the same thread is queued or running
stays `queued` until the runs ahead of it end, then starts in the same session,
or in a new one if it is fresh (`run.fresh`).
Queued runs start in the order `State::queue` gives: steers first
(`run.steer`), then the rest, each group oldest first unless a run was moved
(`run.move`) or sent now (`run.steer`); the runs that were not moved keep
their order. Each queued run's
`StartTurn` effect waits until no run of the thread is running, then starts
the thread's next queued run, so one queued later can start first. A thread's
runs are kept in the order they ran, the queued ones last. Threads run in
parallel with each other.

Verify: send `foo` and `bar` back to back to a fake agent that takes a second
per turn; `t show --json` shows the second `queued` while the first is
`running`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::queue`
- `crates/mikage-protocol/src/state/tests.rs::steer` (steers first, runs kept
  in the order they ran)
- `crates/mikage-ui/src/state/tests.rs::submit` (the app sends while a run is
  running, `app.composer.queue`)

**`run.edit`** Change the prompt of a queued run.

Behaviour:

- `edit-run {run, text, attachments}` replaces the prompt and the attachments of
  a queued run (`run-edited`) and answers `done`. The run keeps its id, its
  place in the queue, its origin and whether it is a steer or fresh, and starts
  with the new prompt even if the edit lands while its turn is being prepared.
- Text and attachments are checked as in `run.send`.
- Fails with ``run `ID` not found``, ``run `ID` is not queued``, or
  ``run `ID` is steering the running run`` for a steer sent while a run is
  running (`run.steer`), which the agent may already hold.
- Only a person can edit a queued run: the gate refuses the command to tools.

Verify: `app.composer.queue`; `t show` lists the queued run with the new prompt,
and the run answers it.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::edit` (starts with the
  edited prompt and attachment; empty and no longer queued)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::steer` (a steer the agent
  holds)
- `crates/mikage-protocol/src/state/tests.rs::steer` (keeps its place)
- `crates/mikage-protocol/src/state/tests.rs::errors`

**`run.move`** Move a queued run within its thread's queue.

Behaviour:

- `move-run {run, before}` puts a queued run just ahead of the queued run
  BEFORE, or last when `before` is null (`run-moved`), and answers `done`.
  Only that run changes place; the thread still runs one run at a time, in
  the order `State::queue` gives (`run.queue`).
- Steers stay ahead of the runs queued without one, so RUN and BEFORE must be
  queued the same way.
- Fails with ``run `ID` not found``, ``run `ID` is not queued`` (either run),
  ``run `ID` cannot move before run `OTHER` `` (itself, a run of another
  thread, or across the steers), or ``run `ID` is steering the running run``
  for a steer the agent may already hold (`run.steer`).
- Only a person can move a queued run: the gate refuses the command to tools.

Verify: `app.composer.queue`; `t show --json` lists the queued runs in the new
order, and they run in it.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::reorder` (the moved run
  starts first)
- `crates/mikage-protocol/src/state/tests.rs::reorder` (ahead of a run, last,
  and the moves it rejects)
- `crates/mikage-protocol/src/state/tests.rs::decide` (a steer)
- `crates/mikage-orchestration/src/interleavings.rs::interleavings` (moves
  among generated sends, steers and stops)

**`run.fresh`** Start a new session that knows nothing of the earlier messages.

Behaviour:

- `send` with mode `fresh` queues the run with `fresh: true` on `run-queued`.
  It waits its turn like any queued run and is never steered into the running
  one.
- When its turn comes, the thread's live session ends, with its background jobs
  (`run.jobs`), and a new one starts that neither resumes the agent's previous
  session nor gets a handoff: the first prompt the agent reads is this one. The
  run's `session-started` records it as `since`.
- A fresh run that has started, or failed to, is where the thread's context
  begins (`State::since`). Sessions opened later resume only one with the same
  `since`, and their handoff (`run.handoff`) starts at that run. A fork
  inherits it with the conversation (`thread.fork`).
- A fresh run cancelled while queued changes nothing: the next prompt goes on in
  the session before it. Rewinding a fresh run (`thread.rewind`) brings back
  the context before it, as a handoff; rewinding a later run does not.
- The thread's context window (`run.quota`) ends with the conversation it
  measured, so it is unknown from the fresh start until the new session reports
  one.
- At a usage limit (`run.limit`) a fresh message is a person's message like any
  other: it calls a scheduled resume off and resumes the queue. `Continue where
  you left off.` always goes to the session that hit the limit: ahead of a fresh
  run that is still queued, and into a fresh run's own session when that run was
  the limited one.
- A fresh run still queued when the server restarts stays fresh.
- Agents' tools cannot send one.

Verify: complete a run, then `t send --fresh $THREAD echo`: the answer has none
of the earlier messages.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::fresh` (the exact prompt
  after a fresh start, a handoff, a rewind before and after it, and a fork;
  background jobs end)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fresh_failed`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fresh_limited` (which
  session `Continue` reaches; a scheduled resume called off)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fresh_queued` (queued behind
  a run, cancelled, over a restart; which native session is resumed)
- `crates/mikage-protocol/src/state/tests.rs::since`
- `crates/mikage-ui/src/demo/stage/tests.rs::script` (the browser demo)
- `tests/restart.rs::restart`

**`run.steer`** Steer the running run with a new prompt.

Behaviour:

- `send` with mode `steer` (and `message` with `interrupt`, `task.message`)
  queues the prompt as a steer (`steer: true` on `run-queued`). A steer runs
  next: ahead of every run queued without one, and after steers queued before
  it. A thread with no running run just queues it there.
- If the running run's session has the `steer` capability (Pi,
  `harness.session`), its pending approvals are declined and the prompt goes
  into the running turn (Pi `steer`). When the agent reads it, between steps,
  the running run completes with the stop reason of its last message (normally
  `end_turn`) and the steered run starts in the same turn and session, in one
  commit, after a checkpoint. If the agent settles or is stopped before reading
  it, or the queued steer is cancelled (`run.cancel`), the session withdraws
  it (Pi `clear_queue`) and the run starts later as a turn of its own.
- Otherwise the running run is cancelled as `run.cancel` does: its pending
  approvals are declined and it completes with stop reason `cancelled`. ACP
  has no way to add to a running turn, so steering is cancel and resend. `State`
  keeps the steer that cut it short, when it ends with one queued and the queue
  not paused, which tells it from a run the user stopped (`run.cancel`).
- Once the prompt is queued the command succeeds, even if the running run ends
  before it can be steered or cancelled.
- `steer-run {run}` makes a run that is already queued a steer
  (`run-steered`) and answers `done`: the app's `Send now`
  (`app.composer.queue`). The run takes its place after the steers queued
  before it, ahead of the rest, and then steers the running run as above. With
  no running run and a paused queue, the queue resumes (`run.resume`) and the
  run starts next. Fails with ``run `ID` not found``, ``run `ID` is not
  queued``, ``run `ID` starts a new session`` for a fresh run (`run.fresh`)
  or ``run `ID` is already a steer``. Only a person can send it: the gate
  refuses the command to tools.

Verify: `t send $THREAD wait`, `t send $THREAD bar`, then `t send --steer
$THREAD wait`; `t show --json` lists the first run cancelled, the steered run
running and `bar` still queued.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::reorder` (`steer-run`:
  cancel and resend, ahead of the queued runs; a paused queue resumes)
- `crates/mikage-protocol/src/state/tests.rs::reorder` (`run-steered`: after
  the earlier steers; fresh and already steering rejected)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::queue` (cancel and resend,
  ahead of a queued run)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::steer` (Pi steers natively,
  against the fake Pi, a new prompt and a queued run sent now)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::message`
- `crates/mikage-protocol/src/state/tests.rs::steer` (queue order)
- `crates/mikage-protocol/src/state/tests.rs::steered` (a run cut short by a
  steer, and one the user stopped)
- `crates/mikage-ui/src/view/tests.rs::steer` (the steered run folds)
- `crates/mikage-provider-pi/src/pi.rs::conformance`
- `crates/mikage-provider-acp/src/acp.rs::conformance` (`session cannot
  steer`)
- `crates/mikage-ui/src/state/tests.rs::submit` (⌘Enter steers)
- `crates/mikage-ui/src/demo/stage/tests.rs::script` (the browser demo runs the steer
  next)

**`run.wake`** Record work an agent starts without a prompt.

Behaviour:

- When background work finishes or a scheduled wake-up fires, Claude Code and Pi
  carry on by themselves after their turn has ended. mikage records that as a
  run of its own, with origin `harness`, queued, checkpointed and started in
  one commit. In place of a prompt it names what finished, such as `Background
  command "Run the tests" completed (exit code 0)`, or says `Continued on its
  own` when the agent does not tell. From then on it is an ordinary run:
  it streams, asks for approval, records usage, is unread when it ends, and can
  be stopped, steered or rewound.
- Its `checkpoint` is the `end` of the last run of the thread that started, so
  its changes include what a background command wrote since then.
- Claude Code: with no prompt being answered, a thought, a new tool call, a
  message with a message id or a permission request starts the run, and the
  `usage_update` that carries the session's cost ends it and names its model.
  Late tool call updates, notices, which have no message id, and the output of
  a background subagent (`parentToolUseId`) do not start one. Other ACP agents, whose `initialize` answer has no `claudeCode`
  metadata, never start one: their output between turns is dropped. Claude Code
  names finished work in `_claude/sdkMessage` notifications, which mikage asks
  for when it opens the session. Those that arrive while nothing runs name the
  next run; sending a prompt first forgets them.
- Pi: `agent_start` with no turn running starts the run and `agent_settled`
  ends it.
- Prompts sent meanwhile wait for the run, or steer it, as for any run. A
  prompt about to start when the agent wakes stays queued and runs next. When
  the prompt was already recorded as started, the agent's own turn is stopped
  and not recorded, and the prompt runs.
- Stopping it sends Claude Code `session/cancel`, and the run completes with
  stop reason `cancelled` when Claude Code reports the end. If that never comes,
  stopping it again ends it at once.
- Nobody wrote that text, so handoffs and pull request descriptions leave it
  out, and `t show` prints it after `*` instead of `>`.

Verify: ask Claude Code to run `sleep 10` in the background, end its turn, and
write a file when the command finishes; `t show --json $THREAD` then lists a
second run with origin `harness` and the file in `changes`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::wake` (the recorded run, a
  prompt that waits for one, cancelling, one that calls a scheduled resume off)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::lease` (a prompt that meets
  one is told to wait)
- `crates/mikage-orchestration/src/interleavings.rs::wake_after_start` (a prompt
  that started first)
- `crates/mikage-provider-acp/src/acp.rs::unprompted` (start, end, cost, stop, a
  missing end)
- `crates/mikage-provider-pi/src/pi.rs::unprompted`

**`run.jobs`** List the work an agent has running in the background.

Behaviour:

- Claude Code sends the whole list of its background commands, monitors and
  subagents whenever it changes. mikage keeps the newest one on the session as
  `jobs`, each with a title, a kind (`command`, `subagent` or `other`) and when
  it started. Watchers Claude Code runs for itself are left out.
- The list outlives the turn that started the work, and is emptied when the
  session ends, which also stops the work. Stopping a run does not.
- Pi and other ACP agents report none.

Verify: ask Claude Code to run `sleep 60` in the background and end its turn;
`t show --json $THREAD` lists it under `jobs`. End the session, and `jobs` is
empty and the `sleep` is gone.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::wake` (kept after the turn,
  emptied when the work finishes)
- `crates/mikage-protocol/src/state/tests.rs::apply` (emptied when the session
  ends)
- `crates/mikage-provider-acp/src/acp.rs::unprompted`

**`run.stream`** Stream agent output into the transcript.

Behaviour:

- Agent output arrives as message chunks, thought chunks, tool calls, tool call
  updates, plans, compactions (`run.compaction`) and retries (`run.retry`).
  Each is broadcast at once
  as an `update` `{event, run, session}` and merged into the run's transcript:
  consecutive chunks of one kind join into one `message` or `thought` item, a
  tool call update merges into the newest call with the same id (an update for
  an unknown id is dropped), a plan replaces the previous plan, a
  compaction replaces the one with the same id, and a retry replaces the one
  still retrying, if there is one.
- Adapters map each tool call to a kind (read, edit, delete, move, search,
  execute, think, fetch or other). A call the agent leaves as other, or a Pi
  tool other than `bash`, is `execute` when its input has a string
  `command`.
- Transcript items are persisted as `item-updated` events when a new item starts
  and every 2 seconds while they change, and finally when the turn ends.
- Subscribers that join mid-run receive the transcript so far as a `tail`
  (`server.subscribe`).

Verify: `t watch --json $THREAD` during a run shows `update` lines with
`message-chunk` events, then `item-updated` and `run-completed` events.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::flush_keeps_items` (a write
  that fails is tried again)
- `tests/ui.rs::transcript` (the app shows the streamed answer)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::stream_flushes_new_items`
- `crates/mikage-protocol/src/transcript.rs::push`
- `crates/mikage-protocol/src/tool_detail.rs::merge`
- `crates/mikage-provider-acp/src/normalize.rs::session_update`
- `crates/mikage-provider-pi/src/normalize.rs::started`
- `crates/mikage-ui/src/state/tests.rs::receive` (client side)

**`run.compaction`** Record when a session's context is compacted.

Behaviour:

- A compaction, started by the agent or by its `/compact` command, is a
  `compaction` item in the run's transcript with the harness's id for it and a
  state: `running`, `completed` (with the tokens before and after, as
  `reduction`, when the harness reports both), `failed` (with the harness's
  message, if it gave one) or `stopped`. A harness that does not say when a
  compaction starts yields only the settled item.
- ACP: mikage advertises the `session.compaction` client capability, so the
  agent reports a `compaction_update`: `in_progress` is running, and
  `completed`, `failed` (with its `error`) and `cancelled` are the three ends.
  Any other status is ignored. The update has no sizes. Claude Code's raw
  `compact_boundary` message, which mikage asks for with the session, has
  them (`pre_tokens` and `post_tokens`) and comes just before the
  `completed` update they belong to. Codex reports none. A compaction outside
  a turn is not recorded.
- Pi: `compaction_start` is running. `compaction_end` is stopped when
  `aborted`, completed with its result's `tokensBefore` and
  `estimatedTokensAfter`, and otherwise failed with `errorMessage`.
- A compaction still running when its run ends, however it ends, becomes
  `stopped` (`State::end_run`); `State::check` rejects an ended run that has
  a running one.
- The thread's context window is the smaller one the agent reports after the
  compaction (`run.usage`, `app.composer.context`).
- The app shows it as a row in the run's work (`app.transcript`).

Verify: `--scene compaction`; `t send $THREAD compact`, then `t show --json
$THREAD` has a `compaction` item `completed` with `reduction` `{"after":
8000, "before": 53000}`.

Coverage:

- `crates/mikage-protocol/src/transcript.rs::push`
- `crates/mikage-protocol/src/state/tests.rs::endings` (a running compaction
  is stopped)
- `crates/mikage-protocol/src/state/tests.rs::check`
- `crates/mikage-provider-acp/src/acp.rs::compaction` (the sizes, and the
  context window after it)
- `crates/mikage-provider-pi/src/pi.rs::compaction`

**`run.retry`** Record when a harness retries a failed model request.

Behaviour:

- While a harness waits to send a failed model request again, the run's
  transcript has a `retry` item: the attempt, the limit and the wait in
  milliseconds, where the harness reports them, its reason, and a state:
  `retrying`, `recovered`, `failed` or `stopped`. Each further attempt replaces
  the item that is still retrying; a retry after a settled one is a new item.
- Pi: `auto_retry_start` is retrying, with its `attempt`, `maxAttempts`,
  `delayMs` and `errorMessage`. The next text or thinking Pi streams, or
  `auto_retry_end` with `success`, is recovered. `auto_retry_end` without
  `success` is failed with its `finalError`, or stopped when the run is being
  stopped; the run then fails with the error of Pi's last message
  (`harness.pi`).
- Claude Code: the raw `api_retry` message, which mikage asks for with the
  session, is retrying, with its `attempt`, `max_retries` and
  `retry_delay_ms`. The reason is `HTTP STATUS (KIND)`, or `No HTTP status
  (KIND)` or `No HTTP response` when the request got no status.
- Codex: a `session_info_update` whose `_meta.codex.error` has `willRetry`
  is retrying. The attempt and the limit are the `N/M` in its message
  (`Reconnecting... 2/5`), else one more than the last attempt and no limit.
  It reports no wait. The reason is its `additionalDetails`, else the message.
- ACP agents do not say when a retry worked, so the agent's next output is the
  recovery: at once for a thought, a tool call or a plan, and for a message
  once anything follows it or the turn ends. An agent that gives up writes
  its error as one message and fails the prompt, which is failed; the run's
  failure is the agent's error.
- A retry still retrying when its run ends, however it ends (a cancel, the
  session ending, a restart), becomes `stopped` (`State::end_run`);
  `State::check` rejects an ended run that has one.
- The app shows it as a row among the run's steps (`app.transcript`).

Verify: `--scene retry`; `t send $THREAD retry`, then `t show --json
$THREAD` has a `retry` item `recovered` with attempt 1, limit 3 and reason
`HTTP 529 (overloaded)`; `t send $THREAD exhaust` leaves one `failed` in a
failed run.

Coverage:

- `crates/mikage-protocol/src/transcript.rs::push`
- `crates/mikage-protocol/src/state/tests.rs::endings` (a retry still
  retrying is stopped)
- `crates/mikage-protocol/src/state/tests.rs::check`
- `crates/mikage-provider-acp/src/acp.rs::retry` (Claude Code's and Codex's
  reports, a recovery and giving up)
- `crates/mikage-provider-pi/src/pi.rs::retry` (a recovery by output and by
  `auto_retry_end`, and giving up)

**`run.complete`** End a run.

Behaviour: when the agent finishes a turn the run becomes `completed` with a
stop reason (`end-turn`, `cancelled`, `max-tokens`, `max-turn-requests`,
`refusal` or `other`, which is also any stop reason mikage does not know),
`failed` with a message or `limited` (`run.limit`). If the session is closed
mid-turn the run fails with `session ended`. Pending approvals of the session
expire (`approval.expire`), a compaction still running (`run.compaction`) and
a retry still waiting (`run.retry`) are stopped, and the thread's diff is
refreshed (`diff.changes`).

Verify: a fake agent returning each ACP stop reason; `t show` prints the
matching `[...]` tag.

Coverage:

- `tests/thread.rs::lifecycle` (`end_turn`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-provider-acp/src/acp.rs::conformance`
- `crates/mikage-provider-pi/src/pi.rs::conformance`
- `crates/mikage-provider-pi/src/pi.rs::stop_reason` (Pi's `error` and
  `length`)
- `crates/mikage-provider-acp/src/answer.rs::stop_reason` (an ACP stop reason
  mikage does not know)

**`run.cancel`** Stop a run.

Behaviour:

- `cancel {run}` on a queued run marks it `cancelled` at once; it never starts.
  A queued steer is also withdrawn from the live session holding it
  (`run.steer`). If the run was waiting for its session to start, also for the
  new session to take the thread's choices, the start is abandoned and the
  agent stopped, so the next run starts a fresh session instead of waiting
  behind an agent that never answers.
- On a running run it declines every pending approval of the session, then
  asks the agent to stop (ACP `session/cancel`, Pi `abort`); the run then completes
  with stop reason `cancelled` when the agent answers, also when it answers
  with an error instead. A cancel that reaches the
  agent before the turn starts ends that turn as cancelled without prompting.
- `stop {run}` is the app's Stop: it cancels a running run the same way, and
  first pauses the thread's queue (`queue-paused`) when runs are queued behind
  it, so they wait for `run.resume`. A stop with nothing queued pauses nothing.
- Fails with ``run `ID` not found`` or ``run `ID` is not running``.

Verify: `cli.thread-cancel`; `app.stop` for `stop`.

Coverage:

- `tests/thread.rs::cancel`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cancel` (the fake agent
  ends the turn only on `session/cancel`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cancel_declines_approvals`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::abandon` (an agent that
  never answers `initialize`, and one that never answers
  `session/set_config_option`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::queue`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::stop`
- `crates/mikage-provider-acp/src/acp.rs::conformance` and
  `crates/mikage-provider-pi/src/pi.rs::conformance` (an agent that ends the
  turn as cancelled, and one that answers the prompt with an error)

**`run.resume`** Resume a paused queue.

Behaviour:

- While a thread's queue is paused (`run.cancel`), its queued runs stay
  queued, including runs that agents, tasks and automations queue later, and
  across a restart (`server.recover`). A running run is not affected.
- `resume {thread}` records `queue-resumed` and starts the queued runs in
  `run.queue` order. It fails with ``thread `ID` queue is not paused``.
- Closing, archiving or rewinding a thread (`thread.close`) ends the pause.
- A user `send` to a paused thread resumes it in the same commit: the queued
  runs go first, then the new prompt. `message` from an agent does not.
- Force stop: when the harness ignores a stop, `end-session` fails the run with
  `session ended` (`harness.session-end`) and the queue stays paused until
  `resume`, which starts the next run in a new session.

Verify: `--scene paused`; or UI script: send `wait`, type `foo`, Enter,
Escape; read `paused` (`Paused · 1 queued`), tap `resume`; `t show` lists
`foo` answered `bar`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::stop` (resume, a send
  resumes, no pause without a queue, errors)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::force_stop` (the fake
  agent's `stuck` prompt)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::effects_resume_after_restart`
- `crates/mikage-protocol/src/state/tests.rs::reopen` (closing resumes)
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `crates/mikage-ui/src/demo/stage/tests.rs::script` (the browser demo pauses and
  resumes)

**`run.limit`** Stop at a provider's usage limit.

Behaviour:

- A prompt that an ACP agent refuses with the error code `-32003` (quota
  exceeded), as Claude Code and Codex do, ends its run as `limited`
  (`run-limited`) with the agent's message and, when it gives one, the reset
  time. The text of a message is never matched. Pi has no such code, so its
  runs just fail.
- The same commit pauses the thread's queue (`queue-paused`) when runs are
  queued behind it, so they do not run into the limit one after another.
- The thread is at its limit while that run is the last one that started and
  nothing queued is about to start. A finished task whose run was limited is
  `failed` with the message (`task.wake`).

Verify: `t send $THREAD limit`; `t list` shows `limited`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::limit`
- `crates/mikage-protocol/src/state/tests.rs::limit`
- `tests/thread.rs::limit`

**`run.limit-resume`** Continue after a usage limit.

Behaviour:

- `resume-limited {thread, when}` with `now` sends `Continue where you left
  off.` as the person, ahead of the queued runs, and resumes the queue.
- `at-reset` does so when the limit resets: it records `queue-resuming` with
  the time, which holds the queue until then. `serve` sends the message from
  the same timer as `thread.snooze`, also after a restart and when the time
  passed while it was down. Such a thread is never settled for being inactive
  (`thread.settle-inactive`).
- `never` calls it off. The queue stays paused, or flows again when nothing
  is queued.
- A `send` from a person, `resume` (`run.resume`), closing, archiving and
  rewinding call it off too, and so does a run the agent starts on its own
  (`run.wake`), as `never` does. If the provider refuses again, the thread is
  at a new limit and nothing is scheduled.
- Errors: ``thread `ID` is not at a usage limit``, ``usage limit of thread
  `ID` has no reset time`` and ``thread `ID` is not set to resume at a
  reset``. A failed resume logs `` error: failed to resume thread `ID`: CAUSE
  ``.

Verify: `cli.thread-resume`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::limit` (at the time, not
  before; now; called off, also by a person's message; when the time passed
  while `serve` was down)
- `crates/mikage-protocol/src/state/tests.rs::limit` (what calls it off)
- `tests/thread.rs::limit` (across a restart)

**`run.handoff`** Carry context into a session that could not resume.

Behaviour: when a thread starts a new session that did not resume the agent's
previous one, the first prompt that reaches the agent is prefixed with `This
conversation continues from an earlier session that could not be resumed. The
conversation so far:` followed by `User: PROMPT` and `Assistant: MESSAGES` for every completed, failed or limited run
of the thread's conversation (a fork's inherited runs first, `thread.fork`)
that is not rewound (`thread.rewind`), from the latest fresh start on
(`run.fresh`), and `Continue from here.`. A thread with
no finished runs gets no prefix. A side chat's prefix (`thread.side-chat`) opens
with `This is a side chat about another conversation, which goes on without it
in this same checkout. That conversation so far:`, also has the parent's turns
since it was started and the one still running, and ends with `Answer the message
below. Leave files, git and running processes as they are unless it asks you to
change them.` A prompt the agent answers with an error (ACP) or rejects (Pi)
has not reached it: the next prompt carries the prefix again.

Verify: complete a run, restart `serve`, then `t send $THREAD echo`; the
fake agent lacks `loadSession`, so its answer repeats the prefix it received.

Coverage:

- `tests/restart.rs::restart` (the second session cannot resume, so it gets the
  handoff, echoed back by the agent)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::history`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::rewind` (rewound runs left
  out)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fork` (inherited runs)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::side_chat` (the running
  turn)
- `crates/mikage-provider-acp/src/acp.rs::conformance` and
  `crates/mikage-provider-pi/src/pi.rs::conformance` (handoff text reaches the
  agent once, also after a prompt whose attachment is missing and one the
  agent rejects)

**`run.checkpoint`** Snapshot the worktree when a run starts and ends.

Behaviour: when a queued run's turn starts, after its session is ready and
before the prompt is sent, the server writes the worktree's tracked and
untracked files (not ignored ones) to a tree in the object database, commits it
on top of `HEAD` and points `refs/mikage/checkpoints/THREAD/RUN` at it. The
branch, index and files the agent sees are untouched. The run records the
commit as `checkpoint` (`run-checkpointed`). A failed snapshot is logged and
the run starts without one. When a checkpointed run's turn ends (or is
steered), before it completes, the server snapshots the worktree again to
`refs/mikage/checkpoints/THREAD/RUN-end` and records the commit as `end`,
with the files the turn changed (`path`, `additions`, `deletions`) as
`changes` (`run-diffed`); a failed snapshot is logged and the run completes
without one. Runs failed by a restart have no end checkpoint. Deleting the
thread (`thread.delete`) deletes its checkpoint refs; closing it keeps them, so
a reopened thread can still be rewound.

Verify: `t send $THREAD foo`; `t show --json $THREAD` shows the run's
`checkpoint`, `end` and `changes`, and `git for-each-ref
refs/mikage/checkpoints` in the repository lists both.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::rewind`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::turn_diff`
- `crates/mikage-protocol/src/state/tests.rs::rewind`
- `crates/mikage-orchestration/src/repository.rs::checkpoint`
- `crates/mikage-protocol/src/state/tests.rs::errors` (`is not queued`, `has no
  checkpoint`, `already has an end checkpoint`)

**`run.summaries`** Label finished groups of steps with a generated summary.

Behaviour:

- A run's transcript splits into groups of steps: each stretch of thoughts
  and tool calls between messages or compactions (`run.compaction`), with
  plans left out (`Transcript::groups`). The server and the app split it the same way, so
  a group's first item index names it on both sides. A group is finished when
  a message follows it or the run ends.
- When a flush finishes a group, or a run ends, and `text.summaries` is on
  for the thread's project, the server queues a `summarize` effect for every
  finished group with at least 3 tool calls and no summary yet. It runs
  outside the thread's lane (in one lane shared by all generated text), so it
  never waits for the run, and it asks for every such group of the run in one
  request, capped at 6 000 characters of prompt. A run makes at most 6
  requests; later groups keep the tally.
- The request names the user's prompt, the message before each group, and
  each tool call's kind, title and paths (relative to the worktree), never
  tool output, diffs, file contents or thoughts. It goes to `text.harness`,
  else the thread's harness, else the first enabled one, with
  `harness.NAME.text-model` (`harness.text`), and gives up after 30 seconds.
- A reply with one summary per group records `steps-summarized` (`run`,
  `first`, `summary`) for each of 1 to 80 characters; a group whose summary is
  not keeps the tally, and the run's next request asks for it again. A reply
  with another number of summaries, or none that fits, fails the effect, logged
  to `serve.log`, and the groups keep the tally. `State` rejects a summary that
  is empty or longer than 80 characters, and one for a group that is not
  finished.
- In a folded run, a summarized group's header (`run-ID/group-N`) shows the
  summary (`run-ID/group-N/summary`) instead of the tally
  (`run-ID/group-N/tally`), with the tally on hover and the group's icon
  kept. A summary that arrives while the run is on screen crossfades in place.
- The demo labels its finished groups the same way.

Verify: `--scene summary`; `t send $THREAD` a prompt that makes Claude Code
read several files, then `t show --json $THREAD` shows the run's
`summaries`.

Coverage:

- `crates/mikage-protocol/src/transcript.rs::groups`
- `crates/mikage-protocol/src/state/tests.rs::steps_summarized`
- `crates/mikage-protocol/src/state/tests.rs::errors` (`has no finished group
  of steps`, `must have 1 to 80 characters`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::queue_summaries`,
  `summarize`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::summarizable`
- `crates/mikage-orchestration/src/summarizing.rs::enqueue`
- `crates/mikage-orchestration/src/effect.rs::lane`
- `crates/mikage-orchestration/src/step_group.rs::action`, `new`
- `crates/mikage-orchestration/src/summary_prompt.rs::render`
- `crates/mikage-ui/src/component/part.rs::split`
- `crates/mikage-ui/src/demo/stage/tests.rs::script`

**`run.suggestion`** Predict the user's next message after a turn.

Behaviour:

- When a run the user started ends with `end-turn`, is the last run of its
  thread (nothing queued or running after it) and `text.suggestions` is on for
  the thread's project, the server queues a `suggest` effect. It runs in the
  lane shared by all generated text, so it never holds up the thread, is not
  retried and gives up after 30 seconds.
- The request holds the run's prompt (cut to 1,000 characters) and its last
  message (cut to 2,000), head and tail kept, never tool calls or thoughts. It
  goes to `text.harness`, else the thread's harness, else the first enabled
  one, with `harness.NAME.text-model` (`harness.text`). A run without a message
  asks for nothing.
- A JSON reply with a prompt of 1 to 120 characters is recorded as
  `prompt-suggested` (`run`, `prompt`). Any other reply records nothing. A
  generation that fails is logged to `serve.log` and shows nowhere else.
- A suggestion belongs to its run. It counts only while that run is the last
  one of its thread and is not rewound (`State::suggestion`), so a queued, sent
  or rewound message ends it. One that arrives after a newer run was queued, or
  after the setting was turned off, is dropped, and `State` rejects it with
  ``run `ID` takes no suggestion``.
- `text.suggestions` `false` stops the requests and hides what was suggested.
- The web demo suggests a message a moment after each scripted turn.

Verify: `t send $THREAD foo`, then `t show --json $THREAD` shows `baz` as the
run's `suggestion`.

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::suggestion` (hidden by the
  setting, a rewind, a queued run and a cancelled one)
- `crates/mikage-protocol/src/state/tests.rs::errors` (`takes no
  suggestion`, `must have 1 to 120 characters`)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::suggest` (none after a
  stopped turn or with the setting off)
- `crates/mikage-orchestration/src/reply.rs::suggestion`
- `crates/mikage-orchestration/src/suggestion_prompt.rs::render`
- `crates/mikage-orchestration/src/effect.rs::lane`, `retryable`
- `crates/mikage-ui/src/demo/stage/tests.rs::script`

**`run.usage`** Record the usage a harness reports for each run.

Behaviour:

- Usage is recorded only as the harness reports it; mikage prices nothing.
  Each report is a `usage-recorded` event with the time, the run and its
  usage: tokens by kind (uncached input, cache read, cache write, output, and
  the reasoning part of output), the model when known, the cost and its
  currency when reported, and the context window's used and total tokens.
- ACP: the context comes from the last `usage_update` of the turn, so after a
  compaction (`run.compaction`) it is the smaller window, and the cost
  from its `cost`, which agents report as the session's running total, so a
  run's cost is the increase since the previous turn, also in a session resumed
  after a restart (`State::spent`), or the whole amount when the total fell or
  changed currency. Tokens come from the prompt response's
  `usage`, whose uncached input is `totalTokens` less output and cache tokens,
  and the model from the response's `_meta.quota.model_usage` entry with the
  most tokens. One report per turn, when anything was reported.
- Pi: every assistant `message_end` is one report, with its model, tokens and
  `cost.total` in US dollars; a cost of zero counts as unreported. Pi reports
  no context window here.
- `State::usage` keeps every report sorted by time, with the run's session
  and harness, and keeps it when the thread is deleted; `State::usage_between`
  returns a time window without a scan. A report for a run that is not running
  is rejected.

Verify: `mikage run 'usage 0.5'`, then `mikage usage` (`cli.usage`).

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::usage`
- `crates/mikage-protocol/src/state/tests.rs::spent`
- `crates/mikage-protocol/src/usage_total.rs::add`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::resume` (the cost of a
  resumed session)
- `crates/mikage-provider-acp/src/answer.rs::usage`
- `crates/mikage-provider-acp/src/acp.rs::usage` (running cost, a reset, no
  cost)
- `crates/mikage-provider-pi/src/pi.rs::usage`
- `crates/mikage-provider-pi/src/pi_usage.rs::usage` (a cost of zero)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::usage`
- `tests/usage.rs::usage`

**`run.quota`** Record the usage limits a harness reports.

Behaviour:

- ACP agents with the `quota` capability push `quota/status_update` during a
  session. The adapter turns each into mikage's own `Quota`: pools (id, label,
  description, `available`, `exhausted` or `unavailable`) of meters (id,
  label, percent used, remaining and unit, window length in seconds from its
  ISO 8601 duration, reset time). Malformed pools and meters are skipped, an
  unknown pool state or unreadable reset time is left out, and nothing of the
  unstable schema reaches the log.
- A snapshot that differs from the harness's last one is a `quota-updated`
  event with the time, the quota and the session; an identical one is
  dropped. `State::quotas` keeps the latest per harness; a report for an
  unknown session is rejected.
- The last context window a run reports (`run.usage`) is the thread's, from
  `State::context`, until the conversation it measured ends: with a rewind
  (`thread.rewind`), when a fresh run starts or fails to (`run.fresh`), or with
  the thread.
- Pi reports no limits.

Verify: `mikage run quota` records one snapshot per change.

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::quota`
- `crates/mikage-protocol/src/state/tests.rs::usage` (the thread's context)
- `crates/mikage-provider-acp/src/normalize.rs::quota`
- `crates/mikage-provider-acp/src/acp.rs::usage` (pushed snapshots)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::quota`

Harnesses and models
--------------------

**`harness.list`** List harnesses.

Behaviour: `harnesses` answers the built-in harnesses (`server.harness-config`)
sorted by name, each with its name, label, program, args, env and `enabled`.
The app fetches it once per connection and overlays the `harness.NAME.*`
settings from the log with the same `Settings::harnesses` the server uses, so
added harnesses and overrides appear as soon as their `setting-changed`
arrives. The model picker rail shows the labels and hides a disabled harness
unless the thread is locked to it.

Verify: protocol `harnesses`; with the e2e setup the answer names
`antigravity`, `claude-code`, `codex`, `cursor`, `fx`, `kiro`,
`opencode`, `pi`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::harnesses`
- `crates/mikage-protocol/src/state/tests.rs::harnesses`
- `crates/mikage-ui/src/state/tests.rs::listed`

**`harness.probe`** Check each harness at startup.

Behaviour:

- `serve` probes every enabled harness in the background and records
  `harness-probed {harness, probe}` twice: first with `status` `checking`
  (keeping the last probe's sign-in methods, options, account and version),
  then with the outcome: `ready`, `unauthenticated`, `warning` (the agent
  started but could not be fully checked), `error` or `missing` (its program
  is not installed). A probe carries the agent's version, a version verdict
  (`support`: `supported`, `limited`, `unsupported` or `broken`, from the
  harness's `versions`, see `server.harness-config`; none without a version
  or a policy), the signed-in account, its sign-in methods (each `agent` or
  `terminal`), its config options (the model, reasoning and mode catalog the
  picker shows before any session exists) and a message. A disabled harness is
  recorded as `disabled` and not started.
- ACP: spawn the agent, send `initialize` (declaring terminal sign-in), then
  `auth/status` when the agent advertises it, then `session/new` in the system
  temporary directory without MCP servers, and stop the agent. `auth/status`
  answering `unauthenticated` makes the probe `unauthenticated` without a
  session; its active account's label (else its first) is the account.
  `session/new` succeeding makes it `ready` with the session's config
  options, failing with `auth_required` `unauthenticated`, and failing
  otherwise `warning` with the cause chain (``agent returned error for
  `session/new`: foo``). A spawn that finds no program is `missing`
  (``failed to spawn agent `/foo`: No such file or directory (os error 2)``);
  any other failure to start or initialize is `error` with the cause chain,
  or `` `NAME` did not start within 120 seconds ``.
- Pi: run `pi --mode rpc --version`, `get_state`, `get_available_models` and
  `get_available_thinking_levels`; `ready` with the `model`, `thinking` and
  `mode` options when a model is configured, `unauthenticated` with the
  terminal method `Log in` (``Run `pi` and sign in with /login``) when none
  is, `missing` when `pi` is not installed, `warning` when `--version`
  answered but RPC failed, `error` otherwise, with a 60 second limit.
- After a session starts for a harness whose probe is not `ready`, it is probed
  again.
- `probe {harness}` probes that harness again the same way (`checking`, then
  the outcome), and `probe` without a harness every enabled one; an unknown
  or disabled harness fails with `` harness `NAME` not found `` or `` harness
  `NAME` is disabled ``. The app sends it from Refresh in Settings and in the
  composer notice.
- Every re-check interval (five minutes unless `settings.configure` sets
  another; a new interval applies at once) `serve` probes every enabled
  harness again in the background, without `checking`, and records an outcome only when it
  differs from the harness's current probe, so an unchanged harness adds
  nothing to the log.

Verify: `t watch --json` or a subscription after `serve` starts shows a
`checking` and an outcome `harness-probed` per harness; a harness whose program
does not exist reports `missing`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::probe`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::probe_config`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::refresh`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::reprobe`
- `crates/mikage-provider-acp/src/acp.rs::probe`
- `crates/mikage-provider-acp/src/acp.rs::probe_account`
- `crates/mikage-provider-pi/src/pi.rs::probe`

**`harness.unauthenticated`** Report an agent that needs sign-in.

Behaviour: when opening a session fails because the agent requires
authentication (ACP error code `auth_required`, or Pi with no model), the
harness's probe becomes `unauthenticated` and the run fails with `` `NAME` is
not signed in ``. The app shows `Sign in to NAME` (`app.composer.strip`) and
the harness's sign-in methods (`harness.sign-in`).

Verify: a fake agent that answers `session/new` with error code -32000; `t show`
prints ``[failed: `claude-code` is not signed in]``.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::unauthenticated`
- `crates/mikage-provider-acp/src/acp.rs::open_error`
- `crates/mikage-provider-pi/src/pi.rs::open_unauthenticated`
- `crates/mikage-ui/src/component/composer.rs::unavailable`

**`harness.sign-in`** Sign in to a harness from the app.

Behaviour:

- A probe lists the harness's sign-in methods, each `agent` (the agent signs
  in itself, ACP `authenticate`) or `terminal` with the command to run: the
  harness's program and arguments, then the method's arguments, preceded by
  the method's environment (ACP terminal auth; mikage declares
  `clientCapabilities.auth.terminal`). Pi's `login` method is `terminal` with
  Pi's own command, where the user runs `/login`.
- `sign-in {harness, method}` for an `agent` method of the harness's current
  probe records the probe as `checking`, answers `done`, and in the background
  starts the agent, sends `authenticate` and probes again, recording the
  outcome (`harness.probe`). A failed or timed-out (ten minutes)
  `authenticate` records the previous probe with `` failed to sign in to
  `NAME` with `METHOD`: CAUSE `` as its message. Any other method fails with
  `` harness `NAME` has no sign-in method `METHOD` ``; a disabled or unknown
  harness fails as for `probe`.
- In the app a signed-out harness's card in Settings → Providers shows each
  method: an `agent` method's description and a button named after it
  (`provider-NAME/sign-in-ID`, sends `sign-in`), a `terminal` method's
  `` Run `COMMAND` in a terminal, then Refresh `` and `Copy command`, which
  copies it (`Copied` for a moment). The composer notice's `notice-sign-in`
  signs in with the first `agent` method. The web demo signs in at once.

Verify: `--scene providers` and `--scene signed-out`; against a harness with
`FAKE_AGENT_AUTH=PATH`, `Sign in` on its card turns it to `Checking provider
status`, then `Authenticated · foo`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::sign_in`
- `crates/mikage-provider-acp/src/acp.rs::probe`
- `crates/mikage-provider-pi/src/pi.rs::probe`
- `crates/mikage-provider/src/command_line.rs::command_line`
- `crates/mikage-ui/src/component/composer.rs::unavailable`

**`harness.session`** Start an agent session for a thread.

Behaviour:

- Starting a turn on a thread with no live session (`run.send`) waits
  until no thread sharing the worktree is still adding or setting it up, then
  spawns the agent in the worktree, opens a session, records `session-started`
  with the agent's native session id and the session's capabilities.
- Capabilities say what the session can do: `configure` (it reports config
  options, `harness.config`), `steer` (native steering, `run.steer`),
  `load-session` (resume), `list-sessions`, `image-prompts`,
  `audio-prompts`, `embedded-context`, `mcp-http` and `mcp-sse`. Pi
  declares `configure`, `image-prompts`, `load-session`, `mcp-http` and
  `steer`; an ACP agent declares what its `initialize` advertises, plus
  `configure` when the session reports config options or modes. The provider
  `conformance` test exercises each declared capability and checks that an
  undeclared steer fails with `session cannot steer`.
- It resumes the agent's previous session for the same thread and harness when
  the agent supports it (ACP `loadSession`; Pi `--session-id` with existing
  messages), otherwise it opens a new one and the first turn carries a handoff
  (`run.handoff`).
- It issues MCP credentials for the session (`mcp.credentials`).
- It passes the user's enabled MCP servers with their secrets
  (`server.mcp-servers`).
- Errors: ``thread `ID` not found``, ``worktree for thread `ID` failed:
  MESSAGE``, ``harness `NAME` not found``, `` thread `ID` uses harness `OTHER`
  ``, `` failed to open session with `NAME` `` (with the cause), `` `NAME` is
  not signed in ``.

Verify: `cli.run` or `cli.thread-send`; `t list --json` then shows `harness`
set.

Coverage:

- `tests/thread.rs::lifecycle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::errors`
- `crates/mikage-provider-acp/src/acp.rs::open_error`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::open_failure` (a run that
  cannot open its session fails with the cause)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::resume` (the previous
  session of the same thread is loaded)
- `crates/mikage-provider-acp/src/acp.rs::conformance` (resume, capabilities)
- `crates/mikage-provider-pi/src/pi.rs::conformance` (resume, capabilities)

**`harness.session-end`** End an agent session.

Behaviour: `end-session {session}` stops the agent, waits for its event loop to
finish and kills the agent's process group, so nothing the agent started keeps
running (unless it left the group), expires the session's pending approvals with reason `session ended`,
revokes its MCP credentials and records `session-ended`. An unknown or already
ended session fails with ``session `ID` is not live``. A prompt sent while a
session is ending waits for it before the next session starts, so a thread never
has two agents. A turn still running
fails with `session ended`, in the same commit. An agent that exits on its own
ends its session the same way, even if a process it started still holds its
output, and the next queued prompt starts a new one. So does an agent that takes
nothing of what mikage is writing to it for two minutes; the prompt being written
fails with a message that ends in `agent stopped reading`. An agent that reads
slowly goes on.

Verify: `cli.run` ends its session; `cli.thread-close` ends all of a thread's
sessions.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::send_while_ending` (a
  prompt waits while the old agent is held open; other threads go on)
- `tests/run.rs::run`
- `tests/thread.rs::lifecycle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::tools` (credentials revoked)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::crash` (the agent exits, a
  queued prompt runs in a new session)
- `crates/mikage-provider-acp/src/agent.rs::exit` (a child still holds the output)
- `crates/mikage-provider-acp/src/agent.rs::stall` (an agent that stops reading, and
  a slow one)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session_over` (one commit)

**`harness.lock`** Keep one harness per thread.

Behaviour: the first session of a thread fixes its `harness`. Later sends,
sessions and delegated wakes with a different harness fail with `` thread `ID`
uses harness `HARNESS` ``.

Verify: `t send $THREAD foo`, then `t send --harness codex $THREAD foo` exits 1
with that message.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::harness_locked`

**`harness.config`** Change model, reasoning and mode.

Behaviour:

- Sessions report config options (each with `id`, `name`, `category` such as
  `model`, `thought_level` or `mode`, `current` and `values`); they are stored
  on the session.
- `configure {thread, option, value}` records the choice on the thread
  (`config`), then, if the thread has a live session, applies it and records the
  session's new options. A value the agent rejects fails with `` failed to set
  `OPTION` to `VALUE` `` after the thread choice is recorded. A closed thread
  refuses it with `` thread `ID` is closed ``.
- When a thread's first session starts, the saved defaults for its harness
  (`settings.configure`) are recorded as the thread's choices for every option
  it has none for.
- When a later session starts, each recorded choice that differs from the
  session's current value is applied again, the model first, since it can change
  what the other options offer. A `mode` choice the session does not offer is
  replaced by its mode ceiling (`task.delegate`). If the agent rejects the mode,
  the session ends and the run fails with `` failed to set `OPTION` to
  `VALUE` ``, so a run never has more access than was chosen; any other rejected
  choice is logged and the session keeps the agent's value.
- Pi reports `model` (values `provider/model`), `thinking` and `mode`
  (`full-access` or `manual`, see `harness.pi`).
- An ACP agent that reports session modes but no config options gets one
  option `mode` (category `mode`, named `Mode`) listing its modes; choosing a
  value sends `session/set_mode`, and `current_mode_update` notifications
  update it.

Verify: `cli.thread-config`.

Coverage:

- `tests/thread.rs::lifecycle`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::configure`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::configure_while_starting` (a
  choice made meanwhile wins)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_mode` (a mode the
  session does not offer)
- `crates/mikage-provider-acp/src/acp.rs::conformance`
- `crates/mikage-provider-acp/src/acp.rs::modes`
- `crates/mikage-provider-pi/src/pi.rs::conformance`
- `crates/mikage-protocol/src/state/tests.rs::apply`

**`settings.configure`** Change settings.

Behaviour:

- `configure-settings {changes}` records one `setting-changed {key, scope,
  value?}` per change, all in one commit. The keys, with their defaults and
  scopes, are one registry (`Definition::all`, [configuration](configuration.md)),
  which `mikage config schema` prints.
  `scope` is `global` (all projects) or
  `project:ID` (an override for that project). A missing value clears it.
- A value resolves from the project's override, else all projects, else the
  key's default. A harness's option defaults merge the same way, option by option.
  Resolution reports the scope a value came from, or none for the default.
- New threads use them: the hero (`app.picker`), `send`
  without a harness on a thread that has none (`cli.thread-send`, `cli.run`),
  `cli.automation`, and the first session of every thread, delegated children
  included (`harness.config`, `task.delegate`).
- Errors: `` harness `NAME` not found `` (also for an option or default
  harness that is neither built in nor added), `` project `ID` not found ``,
  `` setting `KEY` cannot be set in scope `SCOPE` `` (the re-check interval
  is global only) and `` setting `KEY` must be KIND, not `VALUE` ``.
- Logs written before migration 14 hold `settings-configured`; opening one
  rewrites each into `setting-changed`.

Verify: `--scene threads`; in the app, Settings → Threads, pick `codex`; `t send $THREAD foo` on a new thread
starts a `codex` session (`t show --json`).

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::settings` (resolution with source and
  clearing)
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `crates/mikage-protocol/src/setting_key.rs::from_str`
- `crates/mikage-protocol/src/kind.rs::accepts`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::defaults_rejected` (the
  model is applied first; a rejected mode ends the session)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::defaults` (a new thread
  takes the saved harness and options; an unknown harness)
- `crates/mikage-ui/src/view/tests.rs::defaults`
- `crates/mikage-ui/src/state/tests.rs::options`

**`harness.commands`** Publish the agent's slash commands.

Behaviour: commands the agent advertises (name, description, input hint) are
stored on the session whenever the list changes, and feed the composer's slash
menu (`app.composer.slash`). Pi's commands are read once when the session opens.

Verify: `t send $THREAD commands`; `t watch --json` shows `session-commands`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::commands`
- `crates/mikage-provider-acp/src/normalize.rs::commands`
- `crates/mikage-provider-pi/src/pi.rs::commands`
- `crates/mikage-protocol/src/state/tests.rs::apply`

**`harness.acp`** Drive ACP agents.

Behaviour:

- The agent is spawned with the harness's program, args and env, initialised at
  ACP protocol version 1 (any other version fails with `` unsupported protocol
  version `N` ``), and given a `mikage` MCP server: over HTTP with an
  `Authorization: Bearer TOKEN` header when the agent advertises HTTP MCP,
  otherwise over stdio as `mikage mcp-bridge` with `MIKAGE_MCP_TOKEN` and
  `MIKAGE_MCP_URL` (`cli.mcp-bridge`).
- The user's MCP servers (`server.mcp-servers`) follow it in `session/new`
  and `session/load`: one with a command as a stdio server, which every ACP
  agent accepts, and one with a URL as an `http` server with its headers,
  only when the agent advertises HTTP MCP; otherwise it is left out.
- With `instructions = "prompt"` (the default) the mikage instructions are sent
  as the first text block of the turns of a new session until the agent answers
  one without an error; with `"server"`
  (built-in `claude-code`) they are only the MCP server's instructions.
- Only `session/request_permission` is served among agent-to-client requests;
  any other request gets a method-not-found error.
- A run's attachments follow the prompt text: `.png`, `.jpg`, `.jpeg`, `.gif`
  and `.webp` files go as base64 `image` blocks when the agent advertises
  `promptCapabilities.image`; every other file, and images otherwise, go as
  `resource_link` blocks (`file://PATH`), which every ACP agent accepts.
- Stopping a run answers the agent's open permission requests, and any it sends
  before the turn ends, with `cancelled`.
- A line that does not parse is logged and skipped. If it answers a request,
  that request fails with `Parse error`, so a turn never waits for a reply that
  was lost.
- A line over 160 MiB is logged and ends the session.
- An error the agent answers with shows its message, then its `data` when that
  is a string or has a `details` string, cut to 8,000 characters in all. Any
  other `data` is left out, since an agent may echo what it was sent, such as
  the session's token.
- An agent that answers a prompt and exits at once still completes the turn.
- mikage advertises the `session.compaction` client capability, so agents
  report a compaction as such instead of as a tool call (`run.compaction`).
- A model request the agent is retrying is recorded from Claude Code's raw
  `api_retry` message and Codex's `session_info_update` (`run.retry`).
- Loading a session skips the history the agent replays but keeps the slash
  commands it reports. A session that cannot be loaded is logged, and a new one
  starts in its place.

Verify: a fake agent that logs its `session/new` and first `session/prompt`
lines.

Coverage:

- `crates/mikage-provider-acp/src/acp.rs::mcp`
- `crates/mikage-provider-acp/src/acp.rs::server` (a command, a URL, a URL
  without HTTP MCP)
- `crates/mikage-provider-acp/src/acp.rs::instructions`
- `crates/mikage-provider-acp/src/acp.rs::connect`
- `crates/mikage-provider-acp/src/acp.rs::conformance`
- `crates/mikage-provider-acp/src/acp.rs::interrupt`
- `crates/mikage-provider-acp/src/acp.rs::resume`
- `crates/mikage-provider-acp/src/acp_session.rs::answer_then_exit`
- `crates/mikage-provider-acp/src/acp_session.rs::block`
- `crates/mikage-provider-acp/src/client.rs::bad_line`
- `crates/mikage-provider-acp/src/remote_error.rs::message`
- `crates/mikage-provider/src/lines.rs::next` (a line that is too long)
- `tests/thread.rs::attach` (the fake agent's `link` scenario echoes the
  `resource_link` URI)
- `crates/mikage-provider-acp/src/client.rs::unknown_request`
- `crates/mikage-provider-acp/src/client.rs::permission`
- `crates/mikage-provider-acp/src/agent.rs::spawn`
- `crates/mikage-provider-acp/src/agent.rs::spawn_error`

**`harness.pi`** Drive Pi in RPC mode.

Behaviour:

- Pi starts with a generated extension that registers the mikage MCP server
  (`delegate_task` and `cancel_task` listed directly, the rest deferred) and
  adds the mikage instructions to the system prompt. It registers each of the
  user's MCP servers (`server.mcp-servers`) the same way. One Pi refuses is
  logged and skipped.
- The extension gets the instructions, mikage's URL and token, and the user's
  servers (`{NAME: {command, args, env}}` or `{NAME: {url, headers}}`) in a
  file of mode 0600 in a temporary directory of mode 0700. Only its path is in
  Pi's environment, as `MIKAGE_HANDOFF`. The extension reads the file once,
  then deletes it and unsets the variable, so no tool Pi runs inherits a secret.
  mikage removes the directory once Pi has started or failed to. A `SIGKILL`
  of `serve` before that can leave it behind, with the file if the extension
  had not read it.
- Pi's `confirm` dialogs become approvals with options `Allow` and `Reject`,
  `select` dialogs become approvals whose options are the choices, and `input`
  and `editor` dialogs become questions (`approval.question`). Declining answers
  the dialog as cancelled. When the turn ends or is stopped, dialogs still open
  are answered that way too, and so is one that arrives afterwards.
- A steered prompt cancelled before Pi has it is never sent.
- The extension asks mikage before each tool call except `find`, `grep`, `ls`,
  `read` and mikage's own tools, with a `confirm` dialog whose message is
  `mikage-tool`. In mode `full-access` the adapter confirms it without asking
  anyone; in mode `manual` it becomes an approval, and a rejected call is
  blocked with `The user declined this tool call`. The mode is kept by the
  adapter and never sent to Pi, so nothing in a prompt can change it.
- A run's image attachments go in the `prompt` command's `images`; other files
  are appended to the message as `@PATH` lines, for the agent to read.
- A steer goes to the running turn as Pi's `steer` command, with attachments as
  for `prompt`. Pi's `queue_update` events show when it is read: the steered
  run takes over the turn from then on (`run.steer`). A steer Pi answers
  `handled` or rejects stays queued as an ordinary turn. So does one Pi has
  not read when the turn ends, however it ends: it is taken out of Pi's queue
  and goes as the next prompt. While Pi decides, for example because an
  extension asks something first, its dialogs and Stop still work.
- An error Pi recovers from by retrying does not fail the run: the last message
  of the turn decides how it ends. The transcript shows the retry (`run.retry`).
- A line that does not parse is skipped. If it answers a request, that request
  fails with ``failed to deserialize `COMMAND` response``. A line over 160 MiB
  is logged and ends the session.

Verify: the fake Pi (see Fake agent) speaks Pi RPC for the provider and
orchestrator tests.

Coverage:

- `crates/mikage-provider-pi/src/pi.rs::conformance` (a `confirm` dialog, a
  steer)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::steer`
- `crates/mikage-provider-pi/src/pi.rs::steer_cancelled`
- `crates/mikage-provider-pi/src/pi.rs::steer_command` (a turn that an extension
  command ends while a steer waits)
- `crates/mikage-provider-pi/src/pi.rs::steer_asks` (a dialog, and a stop,
  before Pi accepts a steer)
- `crates/mikage-provider-pi/src/pi.rs::retry` (a retry that succeeds)
- `crates/mikage-provider-pi/src/pi.rs::tool` (a tool call and its result)
- `crates/mikage-provider-pi/src/pi.rs::damaged_response`
- `crates/mikage-provider-pi/src/pi.rs::handoff` (the file, its modes, and its
  removal after a start and a failed start)
- `crates/mikage-provider-pi/src/prompt.rs::new`
- `crates/mikage-provider-pi/src/pi.rs::mode` (a tool call in each mode, and a
  prompt that asks for full access)

**`harness.text`** Generate short text through a harness.

Behaviour:

- A generation sends one prompt to a harness, with a model when one is given,
  and returns the reply's text, trimmed. Thread titles (`thread.title`), step
  summaries (`run.summaries`) and suggested prompts (`run.suggestion`) call it.
- It runs in a fresh, empty temporary directory, removed afterwards, so no
  project instructions or files are in reach, and its processes run in a
  process group of their own (`server.recover`).
- A harness with a `text` table (`program`, `args`, `model`) runs that
  command once: the prompt on stdin, the reply on stdout, or in the file
  named by an `{output}` argument. `{model}` becomes the requested model, or
  the table's `model`. The built-ins run `claude -p` (model `haiku`, tools,
  slash commands, MCP servers, hooks and session persistence off) and
  `codex exec` (model `gpt-6-luna`, low reasoning effort, ephemeral, read-only
  sandbox, hooks, plugins and apps off). A command that exits non-zero fails
  with `` `PROGRAM` failed with exit status: N: STDERR ``.
- An ACP harness without a `text` table, or whose `text` program is not
  installed, opens a throwaway session without the mikage MCP server, sets the
  model option when the agent offers that model, declines every permission
  request, sends the prompt and joins the message text until the turn ends.
- Pi runs `--no-session --offline --no-extensions --no-tools` in RPC mode,
  sets a `provider/model` model, prompts, waits for `agent_settled` and
  reads `get_last_assistant_text`. Any other model name fails with
  `` pi models are named `provider/model`, not `MODEL` ``.
- A generation that outlives its timeout is killed and fails with
  `` `HARNESS` did not generate text within N seconds ``.
- `text.harness` (unset: the thread's harness), `harness.NAME.text-model`,
  `text.titles`, `text.summaries` and `text.suggestions` (all `true`)
  configure the callers.

Verify: `printf foo | claude -p --model haiku --tools ""` and
`codex exec --model gpt-6-luna -` answer from an empty directory.

Coverage:

- `crates/mikage-provider-acp/src/acp.rs::conformance` and
  `crates/mikage-provider-pi/src/pi.rs::conformance` (the session paths)
- `crates/mikage-provider-acp/src/acp.rs::generate`
- `crates/mikage-provider-acp/src/acp.rs::generate_timeout`
- `crates/mikage-provider-pi/src/pi.rs::generate`
- `crates/mikage-orchestration/src/reply.rs::title`, `summaries`,
  `suggestion` (reply cleanup for the callers)

Approvals and questions
-----------------------

**`approval.request`** Ask the user before the agent acts.

Behaviour:

- An agent permission request (ACP `session/request_permission`, a Pi dialog)
  records `approval-requested` with a title, options (`option_id`, `name`,
  `kind`: `allow_once`, `allow_always`, `reject_once` or `reject_always`),
  `input` (true for a free-text question) and, for ACP, the tool call's
  `detail` (kind, raw input and locations, as on a `tool-call` item). The
  approval is `pending` and the thread's status becomes "needs you" in
  clients. `State` ties it to the session's running run and to the number of
  items that run had, so clients place it in the transcript.
- A request that arrives when its run is not running, such as after the turn
  ended, is declined and never shown.
- The agent's turn blocks until the approval is resolved or expires.

Verify: `t send $THREAD ask`; `t show $THREAD` ends with `? bar: allow,
reject`; `cli.run` prints the numbered options.

Coverage:

- `tests/approval.rs::approve`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session` (the detail, run
  and position)
- `crates/mikage-protocol/src/state/tests.rs::apply`
- `crates/mikage-provider-acp/src/normalize.rs::tool_call_fields`
- `crates/mikage-provider-acp/src/client.rs::permission`
- `crates/mikage-provider-acp/src/acp.rs::conformance`
- `crates/mikage-provider-acp/src/acp_session.rs::answer_with_open_request`
  (declined after the turn)
- `crates/mikage-orchestration/src/interleavings.rs::interleavings` (declined
  when its run is not running)
- `crates/mikage-provider-pi/src/pi.rs::conformance`

**`approval.resolve`** Answer an approval.

Behaviour:

- `resolve {approval, response}` with `{"type":"selected","option":ID}`,
  `{"type":"answered","text":...}` or `{"type":"declined"}` records
  `approval-resolved`, then passes the answer to the agent. Declining, or
  answering an ACP request with text, reaches an ACP agent as the `cancelled`
  outcome; Pi gets `confirmed`, the chosen value, the text, or `cancelled`.
- Errors: ``approval `ID` not found``, ``approval `ID` already resolved``,
  ``approval `ID` expired``, `` approval `ID` has no option `OPTION` ``,
  ``approval `ID` does not take an answer`` (text for a non-question), and
  ``approval `ID` has no live permission request`` when the session is gone.

Verify: `cli.thread-approve`; or `cli.run` with prompt `ask`, answering `1` on
stdin, after which the run ends `EndTurn`. Answering blank sends `declined`
and the run ends `Cancelled`.

Coverage:

- `tests/approval.rs::approve`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `crates/mikage-provider-acp/src/acp.rs::conformance`
- `src/subcommand/run.rs::response` (CLI answer parsing)

**`approval.expire`** Expire approvals nobody can answer.

Behaviour: pending approvals expire with a reason when the turn that raised them
ends (`turn ended`), when their session ends (`session ended`) and on restart
(`server restarted`). An ACP agent whose turn ends is told they were cancelled,
so a background subagent does not wait for them. Cancelling a run declines its
pending approvals instead.

Verify: `t send $THREAD expire`; `t watch --json` shows `approval-expired` with
reason `turn ended`.

Coverage:

- `tests/restart.rs::restart_mid_approval`
- `crates/mikage-protocol/src/state/tests.rs::endings` (every ending expires
  what it owns)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::expire`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::recover`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cancel_declines_approvals`
- `crates/mikage-provider-acp/src/acp_session.rs::answer_with_open_request` (the
  agent is told)

**`approval.question`** Ask the user a question.

Behaviour:

- An approval with `input` true (Pi `input` and `editor` dialogs), or whose
  options are all `other` (Pi `select` dialogs), is a question. Text answers
  the first (`answered`), one of the options the second (`selected`).
- In the app the question docks above the composer as `question-ID`:
  `question-ID/header` (`Question`, collapsing to `Question · TEXT`), the
  text, and a radio row per option (`question-ID/option-N`) with `⌥N` for the
  first nine. Clicking a row or pressing ⌥N answers with that option. The
  composer placeholder reads `Choose an option above`, or `Type your answer`
  for a text question, which the composer answers (`app.composer.submit`,
  `question-ID/submit`). Sending text to an options question declines it.
- The run shows `approval-ID/asked`: `Input requested` at its end while it
  waits, then a receipt with the question and its answer (`app.approval`).
- In `cli.run` the prompt reads `answer (blank to decline):`.

Verify: unit; `--scene question`, `--scene question-input` and `--scene
question-answered` in the app.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::question`
- `crates/mikage-ui/src/view/tests.rs::pick` (⌥N)
- `crates/mikage-ui/src/component/receipt.rs::new` (the answered row)
- `crates/mikage-protocol/src/state/tests.rs::errors` (`does not take an answer`)

Delegation and tasks
--------------------

**`task.delegate`** Start a child thread for a task.

Behaviour:

- `delegate {parent, harness, title, prompt, workspace}` creates a child thread
  titled TITLE under PARENT in the same project, queues PROMPT as its first run
  with origin `task`, records `task-created` (linking the parent's running run,
  if any) and answers `delegated {run, task, thread}`.
- `workspace` `shared` (default) reuses the parent's worktree; `worktree`
  creates `DIR/worktrees/CHILD` on its own branch (`worktree.branch-name`)
  from the HEAD of the
  parent's worktree, with setup (`worktree.setup`).
- Limits: a thread may be at most 2 levels below a root thread (`threads may
  delegate at most 2 levels deep`) and may have at most 4 running tasks
  (``thread `ID` already has 4 running tasks``). An unknown harness fails with
  ``harness `NAME` not found``. PROMPT is checked as `run.send` checks TEXT: a
  blank or too long one is refused and nothing is created.
- Mode ceiling: when the parent has a running session with a `mode` option
  (category `mode`), the child records that option's current value as its own
  choice (`thread-configured`, `harness.config`), so a child never runs with
  more access than its parent. When the child's session starts:
  - a value it offers is set as is;
  - otherwise it gets the most permissive offered mode ranked at or below the
    parent's;
  - otherwise (the parent's value is below every offered mode, or unranked) its
    most restrictive ranked mode;
  - a child whose modes are all unranked, or that has no `mode` option, keeps
    its own default.

  Ranks, most restrictive first: `plan`; `default`, `manual`, `read-only`;
  `acceptEdits`, `workspace-write`; `agent`, `auto`; `agent-full-access`,
  `build`, `bypassPermissions`, `full-access`. Other values are unranked. A
  parent without a running session (a `delegate` sent by a client) sets no
  ceiling.
- Defaults: the child takes the saved defaults like any new thread
  (`harness.config`), but a saved default `mode` replaces the ceiling only
  when it ranks at or below it.

Verify: a fake agent that calls the `delegate_task` MCP tool; `t list` shows the
child and `t list --json` shows its `parent`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_wakes_parent`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_limits`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_mode` (a `plan`
  parent's child gets `plan` on the same harness, `read-only` on one without
  `plan`; a saved default mode applies only within the ceiling)
- `crates/mikage-protocol/src/config_option.rs::ceiling`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::wait_task` (waiting for
  a task acknowledges it, so it never wakes the parent)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::receipts` (the receipt
  is stored with the task)
- `crates/mikage-protocol/src/state/tests.rs::task`

**`task.wake`** Report a finished task to its parent.

Behaviour:

- When a task's run ends the task ends as `completed` (the result is the run's
  last assistant message, cut to 8000 characters), `failed` (with the run's
  message) or `cancelled` (the run was stopped or withdrawn).
- A child that is steered or interrupted with a new prompt is still working on
  its task: the task follows the newest such prompt and reports its result.
- If the parent thread is open, has a harness, has not acknowledged the task and
  is not blocked in `delegate_task` with `wait`, a wake run is queued in the
  parent with origin `task` and the prompt:

  ```
  <task_result task="TASK" thread="CHILD" title="TITLE" status="STATUS">
  BODY
  </task_result>
  ```

- A wait that times out just as the task ends returns the result, so the parent
  gets each result exactly once.
- A wait ends with the turn that made it, for example when the parent is stopped
  or its session ends. Nobody is left to read the answer, so the task is not
  acknowledged and its result wakes the parent.
- The wake runs like any queued run, after the parent's current turn.

Verify: as `task.delegate`, with a fake child that answers `bar`; `t show
$PARENT` then has a run whose prompt is the `task_result` block.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_wakes_parent`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_follows_steer`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::wait_task_after_turn`

**`task.acknowledge`** Skip the wake when the parent already read the result.

Behaviour: reading a finished child's thread through `read_thread` acknowledges
its task. A wake run for it that is still queued is cancelled; one not yet
queued is never queued.

Verify: a fake parent that calls `read_thread` on its finished child; `t show
$PARENT` ends with a `[cancelled]` wake.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::acknowledge`
- `crates/mikage-tools/src/read_thread.rs::read` (returns the acknowledged task)

**`task.cancel`** Cancel a task and everything it started.

Behaviour: cancelling a task cancels its child's queued or running runs and,
recursively, every running task below it. The tasks end `cancelled`.

Verify: a fake agent that calls `cancel_task`; `t list` shows the child and
grandchild idle with `[Cancelled]` or `[cancelled]` runs.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::cancel_task`
- `crates/mikage-tools/src/cancel_task.rs::cancel`

**`task.message`** Send a message between related threads.

Behaviour:

- `message {from, thread, text, interrupt}` queues TEXT in THREAD with origin
  `agent` (from FROM) using the thread's harness, and answers `run-queued`. With
  `interrupt` the thread's running run is cancelled first.
- A thread that has never had a session fails with ``thread `ID` has not started
  a session yet``. TEXT is checked as `run.send` checks it: a blank or too long
  one is refused and the running run goes on.

Verify: a fake child that calls `send_message` to its parent; `t show $PARENT`
shows the message as a run.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::message`
- `crates/mikage-tools/src/send_message.rs::send`

Automations
-----------

An automation sends a prompt on a schedule into its thread: the thread it was
set up in, or the one its first run starts. Every run posts there, so the
thread holds its history, and changing the automation is talking to the agent
in it. Schedules are a 5-field cron expression in the server's local time, a
fixed interval in minutes, or once at a timestamp.

**`automation.create`** Save an automation.

Behaviour:

- `create-automation {spec, thread}` with `spec` `{config, harness, project,
  prompt, schedule, title}` records `automation-created` with the next run
  and the thread, and answers `automation-created {automation}`. `thread`
  is optional: without it the first run starts one. `schedule` is `cron
  {expression}`, `interval {minutes}` or `once {at}` (milliseconds since
  the epoch). `config` maps harness options (model, mode, effort) to values
  for a thread the automation starts; an existing thread keeps its options.
- A cron expression must have 5 fields (```cron expression `EXPR` must have 5
  fields``); an invalid one fails with ```invalid cron expression `EXPR`:
  REASON``. `minutes` must be at least 1.
- A schedule with no run after now, such as `once` in the past, fails with
  `schedule has no run in the future`. A prompt over 120,000 characters fails
  with `prompt is N characters; the limit is 120000`. An unknown harness fails
  with ```harness `NAME` not found``; a thread locked to another harness with
  ```thread `ID` uses harness `NAME```. `State` rejects an empty title or
  prompt (```automation `ID` title is empty``, ```automation `ID` prompt is
  empty``), an unknown project, and a thread that is missing, closed
  (```thread `ID` is closed``) or in another project (```thread `ID` is not
  in project `PROJECT```).
- `update-automation {automation, spec}` replaces the spec, so a name,
  prompt, schedule, project, harness or options can change after creation; the
  thread stays. It is checked as `create-automation` is, against the
  automation's thread, and records `automation-updated`. The next run is kept
  when the schedule is unchanged, recomputed when it changed, and empty while
  paused.

Verify: `mikage automation add --cron '0 9 * * 1-5' --title foo bar` prints
the id; `mikage automation list` shows it with its next run; `mikage
automation edit ID --every 60 --title baz` changes both.

Coverage:

- `crates/mikage-protocol/src/state/tests.rs::automation`
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `crates/mikage-protocol/src/cron.rs::from_str`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::automation_errors`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::automation_schedule`
  (update keeps or recomputes the next run)
- `tests/automation.rs::automation` (edit from the CLI)

**`automation.fire`** Run an automation when it is due, or on demand.

Behaviour:

- The server checks automations when the earliest next run comes due, at least
  once a minute. A due automation runs exactly as a user's send: it queues the
  prompt in its thread behind any running run (`run-queued` with origin
  `automation`). When it has no thread, or its thread was closed or is in
  another project, the same commit first starts one titled with the
  automation's title (`thread-created`, a worktree like `thread.create`),
  records `thread-configured` for each entry of `config` and
  `automation-threaded {id, thread}`, so later runs post there too. The
  commit records `automation-triggered {id, next, run, thread}`.
- The next run follows the schedule: cron from now, an interval from the slot
  that was due (keeping its cadence and skipping slots that passed), and none
  after `once`.
- A scheduled run into a thread whose previous run from this automation is
  still queued is skipped (`automation-skipped` with `the previous run is
  still queued`) instead of queueing a second copy. A run that cannot start
  (a harness that is gone, a thread locked to another harness) is skipped with
  the error as its reason. Each skip still advances the next run.
- `run-automation {automation}` runs it now, even while paused, and answers
  `automation-triggered {run, thread}`. A run now resets an interval's cadence
  to start from now.
- `open-automation {automation}` answers `automation-opened {thread}` with
  its thread, first starting one as a run would when it has none or it was
  closed.

Verify: `mikage automation run ID` prints the thread; `t show THREAD` shows
the prompt answered `bar`; a second `run` prints the same thread.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::automation` (runs and
  `open-automation` share the thread; a closed one is replaced)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::automation_thread`
- `tests/automation.rs::automation` (run now from the CLI)
- `crates/mikage-protocol/src/schedule.rs::advance`
- `crates/mikage-protocol/src/schedule.rs::next`

**`automation.missed`** Skip cron runs missed while the server was down.

Behaviour: the next run is stored in the log, so a restarted server finds
automations that came due while it was down. A cron automation more than 10
minutes late is skipped (`missed a scheduled run because the server was not
running at that time`) unless one of its slots fell within the last 10
minutes, which runs. An interval or `once` automation that came due runs once,
late.

Verify: unit.

Coverage:

- `crates/mikage-protocol/src/schedule.rs::missed`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::automation_schedule`

**`automation.manage`** Pause, resume and delete automations.

Behaviour: `pause-automation {paused: true}` records `automation-paused` and clears the next
run; a paused automation never runs on schedule. Pausing twice fails with
```automation `ID` is already paused``. `{paused: false}` records
`automation-resumed` with the next run after now, or fails with `schedule has
no run in the future`; resuming one that is not paused fails with
```automation `ID` is not paused``. `delete-automation` records
`automation-deleted`; its thread and runs stay. An unknown id fails with
```automation `ID` not found``.

Verify: `mikage automation pause ID`, `resume ID` and `remove ID`, then
`mikage automation list`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::automation_schedule`
- `crates/mikage-protocol/src/state/tests.rs::automation`
- `tests/automation.rs::automation`

MCP tools
---------

Every agent session gets a `mikage` MCP server whose tools act on behalf of the
session's thread (the caller). Tool failures are returned as MCP tool errors
with the message shown and its causes; arguments are checked strictly and
unknown fields are rejected.

**`mcp.listener`** Serve MCP to local agents only.

Behaviour:

- `serve` binds a streamable HTTP MCP endpoint at `http://ADDRESS/mcp`. It
  refuses a `--mcp-address` that is not loopback (`server.serve`).
- A request with an `Origin` header gets 403. A request without a `Bearer` token
  issued to a live session gets 401.
- A connection that sends no request for 30 seconds, twice the heartbeat, is
  closed, also after an earlier request was answered.
- The server's instructions explain the tools and name every one; with
  `exposure = "proxy"` they add `Only some mikage tools are listed. Find the
  others with tool_search and call them with tool_call.`

Verify: `curl -X POST http://127.0.0.1:PORT/mcp` (port from `serve.log`) returns
401; with `-H 'Origin: http://foo'`, 403. `t send $THREAD 'mcp list_threads'`
makes the fake agent call a tool with its session's token.

Coverage:

- `tests/restart.rs::tools` (an agent calls a tool over HTTP with its token)
- `crates/mikage-mcp/src/listener.rs::listener`
- `crates/mikage-mcp/src/listener.rs::idle` (paused time)
- `crates/mikage-tools/src/lib.rs::registry` (the instructions name every tool)

**`mcp.credentials`** Scope each token to one session.

Behaviour: a token is issued when a session starts and resolves to that
session's thread, project, harness and exposure. Ending the session revokes it,
as does a session that opens but cannot be recorded (its thread closed while
it started); later calls get 401.

Verify: a fake agent that records its MCP token, then calls the endpoint after
`t close`.

Coverage:

- `crates/mikage-mcp/src/credentials.rs::issue`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::tools` (revoked when the
  thread closes during the start)
- `crates/mikage-mcp/src/listener.rs::listener` (revoked token)

**`mcp.exposure`** List tools directly or behind a search.

Behaviour: with `direct` exposure (the default) all tools are listed. With
`proxy`, only `cancel_task` and `delegate_task` are listed, plus `tool_search`
(find tools by query) and `tool_call` (call one by `name` with `arguments`).
`tool_call` errors: `` `name` must be a string ``, `` `arguments` must be an
object ``, `` `tool_call` cannot call `tool_search` ``, `` unknown tool `NAME`
``.

Verify: unit; or a fake agent with `exposure = "proxy"` that lists tools.

Coverage:

- `crates/mikage-mcp/src/registry.rs::definitions`
- `crates/mikage-mcp/src/registry.rs::proxy`
- `crates/mikage-mcp/src/registry.rs::search`

**`mcp.bridge`** Reach the HTTP endpoint over stdio.

Behaviour: `mikage mcp-bridge` forwards each JSON-RPC message from stdin to
`MIKAGE_MCP_URL` with the bearer token and writes responses to stdout. ACP
agents without HTTP MCP support get this bridge (`harness.acp`).

Verify: pipe an `initialize` request into `mikage mcp-bridge` with both
variables set from a live session.

Coverage:

- `crates/mikage-mcp/src/bridge.rs::bridge`

**`mcp.delegate_task`** Tool: start a child agent.

Behaviour:

- Arguments: `task` (required, the child's whole prompt), `title` (default the
  first line of `task`, cut to 60 characters), `harness` (default the caller's),
  `workspace` (`shared` or `worktree`), `wait` (default false), `timeout_ms`
  (1000 to 45000, default 30000) and `request_id` (a retry with the same id from
  the same session returns the first task).
- Runs `task.delegate`, so the child runs with at most the caller's mode (the
  mode ceiling). Output: `task_id`, `thread_id`, `run_id`, `status`
  (`running`, `completed`, `failed` or `cancelled`) and `timed_out`. Without
  `wait`, or when the wait times out, it adds `next`: `The result arrives in
  this thread as a new message when the task finishes. Keep working or end your
  turn; don't poll.` When a wait finishes in time it adds `result` and no wake
  run is queued.
- An invalid harness fails with `` invalid harness name `NAME` ``.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t show --json` on the affected threads.

Coverage:

- `crates/mikage-tools/src/delegate_task.rs::delegate`

**`mcp.list_threads`** Tool: list threads in the caller's project.

Behaviour: arguments `scope` (`project`, default, or `children` of the caller),
`state` (`open`, default, `closed`, `archived` or `any`) and `limit` (1 to 100, default 25).
Lists newest first, each with `thread_id`, `title`, `status` (`working`,
`waiting` for a person's answer, `limited`, `paused`, `stopped`, `idle`,
`failed` or `closed`), `harness`, and when present `parent_thread_id`, `task_id`
and `last_message` (cut to 500 characters). Rewound runs count for neither
`status` nor `last_message`. Other projects' threads are never listed.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t show --json` on the affected threads.

Coverage:

- `crates/mikage-tools/src/list_threads.rs::list`, `rewound`

**`mcp.triage_thread`** Tool: archive, settle, snooze, wake or delete a
thread.

Behaviour: arguments `thread_id` (a thread in the caller's project, else
`` no thread or task `ID` ``), `action` (`archive`, `unarchive`, `settle`,
`snooze`, `wake` or `delete`) and, for `snooze`, `minutes` or `until`
(RFC 3339), else indefinitely. Runs `thread.archive`, `thread.close`,
`thread.snooze` or `thread.delete` and returns `action`, `thread_id` and,
when snoozed, `snoozed_until`. Only the caller's own thread and the ones
started from it, directly or not, are allowed; any other fails with ``thread
`ID` was not started from this thread, so changing or forking it needs full
access: a person can give this thread full access or do it instead``, unless
the session's mode has the highest rank, as for `mcp.remove_project`. A fork
counts as started from its `maker` (`thread.fork`), so one a person made does
not count. A side chat is started by a person, so neither it nor what it
started or forked counts. Settling the caller's own thread cannot end
the turn that asks for it, so it queues a `close-thread` effect on the
thread's lane instead: once no run on the thread is running, it closes the
thread if it is still open (`thread.close`). A run queued before then (a
prompt sent while the turn was still running) wins: the thread stays open and
runs it. The effect is in the outbox, so it survives a restart. Annotated as
destructive. `list_threads` leaves archived threads out of `open` and
`closed`; `state` `archived` lists them.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t list`.

Coverage:

- `crates/mikage-tools/src/triage_thread.rs::triage`
- `crates/mikage-tools/src/gate.rs::reach` (own, started, forked and other
  threads, with and without full access)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::close_after_turn`
  (settling its own thread, and a prompt queued before the turn ends)
- `crates/mikage-tools/src/list_threads.rs::list` (`archived`)

**`mcp.list_projects`** Tool: list projects.

Behaviour: no arguments. Returns `projects`, each with `project_id`,
`name`, `root`, `threads` (its thread count) and `current` (the
caller's project). Read-only.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`).

Coverage:

- `crates/mikage-tools/src/remove_project.rs::remove`

**`mcp.add_project`** Tool: add a project.

Behaviour: argument `path`, an absolute path; a relative one fails with
`` project path `PATH` must be absolute ``. Runs `project.open` and returns
`project_id`, the existing one for a repository mikage already knows. Any
session may add a project, without approval. Agents can only add a folder
that exists: `clone-project`, `create-project`, `cancel-clone` and
`cancel-worktree` are a person's commands, refused to every tool.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t project list`.

Coverage:

- `crates/mikage-tools/src/add_project.rs::add`

**`mcp.remove_project`** Tool: remove a project.

Behaviour: arguments `project_id` and `force` (default false). Runs
`project.remove` and returns `project_id`. Only a session whose mode has the
highest rank (`task.delegate`) may; any other, one without a `mode` option
included, fails with `` removing a project needs full access, which this
session does not have: a person can give this thread full access or remove the
project ``. Annotated as destructive.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t project list`.

Coverage:

- `crates/mikage-tools/src/remove_project.rs::remove`

**`mcp.fork_thread`** Tool: fork a thread from one of its responses.

Behaviour: arguments `thread_id` (a thread in the caller's project, else
`` no thread or task `ID` ``; omitted, the caller's thread) and `run_id`
(omitted, the thread's latest finished run). A thread that is neither the
caller's nor started from it is refused as in `mcp.triage_thread`. Runs
`thread.fork` with the caller's thread as `maker`, the only one the gate
allows, and returns the fork's `thread_id`; no turn runs in the fork until it
gets a prompt. A thread's agent can have 4 of its forks open at once
(`thread.fork`), with full access too.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t show` on the returned thread.

Coverage:

- `crates/mikage-tools/src/fork_thread.rs::fork`
- `crates/mikage-tools/src/gate.rs::reach`, `person_only` (another `maker`)

**`mcp.read_thread`** Tool: read a thread's recent turns.

Behaviour: `thread_id` is a thread or task id in the caller's project; `runs` (1
to 20, default 3) and `max_chars` (1000 to 50000, default 12000) bound the
output; when they run out of room the newest messages are kept first, each
before its prompt, and `truncated` is set. Returns `title`, `status`, `truncated` and the last runs of its
conversation (with a fork's inherited runs, `thread.fork`) with `prompt`,
`status` and assistant `messages`. Fails with `` no thread or task `ID` ``
outside the project. Reading a finished child acknowledges its task
(`task.acknowledge`).

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t show --json` on the affected threads.

Coverage:

- `crates/mikage-tools/src/read_thread.rs::read`

**`mcp.send_message`** Tool: message the parent or a descendant.

Behaviour: arguments `thread_id`, `message`, `delivery` (`queue`, default, or
`interrupt`) and `request_id`. The target must be the caller's parent or a
thread started, directly or not, from the caller; otherwise ``thread `ID` is not
a thread started from this thread or its parent``. A side chat and its parent
cannot message each other (`thread.side-chat`). When the caller's session has
a mode option, a target with more access fails with ``thread `ID` has mode
`MODE`, above this session's mode `CEILING` ``: its chosen mode, or the one its
running session has since switched to, ranks above the caller's
(`task.delegate`). A message already queued still runs when a person gives the
thread more access. Runs `task.message` and returns `run_id`, `thread_id` and
`status` `queued` (the target was busy and delivery is `queue`) or `starting`.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t show --json` on the affected threads.

Coverage:

- `crates/mikage-tools/src/send_message.rs::ceiling` (a child with more access)
- `crates/mikage-tools/src/send_message.rs::send`

**`mcp.cancel_task`** Tool: cancel a delegated task.

Behaviour: `task_id` must belong to a thread at or below the caller; otherwise
``task `ID` was not started from this thread``. Runs `task.cancel` and returns
`task_id` and `status`. Annotated as destructive.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `t show --json` on the affected threads.

Coverage:

- `crates/mikage-tools/src/cancel_task.rs::cancel`

**`mcp.commit_changes`** Tool: commit the caller's changes.

Behaviour: arguments `message` (default: generated), `push` (default false)
and `request_id`. Runs `worktree.commit` on the caller's thread and returns
`status` `queued` and `thread_id`; the commit runs after the caller's turn.
A session whose current mode is read-only (`plan`, or Codex's `read-only`,
which the app shows as `Supervised`) fails with ``this session's mode `MODE`
is read-only, so it cannot commit, push or open a pull request: a person can
change this thread's mode or do it instead``. One without a `mode` option, or
with an unranked mode, may commit.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `git -C DIR/worktrees/THREAD log -1` after the turn.

Coverage:

- `crates/mikage-tools/src/commit_changes.rs::commit`
- `crates/mikage-tools/src/gate.rs::read_only`

**`mcp.create_pull_request`** Tool: open a pull request for the caller.

Behaviour: arguments `message` (for uncommitted changes; default: generated)
and `request_id`. Runs `worktree.pull-request` on the caller's thread and
returns `status` `queued` and `thread_id`; errors that the
command reports at once (no remote, detached `HEAD`) are the tool's error. A
read-only session is refused as in `mcp.commit_changes`.

Verify: as `mcp.commit_changes`, then `t list --json` shows the thread's
`pull_request`.

Coverage:

- `crates/mikage-tools/src/create_pull_request.rs::pull_request`
- `crates/mikage-tools/src/gate.rs::read_only`

**`mcp.create_automation`** Tool: schedule a prompt.

Behaviour: arguments `prompt`, `schedule` (`{"type": "cron", "expression":
EXPR}`, `{"type": "interval", "minutes": N}` or `{"type": "once", "at":
RFC3339}`), `title` (default: the prompt's first line, cut to 60
characters), `options` (harness options for a thread the automation starts
after the caller's is closed; default: none, so the settings apply) and
`request_id`. It runs with the caller's harness, since its thread is locked to
that one. When the caller's session has a mode option, the options are capped at that mode: a missing mode becomes
the caller's, and one ranked above it fails with ``mode `MODE` is above this
session's mode `CEILING` ``. Runs `automation.create` in
the caller's project with the caller's thread as the automation's, and returns
`automation_id`, `title`, `prompt`, `harness`, `options`, `schedule` (as
`cli.automation` lists it), `next_run` (RFC 3339 UTC or null), `paused` and
`thread_id` (null before a first run starts one). Schedule errors are the
`automation.create` messages, and `minutes must be at least 1`.

Verify: a fake agent that calls the tool through the MCP endpoint it is given
(`mcp.listener`), then `mikage automation list`.

Coverage:

- `crates/mikage-tools/src/create_automation.rs::ceiling`
- `crates/mikage-tools/src/create_automation.rs::create`
- `crates/mikage-tools/src/lib.rs::registry`

**`mcp.list_automations`** Tool: list automations in the caller's project.

Behaviour: takes no arguments and returns `automations`, each with the fields
`mcp.create_automation` returns. Annotated as read-only.

Verify: as `mcp.create_automation`.

Coverage:

- `crates/mikage-tools/src/list_automations.rs::list`

**`mcp.update_automation`** Tool: change an automation in the caller's
project.

Behaviour: `automation_id` (default: the one automation whose thread is the
caller's; with none or several it fails with ``N automations run in this
thread: pass automation_id``), then any of `title`, `prompt`, `schedule`,
`harness`, `options` (replaces them) and `paused`; fields left out keep
their value. When the spec changes or the automation is resumed, it is capped at
the caller's mode as in `mcp.create_automation`, and an automation whose thread has a mode ranked above
the caller's (compared as in `mcp.send_message`) fails with ``automation `ID`
runs in a thread with mode `MODE`, above this session's mode `CEILING` ``; it can still be paused.
Before that thread has a session, or while there is no thread, its mode is the
one a first session would start with: the thread's choice (without a thread, the
one in `options`), else the saved default unless the thread is already locked to
a harness, else the harness's own from its last check (`harness.probe`). A mode
that cannot be known counts as above, and `MODE` is `unknown`; a harness
checked to have no mode option passes. It then runs `update-automation` (`automation.create`);
then `pause-automation` runs when `paused` changes, and
returns the fields `mcp.create_automation` returns. An id that is unknown or
belongs to another project fails with ``automation \`ID\` not found``; other
errors are the `automation.create` and `automation.manage` messages. A thread
without a project (`project.scratch`) is in the scratch project, so its agent
lists, creates and changes only automations without a project, and an agent
in a project cannot reach them.

Verify: as `mcp.create_automation`, then `mikage automation list` after the
change.

Coverage:

- `crates/mikage-tools/src/create_automation.rs::ceiling`
- `crates/mikage-tools/src/update_automation.rs::ceiling_without_session`
- `crates/mikage-tools/src/update_automation.rs::update`
- `crates/mikage-tools/src/lib.rs::registry`

**`mcp.list_settings`** Tool: read mikage's settings and harnesses.

Behaviour: no arguments. Returns `definitions` (every key with its default,
description, kind, risk and scopes, as `mikage config schema`), `harnesses`
(each harness's name, label, base, `builtin`, `enabled`, program, args,
the names of its environment variables and of its secrets, and its probe
status) and `settings` (every setting that applies in the caller's project,
with its `value` and `source` `global`, `project:ID` or `default`). A
setting that can hold a secret has no `value`, only its key and source:
`harness.NAME.env.VARIABLE`, every `secret` key, and an MCP server's
`args`, `env`, `header` and `url`. The app and `mikage config` still show
what is not a secret. Annotated as read-only.

Verify: an agent asked to list mikage's harnesses calls it (`mcp.listener`).

Coverage:

- `crates/mikage-tools/src/list_settings.rs::hidden`
- `crates/mikage-tools/src/lib.rs::registry`

**`mcp.configure_settings`** Tool: change mikage's settings, harnesses
included.

Behaviour: `changes`, each `{key, scope?, value?}`, sent as one
`configure-settings` (`settings.configure`, `server.harness-config`).
`scope` is `global` or `project` (the caller's project); left out, it is
`project` for a key that allows it, else `global`. A missing or null
`value` clears the key. A key whose risk is `owner` (`secret` keys and every
`mcp.NAME.*` key, `server.mcp-servers`) fails
with `` setting `KEY` can be changed only by a person ``, so an agent cannot
read or plant credentials, or add, change or turn on an MCP server. A key whose risk is `ask` (a harness's `program`, `base`,
`args`, `env.VARIABLE` and `enabled`) fails with
`` setting `KEY` needs a person's approval `` until approvals for settings
exist (configuration C5), so an agent cannot point a harness at another
program. So does `harness.NAME.option.OPTION` when the option is the harness's
permission mode, or is one no session or probe of the harness has listed, so an
agent cannot raise the mode of threads started later. A value of the wrong JSON type fails with
`` setting `KEY` must be KIND, not `VALUE` ``. Nothing is applied unless every
change is allowed.

Verify: ask an agent to turn off generated titles; Settings → Threads shows
them off for the project. Ask it to add a harness `foo` running `sh`; the call
fails with `` setting `harness.foo.program` needs a person's approval `` and
Settings → Providers does not list `foo`.

Coverage:

- `crates/mikage-tools/src/configure_settings.rs::configure`
- `crates/mikage-tools/src/configure_settings.rs::mcp_servers`
- `crates/mikage-tools/src/lib.rs::registry`

Worktrees and diffs
-------------------

**`worktree.add`** Give each thread its own checkout.

Behaviour:

- See `thread.create` for the path, branch and base. The `worktree_state` moves
  from `adding` to `setup` (per command) to `ready`, or to `failed` with a
  message, or to `cancelled`.
- What the worktree was asked to be is recorded once, with the thread, as
  `worktree-requested {base?, checkpoint?, fetch?}`: the base it starts from,
  the fork point whose files it gets (`thread.fork`) and the branch to fetch
  first (`worktree.start-from-remote`). Every attempt to add it is made from
  that record, so one that follows a failed or cancelled attempt starts from
  the same commit with the same files. The fork point's files are written
  only into a checkout made by that attempt, so one that already exists keeps
  what was changed in it. Once the worktree has been added the record is the
  base alone, and a branch switch records it again with the new base
  (`worktree.switch`).
- Each stage is recorded as it starts: `worktree-progressed {stage}` with
  `fetching` (only when there is a remote branch to fetch,
  `worktree.start-from-remote`) and `checking-out`, then
  `worktree-planned {commands}` and one `worktree-setup {command}` per
  setup command (`worktree.setup`). The thread's `setup` lists the stages
  (`fetch`, `checkout`, `command`) with a status (`pending`, `running`,
  `done`, `failed`, `cancelled`, `skipped`) and the times each started and
  ended, taken from the events. A stage that starts ends the one before it;
  when the worktree fails, the running stage is `failed` and those after it
  `skipped`. Adding the worktree again starts the list afresh.
- `cancel-worktree {thread}` records `worktree-cancelled`: the worktree is
  `cancelled`, a state of its own, so the thread reads as stopped and not as
  failed (`cli.thread-list`, `app.sidebar`). The running stage is
  `cancelled`, and the git command or setup command that was running is ended
  with the processes it started. A run waiting for that worktree fails with
  `` worktree for thread `ID` failed: setup was cancelled ``. Nothing more is recorded for that attempt, also when
  the server restarts before the work has stopped. A checkout that was cut
  off is thrown away when the worktree is added again, and the next run in
  the thread, or settling and reopening it (`thread.reopen`), adds it again.
  A thread whose
  worktree is not being added fails with `` thread `ID` has no worktree being
  added ``. Tools may not send it, and there is no CLI command.
- A worktree stays locked (`git worktree lock`, reason `initializing`) until its
  setup has ended. One that was cut off before that, for example by a crash, is
  thrown away and made again, even when Git was stopped part way through
  writing its record of the worktree and can no longer read it, and a worktree
  whose directory was deleted by hand can be added again.
- One thread at a time creates or removes a worktree. Threads that share one and
  are reopened together set it up once, and one that is reopened while the
  worktree is being removed waits, then makes it again.
- Git failures are retried (`server.effects`); after the last attempt the state
  is `failed` with the error text, for example `` `git worktree add --lock
  --reason initializing -b BRANCH PATH` failed: STDERR ``.
- A run sent to an open thread whose worktree failed, whether from a person, an
  agent, an automation or a finished task, records `worktree-retried` in the
  same commit and queues adding the worktree again from its request before the
  turn: the worktree is pending (`setup`) with an empty stage list, a checkout
  that is already there is kept and its setup commands run again, and the run
  waits in the queue until the worktree is ready. `cancel-worktree` works as
  it did the first time. A run that is queued when the worktree fails or is
  cancelled fails with ``worktree for thread `ID` failed: MESSAGE``, and the
  next run tries again.
- A run in an open thread whose worktree cleanup removed (`worktree_state`
  `removed`, `worktree.cleanup`), whether from a person, an agent, an automation
  or a finished task, first restores the worktree from its branch
  (`thread.reopen`), or from its base when the branch was deleted. When the
  server stops while the restored worktree is being set up, the run sets it up
  again after the restart.
- A directory mikage does not own (`worktree.remove`) is never made, cleared or
  set up: only its base, branch and remote are recorded.
- Submodules are left uninitialized, since cloning them can need the network
  and credentials; a project that needs them initializes them in setup
  (`worktree.setup`), for example `setup = ["git submodule update --init"]`.

Verify: create a thread in a repository where its branch cannot be
created (for example a bare clone), then `t list --json` shows
`{"type":"failed",...}` and `t send` fails the run with that message.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::base`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::effects_resume_after_restart`
  (a checkout that was cut off; a restored worktree whose setup was cut off)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::crash_cleanup`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::crash_reopen` (the server
  stops before each write)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::remove_waits_for_setup`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::setup_of_a_shared_worktree`
  (two threads that share it are reopened at once)
- `crates/mikage-orchestration/src/repository.rs::clear_worktree` (Git was cut
  off while writing the checkout and its record of it; another worktree is left
  alone)
- `crates/mikage-orchestration/src/repository.rs::worktree` (a deleted
  directory; a locked worktree is left alone)
- `crates/mikage-protocol/src/state/tests.rs::worktree` (the request, and the
  base alone once added)
- `crates/mikage-protocol/src/state/tests.rs::setup` (stages and their
  times; failing, cancelling, adding again and retrying; a cancelled setup
  reads as stopped, a failed one as failed)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::setup_cancel` (a running
  command is ended; a cancel before the work starts; a run sets the worktree
  up again, fails when that is cancelled too and leaves the thread stopped,
  and the next one runs)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::start_from_remote` (the
  fetch stage)
- `crates/mikage-tools/src/gate.rs::person_only` (tools may not cancel)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_restores` (an
  automation or a rewind restores a cleaned worktree)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_skips` (a queued
  run, a running session, another branch, a shared worktree)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_sweeps_inactive`
  (a send restores a cleaned worktree)

**`worktree.start-from-remote`** Start new worktrees from the remote's latest commit.

Behaviour:

- With `worktree.start-from-remote` on (the default; global, project;
  `settings.configure`), the effect that adds a new thread's worktree
  (`thread.create`, also for a thread an automation starts,
  `automation.fire`) first fetches one branch and starts the worktree from
  the fetched commit instead of the local one.
- The branch is the base branch's tracked remote branch (`branch.NAME.remote`
  and `branch.NAME.merge`), even if its name differs; otherwise the same-named
  branch on `origin`. A base that is a remote-tracking branch, such as
  `origin/foo`, fetches that branch. Without a base it is the branch the
  project's checkout is on.
- It runs `git fetch --quiet --no-tags --no-recurse-submodules
  --no-write-fetch-head -- REMOTE
  +refs/heads/BRANCH:refs/remotes/REMOTE/BRANCH`, so only that remote-tracking
  ref moves. The local branch is never moved: commits it has that the remote
  lacks are not in the new worktree and stay on the local branch.
- Nothing is fetched, and the worktree starts from the local base, when the
  setting is off, the base is a tag or a commit, the checkout is on no branch,
  or the project has no such remote.
- A fetch that fails (offline, no credentials, no such remote branch) or does
  not finish within 15 seconds is killed and logged as `` starting from the
  local `NAME` of `ROOT`: CAUSE ``, and the worktree starts from the local
  base: the thread never fails or stalls on it. Git cannot ask for a password
  or passphrase (`GIT_TERMINAL_PROMPT=0`, an empty `GIT_ASKPASS`,
  `SSH_ASKPASS=false` with `SSH_ASKPASS_REQUIRE=force`,
  `GCM_INTERACTIVE=never`). One fetch runs at a time.
- It does not apply to a thread in the current checkout (`thread.checkout`),
  a fork (`thread.fork`), a reopened or restored worktree (`thread.reopen`,
  `worktree.add`) or a delegated child with its own worktree, which starts
  from its parent's HEAD (`task.delegate`).

Verify: with a bare repository as `origin` that is one commit ahead of
`$REPO`, `THREAD=$(t new --repository $REPO foo)`, then `git -C
DIR/worktrees/$THREAD rev-parse HEAD` prints the remote's commit; after
`mikage config set worktree.start-from-remote false` a new thread starts from
the local commit.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::start_from_remote` (the
  remote ahead, a tracked branch with another name, a diverged local branch, a
  remote-tracking base, a missing remote branch, a failed fetch, the setting
  off)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::fetch_timeout` (a fetch
  that hangs)
- `crates/mikage-ui/src/view/tests.rs::worktree_creation` (the switch)
- `tests/config.rs::config` (the key and its default)

**`worktree.branch-name`** Name a new worktree's branch after its thread.

Behaviour:

- When a thread first gets its own worktree (`thread.create`, a fork, a
  delegated child with its own worktree, an automation's thread), the effect
  names its branch `PREFIX/SLUG` and records it with `worktree-branched`
  before `git worktree add`, so a retry or a restart uses the same name. A
  thread in the project's checkout, or in another thread's worktree, gets no
  name.
- PREFIX is `worktree.branch-prefix` (default `mikage`; global, project;
  `settings.configure`): at most 64 letters, digits, `-`, `_` and `/`,
  not starting with `-` or `/` and without `//`, so every name is a valid
  ref. A trailing `/` is dropped when it is set, so `mikage/` saves
  `mikage`. With an empty prefix the branch is the bare SLUG.
- SLUG is the thread's title at that moment in lowercase: quotes are dropped,
  every other run of characters that are not ASCII letters or digits becomes
  one `-`, and a slug over 40 characters is cut after the last whole word
  that fits (`Add a shortcut that hides the sidebar` gives
  `mikage/add-a-shortcut-that-hides-the-sidebar`). A title without ASCII
  letters or digits gives the last 8 hex digits of the thread id.
- A name is taken when a local branch or a remote-tracking branch of any
  remote has it, or is nested under it, or a thread has recorded it, all
  without regard to case; nothing is fetched for this. The name then gets
  `-2`, `-3` and so on. Names are decided one at a time, so threads created
  together with the same title get different branches.
- The branch is never renamed, also not when the thread is (`thread.rename`)
  or the prefix changes. Everything later uses the branch recorded for the
  thread: reopening (`thread.reopen`), commits and pull requests
  (`worktree.commit`, `worktree.pull-request`) and cleanup
  (`worktree.cleanup`), which deletes only the branch mikage made for the
  thread, never one a person switched the worktree to or made there
  (`worktree.switch`). Threads from older logs keep their `mikage/THREAD` branch.

Verify: `t new --repository $REPO 'Foo bar'` twice, then `git -C $REPO branch
--list 'mikage/*'` lists `mikage/foo-bar` and `mikage/foo-bar-2`; after
`mikage config set worktree.branch-prefix ''` a thread `baz` is on branch
`baz`.

Coverage:

- `crates/mikage-protocol/src/branch_prefix.rs::name` (slugs, the cut, the
  fallback, suffixes)
- `crates/mikage-protocol/src/branch_prefix.rs::from_str`
- `crates/mikage-protocol/src/state/tests.rs::named` (the branch mikage made;
  a shared worktree and a checkout have none)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::branch_names` (two threads
  created together, a branch that exists, a nested one, a remote-tracking
  one, an empty prefix, a title without letters, a rename, the branch list)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout` (a checkout
  thread records no name)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::legacy_branch` (a thread
  from an older log reopens, commits, opens a pull request and is cleaned up)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_unchanged` (a
  branch mikage did not make is kept)
- `crates/mikage-protocol/src/kind.rs::accepts` (a trailing `/` is dropped)
- `crates/mikage-ui/src/view/tests.rs::worktree_creation` (the field)

**`worktree.clone`** Start new worktrees with the project's build output.

Behaviour:

- If the new worktree contains `mikage.toml` with `clone = ["PATH", ...]`,
  each path is cloned from the project root to the same place in the worktree
  before setup commands run (`worktree.setup`), for example
  `clone = ["target"]`. The clone is copy-on-write: it takes no space until
  either copy changes, and changes to one never reach the other.
- Paths are relative to the project root; an absolute one or one with `..`
  fails the worktree like any malformed `mikage.toml` (`worktree.setup`). They
  should be git-ignored, or they show up as the thread's changes.
- Cloning is best effort: a path that is missing from the project, already in
  the worktree or on a filesystem that cannot clone it is skipped, and
  `serve.log` says why. Only macOS clones today; elsewhere every path is
  skipped.

Verify: build the project, commit a `mikage.toml` with `clone = ["target"]`,
and start a thread: `target` is in its worktree, and a build there compiles only
the workspace's own crates.

Coverage:

- `crates/mikage-orchestration/src/clone_path.rs::from_str`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::base` (cloned before setup
  runs; a missing path)

**`worktree.setup`** Run project setup in new worktrees.

Behaviour:

- If the new worktree contains `mikage.toml` with `setup = ["COMMAND", ...]`,
  each command runs in order with `/bin/sh -c` in the worktree, with stdin closed and
  `MIKAGE_ROOT` (the project root) and `MIKAGE_WORKTREE` set.
  `worktree-planned {commands}` records them all first, and each records
  `worktree-setup {command}` as it starts. Processes a command leaves running
  are ended when it exits.
- While a command runs, the last 4 lines it printed, each cut to 400
  characters, are sent to subscribers as `setup-tail {thread, lines}`
  (`server.subscribe`) whenever it prints. They are not stored in the log.
  A carriage return starts a line too, so a progress bar shows its latest
  state.
- `cancel-worktree` ends the running command and the processes it started
  (`worktree.add`).
- A failing command stops setup and marks the worktree `failed` with ``setup
  command `COMMAND` failed with exit status: N`` followed by the last 20 lines
  of its output, each cut to 8,000 bytes. Setup failures are not retried.
- A restored worktree is marked `failed` too when Git fails in it after setup
  has begun, for example because a command broke the checkout. The next run
  in the thread, or settling and reopening it, sets it up again
  (`worktree.add`, `thread.reopen`).
- A malformed file fails with `` failed to parse `PATH/mikage.toml`: ``
  followed by the parser's message.

Verify: commit a `mikage.toml` with `setup = ["echo foo > bar"]`; after
`cli.thread-new` the worktree has `bar`. With `setup = ["exit 3"]` the state is
`failed`.

Coverage:

- `crates/mikage-orchestration/src/project_file.rs::load`
- `crates/mikage-orchestration/src/setup_command.rs::run`
- `crates/mikage-orchestration/src/watched.rs::run` (lines from both streams;
  a line that is too long; a process the command left running; cancelling)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::setup_cancel` (the tail
  as it is sent and to a new subscriber)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::base` (malformed file)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::setup_breaks_worktree`

**`worktree.remove`** Remove a closed thread's checkout.

Behaviour: closing a thread runs `git worktree remove --force PATH` unless an
open thread shares the path. The thread's checkpoint refs stay
(`run.checkpoint`). A worktree with uncommitted changes (modified tracked
files or untracked, non-ignored ones) is kept, and `serve.log` says so. So is one with commits that would be lost: commits on no
branch, remote branch or tag (a detached `HEAD`), or commits in a checked-out
submodule that are on none of its remotes. A missing path is a no-op. Files that
turn up at the path once git no longer has a worktree there, for example from a
process still writing as it is removed, are moved to `PATH.ID` beside it, so
reopening the thread works and nothing is lost.

mikage owns a directory only when it is directly in `DATA/worktrees` and no
project's folder is that directory or inside it, comparing paths with symlinks,
`..` and letter case resolved. It never resets, cleans, moves, sets up or
removes any other: settling or deleting its thread, removing its project and
cleanup leave the files, the index and the branch as they are, and `serve.log`
says `it has files mikage does not own`. Once the project is removed, the
worktree is the thread's again.

Verify: `cli.thread-close`; with an untracked file in the worktree, the
worktree stays and `serve.log` has a `keeping worktree` line.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::leftovers`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::settle_keeps_uncommitted_worktree`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delete_worktree` (commits on
  no branch)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::thread_in_project_root`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::worktree_opened_as_project`
- `crates/mikage-orchestration/src/owned.rs::new`
- `crates/mikage-orchestration/src/repository.rs::stranded`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::delegate_wakes_parent`

**`worktree.cleanup`** Remove worktrees by rule.

Behaviour:

- Settings (`settings.configure`), all off by default:
  `worktree.delete-merged` removes a worktree, and deletes its branch if that is
  the one mikage made for the thread (`worktree.branch-name`), once merging the branch into the default branch would change nothing
  (its commits, or their squashed equivalent, are in it), or once a commit there
  is the branch squashed, also when later ones change the same lines; an open thread's
  branch counts only when it has commits beyond the thread's base.
  `worktree.delete-inactive` (1 to 3650 days, or `off`) removes the worktree of a thread
  whose newest run, or its creation, is older than that. `worktree.delete-unchanged`
  removes the worktree of a settled or archived thread with no commits beyond
  the default branch. The last two keep the branch and the history.
  `worktree.keep` decides which local changes keep a worktree: `uncommitted`
  (the default: edits and untracked files), `tracked` (edited tracked files
  only) or `any` (also ignored files, except under `node_modules`). A project
  sets `worktree.cleanup` to `off` (never) or `custom` (its own values of
  these keys, each one it leaves unset at its default); unset, it inherits the
  rules for all projects.
- The default branch is the remote's `HEAD` (`refs/remotes/REMOTE/HEAD`), else
  the project checkout's `HEAD`.
- Never removed: a worktree another thread shares, one still being added, a
  directory mikage does not own (`worktree.remove`), and one whose thread has a
  running session or a queued or running run (kept with `thread is running or
  has pending work`). A worktree with local changes is
  kept with `has local changes`, and one with commits that would be lost
  (`worktree.remove`) with `has commits on no branch` or `has unpushed
  submodule commits`.
- When a rule is on for all projects, a folder under `DATA/worktrees` named
  after a thread the log does not have, that is a linked git worktree, is
  removed too (unless it has local changes), with its checkpoint refs; its
  branch is kept.
- `cleanup` (`cli.cleanup`, the app's Delete now) and a sweep when `serve`
  starts and every hour plan the run: they record `cleanup-started {id,
  entries, threads}` with the worktrees they keep and those they will remove,
  and queue one `clean-worktree {cleanup, path, thread}` effect per removal on
  the thread's lane, so it runs in order with the thread's other worktree
  effects and is retried like them (`server.effects`). Each effect checks the
  rules again, checks for local changes again just before it removes the
  worktree (`git worktree remove --force`), deletes a
  merged branch and records `worktree-cleaned {cleanup, entry}` with
  `removed {bytes}`, `kept {reason}` or `failed {message}`. When it runs again
  because the server stopped right after removing the worktree, it records
  `removed` with 0 bytes. A removed thread's
  `worktree_state` is `removed` until it is restored (`worktree.add`). A sweep
  that removes nothing records nothing; a cleanup still running is reused.
- State rejects a second `cleanup-started` while one is running (``cleanup `ID`
  is still running``) and results for another cleanup or thread (``cleanup
  `ID` not found``, ``cleanup `ID` is not waiting on thread `THREAD```).

Verify: `cli.cleanup`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_keeps` (untracked
  files, and the `tracked` setting)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_keeps_any` (the
  `any` setting, commits on no branch)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_restores` (run
  again after the worktree is gone)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_merged` (the
  merged rule, open threads, a squash whose lines changed since)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_unchanged` (the
  unchanged rule, a branch mikage did not make)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_orphans` (worktrees
  left by threads the log does not have)
- `crates/mikage-orchestration/src/repository.rs::linked` (the repository of an
  orphan whose project is a submodule)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::cleanup_sweeps_inactive`
  (the periodic sweep, with an injected interval)
- `crates/mikage-protocol/src/state/tests.rs::cleanup`
- `crates/mikage-protocol/src/state/tests.rs::rules` (inherit, off and custom)
- `tests/thread.rs::cleanup`

**`worktree.commit`** Commit, and optionally push, a thread's changes.

Behaviour:

- `commit {thread, branch?, files?, message?, push}` records `worktree-committing {message,
  push}`, queues the commit and answers `done` at once. An empty `files` fails
  with `choose at least one file to commit`, unless it also pushes or opens a
  pull request, which then commits nothing. `push` on a thread
  without a `remote` fails with ``thread `ID` has no remote to push to``; a
  second commit while one is in progress fails with ``thread `ID` already has
  a commit in progress``; a worktree that is not ready fails with ``thread
  `ID` has no ready worktree``. The commit runs after the thread's current
  turn, also one the agent started on its own. While a delegated task or a
  side chat works in the same checkout it fails with ``thread `ID` shares its
  worktree with a queued or running run``. Until the commit is made, no run starts in that
  checkout; one queued meanwhile, there or in a task that shares it, waits.
- Before it writes the message and again before it commits, the effect reads
  the branch the worktree is on. With `branch` it fails unless that is the one:
  `` `PATH` is no longer on `BRANCH`: nothing was committed ``. Without it, the
  default branch (`project.branches`) is refused: `` `BRANCH` is the default
  branch of `PATH`: commit to it from the app or with `mikage thread commit
  --branch BRANCH` ``. In a project's checkout (`thread.checkout`) it also
  refuses a detached `HEAD` (`` `PATH` is not on a branch: switch to one before
  committing ``) and a merge, rebase, cherry-pick, revert, bisect or patch in
  progress (`` `PATH` is in the middle of a merge: finish or abort it before
  committing ``).
- The commit takes every changed file (`git add --all`), also ones the agent did
  not touch. With `files` it takes only those paths, each from the root of the
  worktree and read literally (`git commit --only`, or a plain commit when
  nothing else is staged, which a merge needs): an untracked one is added, one
  that is gone is removed, and a rename is its old and its new path. What is
  left out stays as it was, staged or not, the generated message describes only
  the chosen files, and when none of them has changed the commit fails with
  ``no changes to commit in `PATH```. A chosen path that is neither in the
  worktree nor known to git fails with ``no file `FILE` to commit in `PATH```.
  When `git commit` fails, for example
  because a hook refused, the
  index is put back as it was. A blank or missing message is generated from a
  copy of the index (phase `generating`): `text.harness`, else the thread's
  harness, with
  `harness.NAME.text-model` (`harness.text`) gets the branch, the
  staged `git diff --cached --stat` and a capped staged patch, and answers a
  JSON `subject` (imperative, at most 72 characters, no trailing period) and
  `body`. If generation fails or times out after 60 s, the thread's title is
  the message. It then runs `git commit --quiet --message MESSAGE` (phase
  `committing`) in the worktree with the user's git configuration and, with
  `push`, `git push --quiet --set-upstream REMOTE HEAD` (phase `pushing`)
  with terminal prompts disabled. From a project's checkout it pushes
  `refs/heads/BRANCH` to the branch's own push remote, else the thread's, and
  leaves an upstream that is already set. A push that takes more than 10 minutes is
  stopped and fails with `` `git push` did not finish within 600s ``. Each phase is recorded as
  `worktree-commit-phase`. It records `worktree-committed {commit, pushed}`
  and clears `uncommitted` on every thread sharing the worktree, or, while
  `git status` still lists anything, such as the files left out, records
  `worktree-changed {uncommitted: true}` for them after it; the thread's
  `commit` becomes `committed`.
- On a clean worktree `push` pushes the commits already there, such as after a
  failed push; without it the commit fails with ``no changes to commit in
  `PATH```. When the server stopped after making the commit but before recording
  it, the restart finds the worktree clean, or with `files` the chosen paths
  unchanged, and records that commit. A process
  that a git hook leaves running does not hold the commit up. A failed push records `worktree-commit-failed {commit, message}` (the commit stays
  and `uncommitted` is cleared). Failures set the thread's `commit` to
  `failed` with the message and are not retried.

Verify: `t commit $THREAD` after a fake agent writes a file prints the commit;
`git -C DIR/worktrees/THREAD log -1 --format=%B` prints `Foo bar`, a blank
line and `- baz` (the fake agent's generated message).

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout_commit` (the
  default branch, another remote)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::checkout_commit_refused`
  (also a failing hook)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::commit`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::commit_files` (the files
  left out stay uncommitted)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::commit_message`
- `crates/mikage-orchestration/src/repository.rs::commit_files` (untracked,
  renamed, deleted and already staged files)
- `crates/mikage-orchestration/src/repository.rs::staged` (the index is left
  alone)
- `crates/mikage-orchestration/src/repository.rs::write_index` (no lock is left
  behind, and another's is kept)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::crash_commit` (the server
  stops before each write, with a file left out)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::lease` (waits for a turn
  the agent started; runs wait for the commit)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::network_timeout`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::rewind_shared` (a task in
  the same checkout)
- `crates/mikage-orchestration/src/repository.rs::commit_hook`
- `crates/mikage-orchestration/src/commit_prompt.rs::render`
- `crates/mikage-orchestration/src/reply.rs::commit_message`
- `crates/mikage-protocol/src/state/tests.rs::commit`
- `crates/mikage-protocol/src/state/tests.rs::errors`
- `tests/thread.rs::commit`

**`worktree.pull-request`** Commit, push and open a GitHub pull request.

Behaviour:

- `commit {thread, message?, pr: true, push: true}` fails at once on a thread
  without a remote with `Add an "origin" remote before creating a pull request.` and on
  a detached worktree with `Cannot create a pull request from detached
  HEAD.`; the commit fails with ``Cannot create a pull request from `BRANCH`,
  the default branch.`` on that branch. Otherwise it records `worktree-committing {message, pr: true, push:
  true}` and queues the commit like `worktree.commit`.
- The effect first checks GitHub through `gh` on the server: no `gh` fails
  with `GitHub is not available on this server: Install the GitHub
  command-line tool (\`gh\`) via https://cli.github.com/ or your package
  manager (for example \`brew install gh\`).`; a remote whose host is not
  GitHub fails with ``Remote `REMOTE` (`URL`) is not on GitHub. No pull
  request was opened.``; `gh auth status --hostname HOST` failing on a
  GitHub host fails with `GitHub is not authenticated on this server. Sign in
  or configure credentials using the \`gh\` tool on the server host to enable
  change request features.`
- Uncommitted changes are committed (with a generated message when none is
  given) and the branch is pushed; a clean worktree, or an empty `files`,
  which leaves the changes uncommitted, pushes `HEAD`. If `gh pr
  view` finds an open pull request for the branch it is reused. Otherwise
  (phase `describing`) the text harness gets the base and head branches, the
  commit log, diff stat and capped patch since the thread's base (in a
  project's checkout, since the branch left the remote's default one), and the
  thread's prompts, and answers a JSON `title` and Markdown `body`; `gh pr
  create --title TITLE --body BODY` opens the pull request (phase `opening`),
  or `gh pr create --fill` if generation failed. The pull request is read back
  with `gh pr view --json number,state,title,url`, then its status as
  `worktree.pull-request-status` reads it, and recorded as
  `pull-request-opened {pull_request: {number, status?, title, url}}` on the
  thread, before `worktree-committed`. The two are asked for apart because a
  token may read a pull request and not its checks: when `gh` refuses the
  status or does not answer in time, the pull request is recorded without
  one.
- A failed `gh` command fails the commit with ```gh COMMAND` failed:
  STDERR``, and one that takes more than 10 minutes is stopped and fails it
  with `` `gh COMMAND` did not finish within 600s ``. Only `gh pr view`
  answering `no pull requests found` counts as having none.

Verify: with `gh` authenticated and an `origin` on GitHub, `t pr $THREAD`
prints the pull request's URL and the app's details show `#N TITLE`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::pull_request` (also a
  token that cannot read checks, and one that leaves changes uncommitted)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::network_timeout`
- `crates/mikage-orchestration/src/github.rs::host`
- `crates/mikage-orchestration/src/pull_request_prompt.rs::render`
- `crates/mikage-orchestration/src/reply.rs::pull_request`
- `crates/mikage-protocol/src/state/tests.rs::commit`
- `tests/thread.rs::commit`

**`worktree.pull-request-status`** Track a pull request's state, checks and review.

Behaviour:

- A thread's pull request has a `status {checks: {failing, passing, pending},
  review?, state}`, read with `gh pr view URL --json
  isDraft,reviewDecision,state,statusCheckRollup` in the
  thread's worktree and stopped after 15 seconds. `state` is `open`, `draft`
  (open and a draft), `merged` or `closed`. `review` is `approved`,
  `changes-requested` or `required`, and absent when GitHub reports no
  decision. Each check run and commit status counts once: `pending` while it
  is queued, running, expected or waiting for an action; `failing` for a
  failure, an error, a timeout, a startup failure or a cancellation; `passing`
  for a success. Skipped and neutral ones are not counted.
- It is read when the pull request is opened or reused
  (`worktree.pull-request`), after a push that opens none, on `refresh
  {thread}` (which the app sends for a thread with a pull request when it is
  selected, its window gets the focus or its details are shown), and, when
  `serve` starts and every 2 minutes, for every open thread whose pull request
  is not known to be merged or closed.
- `pull-request-changed {status, thread}` is recorded only when the status
  differs from the stored one.
- Without `gh`, signed out, offline, or when the read fails or times out,
  nothing is recorded and no error is shown: the thread keeps its pull request
  and its last status.
- `merged` is GitHub's state of the pull request and is used for nothing else.
  The cleanup rule `worktree.delete-merged` asks git whether the branch's
  commits are in the default branch (`worktree.cleanup`) and does not read it.

Verify: `--scene pull-request`, `--scene pull-request-draft` and `--scene
pull-request-merged`; with `gh` authenticated, `t pr $THREAD`, then `t list
--json` shows `pull_request.status`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::pull_request_status` (no
  `gh`, offline, an unchanged status, the interval, a merged pull request is
  left alone)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::pull_request` (after a
  push)
- `crates/mikage-orchestration/src/github/status_view.rs::status`
- `crates/mikage-protocol/src/checks.rs::rollup`
- `crates/mikage-protocol/src/state/tests.rs::commit`
- `crates/mikage-ui/src/view/tests.rs::details`

**`worktree.switch`** Create and switch branches in a thread's worktree.

Behaviour:

- `branches {project, thread}` answers the local branches of the thread's
  repository, most recently committed first and with the ones mikage made for
  threads, the `current` branch of the thread's worktree, the `default` one
  (`project.branches`) and, as `occupied`, the branches checked out in another
  worktree, which git does not check out twice.
- `switch-branch {branch, thread}` switches the thread's worktree to a local
  branch (`git switch`), and `create-branch {branch, thread}` makes a branch
  at the current commit and switches to it. The thread must be open
  (``thread `ID` is closed``) with a ready worktree (``thread `ID` has no ready
  worktree``). Only a person can send
  them: the gate refuses both to tools. The answer comes after the worktree
  was read again (`diff.changes`), so every open thread there has the new
  `branch`, changes and upstream.
- A switch gives every open thread in that worktree a new `base`: the merge
  base of the branch switched to and the default branch (the remote's default
  branch when the remote names one, else the local one of `project.branches`),
  or the branch's own commit when there is no default branch or the two share
  no history. It is recorded as `worktree-requested {base}` in the commit
  that records `worktree-branched`, so the changes, the diff, and the commit
  and pull request prompts start where the new branch left the default one,
  and a worktree that cleanup removed comes back with that base
  (`worktree.add`). A branch that was made keeps the base: it starts at the
  same commit, so what the thread changed is the same. So does a switch made
  outside mikage, which is only followed.
- Uncommitted changes come along when the other branch does not touch the same
  files; nothing is stashed. Otherwise the switch is refused, changing nothing,
  with `Your local changes would be overwritten by switching branches. Commit,
  stash, or discard them, then switch again.`. Any other failure is git's own
  message: a branch that exists already or is checked out in another worktree.
  The refusal is the answer even when the worktree cannot be read afterwards.
- A branch in a command (`switch-branch`, `create-branch`, `commit`, `push`)
  is a `BranchName`: a name `git check-ref-format --branch` refuses, one that
  starts with `-` among them, is refused when the command is read, with an
  error that says `` `NAME` is not a valid branch name ``. A branch in a stored
  event or effect is not checked.
- Both are refused with `A run is queued or running in this worktree. Switch
  branches when it finishes.` while the thread, or another thread in the same
  worktree, has a queued or running run, and with `A git action is in progress
  in this worktree. Switch branches when it finishes.` during a commit, pull
  or push there (`worktree.commit`, `worktree.sync`).
- A branch a person switched to or made is never the branch mikage made for
  the thread (`worktree.branch-name`), so cleanup removes the worktree and
  leaves that branch (`worktree.cleanup`). In a project's checkout the thread
  follows the switch as it follows one made outside mikage
  (`thread.checkout`).

Verify: in the app, `app.branches`; then `git -C $DATA/worktrees/$THREAD branch
--show-current` names the branch chosen.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::switch_branch` (a new
  branch, the listing, a change that conflicts and one that comes along, the
  base after a switch and after making a branch, a running run, and cleanup
  leaving the branch made here)
- `crates/mikage-protocol/src/branch_name.rs::from_str`
- `crates/mikage-protocol/src/state/tests.rs::worktree` (a new base for a
  ready worktree)
- `crates/mikage-protocol/src/state/tests.rs::named` (a branch found on a
  worktree mikage did not name is not taken for mikage's own)

**`worktree.sync`** Count commits ahead and behind, pull and push.

Behaviour:

- A thread's `upstream {ahead, behind}` is how many commits its branch has
  that its upstream lacks and the reverse, from `git rev-list --count
  --left-right HEAD...@{upstream}`; it is absent on a detached HEAD and for a
  branch with no upstream. It is read whenever `diff.changes` is, and after
  every commit, pull and push, against the upstream as last fetched: nothing
  fetches in the background.
- `push {branch?, thread}` pushes the branch as it is and commits nothing,
  also with uncommitted changes. It needs a remote (``thread `ID` has no remote
  to push to``), and on the default branch the branch named, as
  `worktree.commit` does.
- `pull {thread}` fetches the branch's upstream, without prompts and for at
  most 15 seconds as `worktree.start-from-remote` does, then fast-forwards to it. It is
  refused with `A run is queued or running in this worktree. Pull when it
  finishes.` while the thread, or another thread in the same worktree, has a
  queued or running run.
- Both record `worktree-syncing {sync, thread}` and run as an effect behind
  the thread's other work; the thread's `commit` is `committing` with phase
  `pushing` or `pulling` meanwhile, and one git action runs at a time
  (``thread `ID` already has a commit in progress``). They end with
  `worktree-synced {commit, pushed, thread}`, which leaves `uncommitted` alone,
  or with `worktree-commit-failed {message}`.
- A pull fails, changing nothing, with `Commit or discard your changes before
  pulling.` when `git status` lists anything, `Current branch has no upstream
  configured. Push with upstream first.`, `Branch has diverged from upstream.
  Rebase or merge first.` when both sides have commits after the fetch, the
  shared-worktree message of `worktree.commit`, or git's own message. A
  branch that is only ahead stays as it is.
- When reading the worktree after a failed push or pull fails too, the thread
  shows the push or pull's own message.

Verify: `--scene git-options`; in the web demo (`MIKAGE_DEMO=1`) the branch
row reads `↑2` until `git-push` is clicked.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::sync` (no upstream, a push
  that leaves uncommitted changes, a dirty pull with a file that cannot be read,
  a diverged pull, a fast-forward, a running run)
- `crates/mikage-protocol/src/state/tests.rs::commit`
- `crates/mikage-ui/src/view/tests.rs::git_options`

**`diff.changes`** Track each thread's changes.

Behaviour: after every run ends, and on `refresh {thread}`, which the app sends
when a thread in a project's checkout, or one with a pull request while its
details are shown, is selected or its window gets the focus,
the server diffs the thread's worktree against
the thread's base (or the base of a thread sharing the worktree, else `HEAD`),
counting committed, staged, unstaged and untracked (not ignored) changes. If the
per-file `{path, additions, deletions}` list or `uncommitted` (whether `git
status` lists anything) differs from the stored one, `worktree-changed` is
recorded for every open thread on that worktree; one with another base keeps its
own list and takes only `uncommitted`. So is `worktree-branched
{branch, remote}` when the worktree is on another branch or the repository's
remote has changed, and `upstream-changed {thread, upstream?}` when the
branch's standing against its upstream has (`worktree.sync`).

Verify: `t send $THREAD tool`; after the run `t list --json` shows `changes`
with path `foo` and `additions` 1.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::diff`
- `crates/mikage-orchestration/src/repository.rs::diff`
- `crates/mikage-orchestration/src/repository.rs::diff_submodule`
- `crates/mikage-protocol/src/state/tests.rs::worktree`

**`diff.files`** Fetch the full diff.

Behaviour: `diff {options, thread}` answers `diff {files}`, each with `path`,
`additions`, `deletions` (both 0 for binary files), its `git diff` `patch` and
`truncated`, in git's order, and refreshes `diff.changes` (always from the default
comparison). `options` has `scope` (`changes`: against the thread's base as in
`diff.changes`, or against the merge base of `base` and `HEAD` when `base` names
a ref; `uncommitted`: against `HEAD`; `turn {run}`: what run `run` changed,
from its start checkpoint to its end checkpoint, `run.checkpoint`) and
`ignore_whitespace` (git's `--ignore-all-space`; a file whose only changes
are whitespace is left out). A `base` with no common commit fails with ``no
common commit between `REF` and HEAD``. A turn fails with ``run `RUN` not
found``, ``run `RUN` is not in thread `THREAD``` or, without both
checkpoints, ``run `RUN` has no turn diff``. A thread whose worktree no
longer exists has no files.

So the answer fits a WebSocket frame, a file's patch is cut at the last line
that fits in 1 MiB, and once the encoded patches reach 8 MiB later files keep
only their header lines. A patch is also cut before the first line that is not
UTF-8. In each case `truncated` is true and `additions` and `deletions` still
count every change. The app lists every file, also one without a patch.

Verify: protocol `diff`; the app's diff panel (`app.inspector`).

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::diff`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::diff_options`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::turn_diff`
- `crates/mikage-orchestration/src/repository.rs::diff`
- `crates/mikage-orchestration/src/repository.rs::cap` (per-file and whole
  limits, text that is not UTF-8)
- `crates/mikage-ui/src/diff_panel.rs::show_empty_patch`

Desktop app
-----------

The desktop app, `mikage-desktop`, is a client of the same protocol. Its surfaces
follow the [design system](design/README.md) and are compared with the
reference app in [parity.md](parity.md); the entries below list the behaviour
it guarantees. Element keys are given in backticks; `ID` stands for a thread, run
or approval id. `--scene` starts from seeded state for screenshots and does not
talk to a server; `SCENES` in `crates/mikage-ui/src/scene.rs` lists every scene.

**`app.connect`** Attach to, replace, or start the server.

Behaviour:

- The app reads `MIKAGE_DATA/token` and connects to `MIKAGE_ADDRESS`. If a
  server answers and its `hello` build (`server.auth`) matches the fingerprint
  of the `mikage` binary next to `mikage-desktop` (or that binary is missing), the
  app uses it.
- If the build differs and the app started that server (its `hello` pid is the
  one in `DATA/serve.pid`, which the app writes whenever it starts a server),
  the app sends `shutdown`, waits up to 5 seconds for the connection to close,
  then kills that process, and starts its own server.
- If the build differs and the app did not start it, the app leaves it running
  and the banner shows `The mikage server is an older build than this app.
  Restart it to connect.`, or `The mikage server is a newer build than this
  app. Update the app to connect.` when the server's fingerprint is later. The
  footer shows `Offline` and the app keeps retrying (`server.subscribe`); the
  same notice appears when a reconnect finds another build. Once a server of
  its build answers it connects and clears the notice.
- With no server it starts `mikage --data DATA serve --address ADDRESS` in its
  own process group, appending stderr to `DATA/serve.log`, and retries every 100
  ms, 100 times. The server gets the `PATH` of the user's interactive login
  shell (`$SHELL -i -l`, given 5 seconds), so an app opened from the Finder,
  whose `PATH` is only the system directories, still finds the harnesses. If the server it started exits, the banner shows
  `mikage server stopped: ` and the last `error:` in `DATA/serve.log` at once
  (for a database too old to migrate, `` database `PATH` has schema version
  `N`, but this mikage reads `4` to `6`: remove it to start over ``). Other failures show `` mikage
  server did not start, see `DATA/serve.log` ``, or ``an older mikage server on
  `ADDRESS` would not stop; quit it and reopen mikage`` when only a different
  build answered. After any of these the footer shows `Not connected`.
- Until it is attached and has applied the replay, the window shows `loading`
  in place of the sidebar and any empty state, so it never lands on `Point me at
  a folder.` or a hero it is about to replace. `loading` is blank for its
  first 400 ms, then fades in the logo over `loading-status`, a spinning arc
  and `Starting mikage…` while the app starts a server or `Connecting…`
  otherwise. A failure, `Offline` or a build notice ends it, and the banner and
  footer below take over. The demo connects at once and never shows it.
- Once attached it subscribes from the start of the log, fetches harnesses, and
  the sidebar footer's `connection` indicator, right of `settings`, shows a
  green dot labelled `Connected` (the address in its tooltip), and a red dot
  with `Offline` or `Not connected`.

Verify: UI script against an empty `$DATA` with no server; the `--tree` dump
shows `connection` labelled `Connected` and `$DATA/serve.log` exists. With a
project in `$DATA` and no server, `--realtime --tree-at 0.05,0.6` shows
`loading` with no `empty` or `hero`, then `loading-status` with `Starting
mikage…`, and the final dump shows `hero`; `--scene loading` shows the
status line. Against a
`$DATA/mikage.redb` written by a newer mikage, the banner names the schema
version within a second and the footer shows `Not connected`. Start
`serve` by hand, `touch` the `mikage` binary next to `mikage-desktop` and open the
app: the banner shows the older-build notice and the server keeps running.

Coverage:

- `tests/ui.rs::send` and the other `tests/ui.rs` tests attach to a running
  server of the same build; starting a server and replacing a stale one have
  none
- `crates/mikage-ui/src/backend.rs::stale` (only a server of another build
  whose pid is in `DATA/serve.pid` is replaced)
- `crates/mikage-ui/src/state/tests.rs::receive` (both build notices, cleared on
  connect)
- `crates/mikage-ui/src/state/tests.rs::boot` (loading lasts through the replay and
  ends on connect, a failure, `Offline` or a build notice)
- `crates/mikage-client/src/subscription.rs::mismatch`

**`app.offline`** Keep working when the server goes away.

Behaviour:

- When the connection drops, or goes silent for 30 seconds (`server.subscribe`),
  and an immediate reconnect fails, the banner
  (`error`) shows `Lost connection to the mikage server.`, the sidebar footer
  shows `Offline`, running threads show status `Offline`, and the composer
  placeholder becomes `Offline. Your draft is kept.` Actions that need the
  server leave the draft in place. `error-dismiss` hides the banner. An error
  that was showing before comes back once the notice is gone.
- The app keeps reconnecting to the same address (`server.subscribe`); it does
  not start a server. A server of another build shows the build notice
  instead (`app.connect`). Once a server of the same build answers it resumes
  after the last event it applied, fetches harnesses, refetches the open
  inspector's diff, shows `Connected` and clears the lost-connection banner.
- After a failed start, actions that need the server show `Not connected to
  the mikage server.`

Verify: UI script that kills `serve` mid-run, then types into `composer` and
presses Enter; restart `serve` on the same address and `t send` a prompt; the
`--tree` dump shows `connection` reading `Connected` and the new turn.

Coverage:

- `tests/ui.rs::reconnect`
- `crates/mikage-client/src/client.rs::heartbeat` (a silent connection drops)

- `crates/mikage-ui/src/state/tests.rs::error_outlives_an_outage`
- `crates/mikage-ui/src/state/tests.rs::unread` (the inspector is refetched)
- `crates/mikage-ui/src/state/tests.rs::submit`
- `crates/mikage-ui/src/state/tests.rs::question` (offline error)
- `crates/mikage-ui/src/component/composer.rs::unavailable`

**`app.errors`** Show server errors.

Behaviour: any command that fails shows its error text in the banner (`banner`,
`error`), for example `` server error: thread `ID` uses harness `codex` ``.
`error-dismiss` clears it. The browser demo answers every command once, as the
server does, and refuses one it has no script for with `not available in the
demo`.

Verify: unit; UI script that settles a thread with a live session
(`app.sidebar.settle`).

Coverage:

- `crates/mikage-ui/src/state/tests.rs::receive`
- `crates/mikage-ui/src/demo/stage/tests.rs::replies` (the browser demo)

**`app.title`** Name the window after what it shows.

Behaviour: the window's title is `PROJECT / THREAD` for an open thread (`No
project / THREAD` outside a project), the project's name on its new thread
page, `Inbox`, `Scheduled`, and otherwise `mikage`. The app draws its own
title bar, so the title shows where the system lists windows: the window
switcher, the Window menu and the Dock.

Verify: unit.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::window_title`

**`app.welcome`** Welcome a new user with their agents and a first project.

Behaviour:

- With no projects and nothing else selected, the main area shows `empty`:
  the logo, `Point me at a folder.` and `agents-summary`, which reads
  `You're set. N agents ready.` (`1 agent ready.`), `Set up your agents.
  Install one or sign in.` when none is ready, or `Looking for your agents…`
  while none is ready and a check is still out. The page is derived from the
  projects in `State`: nothing records that it was seen, and the hero takes
  its place once a project exists (`app.hero`).
- `agents` lists every enabled harness as `agent-NAME`: ready ones first,
  then signed out, needing attention and being checked. A ready one shows its
  account and `Ready`. A signed-out one shows `Not signed in` with
  `agent-NAME-sign-in` (`Sign in`, which sends `sign-in` with the agent's
  own method, `harness.unauthenticated`), or, when it only signs in from a
  terminal, `` Run `COMMAND` in a terminal ``. One that failed its checks, or
  runs a known broken or unsupported version, shows the reason with
  `agent-NAME-details` (`Details`), which opens Settings → Providers
  (`app.settings.providers`). One without a result yet shows `Checking…`.
- Harnesses that are not installed fold under `agents-more` (`N not
  installed`), which is open, and no longer a button, when no other agent is
  listed. Each says what is missing, `` `PROGRAM` is not on your PATH ``, and
  nothing else: the page shows no install command, because mikage's own
  documentation gives none.
- `agents-refresh` (`Refresh`) checks every harness again
  (`harness.probe`).
- Under `Projects`, `welcome-source-0` to `welcome-source-2` are `New
  project`, `Open folder…` and `Clone from URL`, and open what the same
  sources open from the palette (`app.project.open`). `start-scratch`
  (`Start without a project`, ⌥⌘N) opens the scratch project.
- The page scrolls when the window is too short for it.

Verify: `--scene welcome` (an agent in each state) and `--scene empty` (none
installed); UI script on `--scene welcome`: tap `agents-more`, then
`welcome-source-0`, and the tree shows the `add-project` dialog.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::welcome` (the summary, the fold, sign-in, a
  source, and the page going once a project exists)
- `crates/mikage-ui/src/readiness.rs::of` (what each probe counts as)

**`app.project.open`** Add a project.

Behaviour:

- With no projects the main area shows the welcome page (`app.welcome`), whose
  `Projects` rows open the sources below directly.
- ⌘O, the `Add project` palette action, and `Add project…` in
  the hero's and the sidebar's project menus open the palette's `Sources`
  page (`app.palette`): `New project`, `Open folder…` and `Clone from URL`.
- `Open folder…` opens a native folder dialog. Choosing a folder opens the
  project (`project.open`), selects it and focuses its composer. A dialog
  that cannot open shows its error in the banner.
- `New project` opens the `add-project` dialog with `Name` (focused) and
  `Location`, which starts as the folder holding the current project, else
  `~`; `Choose…` picks it in a folder dialog. A line under the fields reads
  `Creates LOCATION/NAME`. Enter or `Create` sends `create-project`
  (`project.create`), the button reading `Creating` meanwhile; the project
  is selected when it opens. A name that is empty or holds a slash is refused
  in the dialog.
- `Clone from URL` opens the same dialog with `Git URL` and `Destination`.
  The destination follows the URL (the location plus the repository's name
  without `.git`) until it is edited by hand. Enter or `Clone` sends
  `clone-project` (`project.clone`) and the dialog closes when the clone
  starts.
- A refusal from the server shows in the dialog, in red under the fields, and
  the dialog stays open for another try.
- Each clone has a row under the header (`clone-N`): `Cloning NAME · STAGE ·
  PERCENT%` with `Cancel`, or `Failed to clone NAME: MESSAGE` (git's
  message without its `fatal:`) with `Dismiss`; both send `cancel-clone`.
  When a clone finishes its row goes.
  If the main area shows a new thread page with an empty composer the
  project is selected; otherwise, on another page or with a draft being
  written, a row `cloned-N` reads `Cloned NAME` with `Dismiss` and `Open
  project`, which selects it. The row is this window's own and goes when
  the project is selected or removed.
- Dropping folders on the window, outside the composer, opens each as a
  project. Dropped files show `Only folders can be added as projects. Drop
  files on the composer to attach them.` in the banner. The web build takes no
  drops.
- The browser demo creates and clones in memory: a clone takes about two
  seconds and only the transport is checked.
- `start-scratch` on the welcome page, `or start without a project` under the
  hero, ⌥⌘N and the `New thread without a project` palette action open the
  scratch project (`project.scratch`) and select it, focusing its composer
  even when the server creates the project a moment later. Its hero reads
  `What should we work on?` over a `No project` chip.
- The hero's project name, or the chip, is `hero-project`: a menu of every
  project (the current one checked), `No project` and `Add project…`. Choosing
  one selects it; the composer's draft stays.

Verify: UI script on the demo: ⌘O, tap `palette-2`, type a URL, Enter; the
tree shows `clone-0`, then `cloned-0`; tap `cloned-0-open` and the hero
reads `What should we build in NAME?`. `--scene add-project`,
`--scene new-project`, `--scene clone-project`, `--scene clones`.

Coverage:

- `tests/ui.rs::new_project` (the app creates a project on a real server)
- `crates/mikage-ui/src/view/tests.rs::add_project` (the sources, the clone dialog,
  a refusal, the row and its `Cancel`, a finished clone on a new thread page,
  elsewhere and under a draft)
- `crates/mikage-ui/src/add_project.rs::command` (what each form sends or
  refuses)
- `crates/mikage-ui/src/add_project.rs::retarget` (the destination follows
  the URL)
- `crates/mikage-ui/src/view/tests.rs::hero_project_menu`
- `crates/mikage-ui/src/view/tests.rs::new_thread` (focus after a project or the
  scratch project opens)
- `tests/ui.rs::attach` covers the same dialog plumbing for files; the folder
  dialog has none

**`app.sidebar`** List threads.

Behaviour:

- Open root threads are ordered pinned first (`thread.pin`), then by most
  recent activity (`State::recent`), each followed by its children, indented.
  Each thread is listed on its own shelf (open, snoozed or settled): a child
  nests under its parent only when both are on the same shelf, and is
  otherwise a root of its own shelf, so settling or snoozing a parent or a
  child moves only that thread.
  By default (`State::rows`) pinned threads stay on top and the rest are
  grouped by project: a `project-ID` header (the project chip and name) per
  project, in the order of its most recent thread, with the scratch project's
  threads under `No project`, then that project's threads in the same order.
  Clicking a header collapses or expands it; a collapsed header shows how many
  threads it hides, and a dot when one of them waits for you, and keeps the
  selected thread listed. Hovering a header reveals `new-thread-ID` (`New
  thread in NAME`), which opens that project's hero (`app.hero`). Secondary
  click on a header opens a menu: `New thread` opens that project's hero and
  `Copy path` copies its root. The `No project` header shows a dashed
  square instead of a chip. With grouping off (`app.settings`, or `Ungroup
  sidebar threads` in the palette) the list is flat.
- Grouped, each row (`thread-ID`) is one line: the title, truncated with an
  ellipsis, then the status glyph (tooltip: `Waiting for you`, `Working`,
  `Failed`, `Limited`, `New answer`, `Stopped` or `Offline`; none when idle) and
  the time since the last activity, such as a run ending (a live clock while
  working or waiting; the reset time at a usage limit, `app.limit`).
  Pinned rows, above the groups, start with the project chip, which becomes
  `unpin-ID` on hover; children follow their parent with the same row.
- Flat, each row is a card: project chip and time, the title, then the
  status glyph and word (idle threads show their harness, or `New` before
  the first session); children are indented.
- Status precedence: a pending approval is `Waiting for you`; else a thread at a
  usage limit is `Limited`, also once it was read; else a queued or
  running last run is `Working` (`Offline` when disconnected), or `Stopped`
  when it is queued behind a paused queue (`run.resume`); else an unread
  last run is `Stopped` (cancelled), `New answer` (completed) or `Failed`; else
  idle. A thread whose worktree failed reads as its last run failing, and one
  whose setup was cancelled as its last run being cancelled, whatever the run
  that waited for the worktree says (`worktree.add`).
- Above the list sit three nav rows: `new-thread` (`New thread`, `app.hero`),
  `inbox` (`Inbox`, `app.inbox`), showing the count of waiting threads, or
  else of working ones, and `automations` (`Scheduled`, `app.automations`).
  The selected view's row is highlighted. `search`, beside `hide-sidebar` in
  the title bar, opens the palette (`app.palette`).
  At the foot of the list, `snoozed` (`Snoozed N`) and `settled`
  (`Settled N`) headers toggle their shelves, which open in place under
  them: snoozed threads soonest to wake first (`app.sidebar.triage`), then
  closed threads most recent first, each as a dimmed one-line row with its
  project chip, grouped or flat. Archived threads are listed only in Settings
  (`app.settings.archive`).
- A thread holding a message that was typed but not sent, and that is not the
  one open, shows a pencil before its time (`thread-ID/draft`, `Unsent
  draft`); flat, an idle one reads `Unsent draft`. `new-thread` reads `Draft`
  (`new-thread/draft`) while the new thread page holds one and another page
  is open.
- Resting the pointer on a row for 600 ms shows `thread-card` to its right:
  the whole title, then `Project`, `Branch` (when the thread has one),
  `Model` (the harness's mark and the model the thread uses, once a harness
  has run in it) and `Status`: the status word, or `Idle`, `Snoozed` or
  `Settled`. It goes when the pointer leaves the row or reaches the row's
  buttons, and on a click, the row's menu, a rename, the palette or a dialog.
  A narrow window shows none, and none shows while threads are selected
  (`app.sidebar.select`).
- Clicking a row selects the thread. ⌘1 to ⌘9 select the first nine rows
  shown, in the order shown, skipping threads hidden in collapsed groups; the
  rest of the keyboard is `app.keyboard`. ⌘B, `hide-sidebar` and `show-sidebar` toggle the sidebar.
- Dragging `sidebar-resize`, its right edge, sets its width from 208 up to
  the window less 640 (256 by default); a double-click restores 256 and a
  drag below 52 hides the sidebar. Its title bar always fits `project-scope`,
  `search` and `hide-sidebar` beside the macOS traffic lights; where the
  logo has no room, it is left out.

Verify: UI script: create two threads, click `thread-ID`, read `crumb` in the
tree. `--scene sidebar` and `--scene sidebar-flat` show the grouped and flat
lists; `--scene sidebar-settled` shows a parent with an open child in the list
and a settled child on the `Settled` shelf; `--scene drafts` shows a thread
and the new thread page with unsent drafts. UI script: `{"type": "move",
"key": "thread-ID"}`; `thread-card` is in the tree 600 ms later.

Coverage:

- `tests/ui.rs::transcript` (tap `thread-ID`, read `crumb`)
- `crates/mikage-ui/src/state/tests.rs::threads`
- `crates/mikage-ui/src/component/status.rs::of_thread`
- `crates/mikage-ui/src/component/status.rs::rank`
- `crates/mikage-ui/src/view/tests.rs::narrow` (tap `thread-ID`)
- `crates/mikage-ui/src/view/tests.rs::resize`
- `crates/mikage-ui/src/view/tests.rs::sidebar_titlebar`
- `crates/mikage-ui/src/view/tests.rs::thread_age`
- `crates/mikage-ui/src/state/tests.rs::resize`
- `crates/mikage-ui/src/view/tests.rs::palette` (⌘1)
- `crates/mikage-ui/src/view/tests.rs::nav` (⌘B)
- `crates/mikage-ui/src/state/tests.rs::pin` (pinned first)
- `crates/mikage-ui/src/state/tests.rs::rows` (groups, collapse, pinned on top, ⌘1
  order, flat, each thread on its own shelf)
- `crates/mikage-ui/src/view/tests.rs::nav` (`project-ID`, `new-thread-ID`, the
  project menu)

**`app.keyboard`** Move through threads and history from the keyboard.

Behaviour:

- `Go back` (⌘[) and `Go forward` (⌘]) move through what was open: threads,
  a project's new thread page, the inbox and scheduled tasks. `History` keeps
  the last 50 with a cursor; opening something after going back drops what was
  ahead, and opening what is already open adds nothing. A thread that is
  deleted, or a project that is removed, is forgotten. Each command is
  unavailable at its end of the history.
- `Previous thread` (⇧⌘[) and `Next thread` (⇧⌘]) open the thread before or
  after the open one in the order the sidebar shows, which is the order ⌘1 to
  ⌘9 count in, and wrap at the ends. With no thread open they open the last
  and the first; with one thread they are unavailable.
- The thread list is one Tab stop, which lands on the open thread's row. Up
  and Down move a focus ring between rows, project headers and the `Snoozed`
  and `Settled` headers, stopping at the ends, without opening anything.
  Enter or Space does what a click does: it opens the thread, or folds the
  header. ⇧F10 opens the focused row's menu (`app.thread-menu`). A click does
  not move the ring. ⇧Up and ⇧Down select from the ring
  (`app.sidebar.select`).
- `Rename thread` (F2) renames the focused row in place, and otherwise the
  open thread in the header (`app.sidebar.rename`).
- Holding ⌘ alone for 200 ms shows `thread-ID/hint`, a `⌘N` keycap, in place
  of the time and the hover buttons on the first nine rows. Releasing ⌘,
  holding another modifier with it, or the window losing focus hides them.
  They do not show while the terminal has focus or while Settings, the
  palette or a dialog is open.
- All five commands are in the action table, so they are in the palette, the
  menu bar (`app.menu`) and Settings → Keybindings (`app.keybindings`).

Verify: UI script: tap two threads, then `{"type": "key", "name": "[", "cmd":
true}`; `crumb` reads the first thread's title. `{"hold": "cmd"}` shows
`thread-ID/hint` 200 ms later and `{"hold": ""}` hides it. Key `Tab`, `Down`,
`F2`, type `bar`, `Enter` renames the second row.

Coverage:

- `crates/mikage-ui/src/history.rs::travel` (back, forward, a new visit drops
  what was ahead)
- `crates/mikage-ui/src/history.rs::bounded`
- `crates/mikage-ui/src/history.rs::forget`
- `crates/mikage-ui/src/view/tests.rs::keyboard_navigation` (F2 on a row and in the
  header, Up, Down, Enter, Space, ⇧F10, ⌘[ and ⌘], ⇧⌘[ and ⇧⌘] wrapping, the
  hints after 200 ms)
- `crates/mikage-ui/src/chord.rs::shifted` (⇧⌘[ arrives as `{`)

**`app.narrow`** Use the app in a narrow window or on a phone.

Behaviour:

- Below 768 points wide (the web demo on a phone, a narrow window) the sidebar
  is never inline, whatever ⌘B last chose on a wide window. The header always
  shows `show-sidebar`; it and ⌘B open the sidebar as a sheet from the left,
  the window less 12 wide, over `sidebar-scrim`. Tapping the scrim,
  `hide-sidebar`, Escape or choosing a thread or view closes it. The wide
  layout's sidebar visibility is kept and returns when the window widens,
  which also closes the sheet.
- The inspector (`app.inspector`) opens over the page from the right, the
  window less 48 wide, over `inspector-scrim`, which closes it. Thread
  details and their toggle are hidden.
- Sheets slide in and out on `GLIDE`, opaque, while their scrim fades; the
  page under them keeps its layout.
- On macOS nothing sits under the traffic lights: the header and the sidebar
  sheet start after them, the inspector opens the window less their width
  wide when that is more than 48, and Settings and Usage start below the
  title bar's 52 points.
- The composer dock keeps 12 a side, the hero headline wraps, the palette
  keeps 12 from each edge, and settings fill the window with an icon-only
  rail. The shell is inset by the browser's safe-area insets.
- Touch input is Rune's: a tap is a click, a pan scrolls with momentum, and a
  tap on the composer focuses it and raises the on-screen keyboard.

Verify: `mikage-desktop --scene demo --size 393x852` and `--scene sheet` show
the phone layout; on the site, open the demo in a phone-sized browser.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::narrow`
- `crates/mikage-ui/src/view/tests.rs::sheet_closes_when_the_window_widens`

**`app.sidebar.settle`** Settle a thread.

Behaviour: threads nobody uses move to the shelf by themselves
(`thread.settle-inactive`). Hovering a row reveals `settle-ID`, a check icon button with the
tooltip `Settle thread`, after the snooze clock, in place of the row's time
and status, in a slot as wide as the wider of the two, so the title truncates
before it at rest and on hover; it, ⇧⌘S and the
`Settle thread` action send `close-thread`, like `cli.thread-close`, without
asking, even while the thread works: the server stops the run first. The
thread moves to the `Settled N` shelf on its own: a settled child leaves its
open parent, and a settled parent's open children stay in the list, under
their project (`app.sidebar`). On a thread with uncommitted changes the button's label and
tooltip read `Settle thread (keeps uncommitted changes)`. Sending from a
settled thread's composer reopens it (`thread.close`) and moves it back out
of the shelf.

Un-settling: hovering a row on the `Settled N` shelf reveals `unsettle-ID`, an
undo icon button with the tooltip `Un-settle thread`, in place of the row's
time; it, the row menu's `Un-settle` (`app.thread-menu`), and ⇧⌘S and the
`Un-settle thread` action on a settled thread send `reopen-thread`, like
`cli.thread-reopen`. The thread moves back out of the shelf and its worktree
is restored (`thread.reopen`). ⇧⌘S toggles, as the menus offer Settle or
Un-settle in one slot.

Settling, archiving or deleting the open thread opens the thread after it in
the sidebar's order, else the one before it, as soon as the command is sent;
the first thread listed when the open one is not listed, and its project's new
thread page when no thread is. A thread that is not open, or one that settles
on its own, moves nothing.

Verify: UI script: send a prompt, wait for the answer, hover the row, click
`settle-ID`; `mikage thread list` shows the thread `closed`. Then open the
`settled` shelf, hover the row and click `unsettle-ID`; `mikage thread list`
shows it `idle`. Scene: `mikage-desktop --scene settled`.

Coverage:

- `crates/mikage-orchestration/src/orchestrator/tests.rs::session` (a thread with a live session)
- `crates/mikage-ui/src/state/tests.rs::rows` (a settled child or parent)
- `crates/mikage-ui/src/view/tests.rs::settle` (`settle-ID`; ⇧⌘S, `unsettle-ID` and
  the row menu send `reopen-thread`)
- `crates/mikage-ui/src/state/tests.rs::triage` (the next thread opens)

**`app.sidebar.triage`** Snooze, archive and delete threads, with undo.

Behaviour:

- Hovering an open row reveals `snooze-ID` (`Snooze thread`) beside
  `settle-ID`; it opens the snooze menu: `In 1 hour`, `In 3 hours`,
  `This evening` (6 PM, while it is still ahead), `Tomorrow` (9 AM), `Next
  week` (Monday 9 AM), each with its time, then `Indefinitely`, then
  `Custom…`. A snoozed
  thread moves to the `snoozed` shelf until it wakes; its row shows a
  clock and the time left (`45m`, `3h`, `2d`, `∞`), and `wake-ID`
  (`Wake thread now`) on hover.
- `Custom…` opens `snooze-dialog`: `Custom snooze`, `Choose when this thread
  returns to your inbox.`, and two text fields, `snooze-date` (`YYYY-MM-DD`)
  and `snooze-time` (`9:00 AM`, `9am` or `21:00`), filled in with an hour
  from now, in local time. `snooze-preview` reads the time back (`Wakes
  Thursday, December 17 at 9:00 AM`) while both fields make a time in the
  future; a time the clocks show twice means the second once the first has
  passed. `snooze-confirm` or Enter snoozes until then; with anything else they
  show `snooze-error`, `Choose a valid date and time in the future.` The
  dialog closes once the server has accepted every thread. When it refuses
  one, the dialog stays with the date and time as typed and `snooze-error`
  shows the refusal (`Could not snooze N of M threads: REASON` for several);
  editing a field clears it, and trying again sends only the threads that are
  not yet snoozed until then. `snooze-cancel`, Escape or `snooze-scrim`
  close it.
- The thread menu (`app.thread-menu`) adds `Snooze` (the same choices) or
  `Wake`, `Archive` or `Unarchive`, and `Delete…` in red; the last two
  are disabled while a run is active. The palette adds `Snooze thread` (a
  page of the same choices, `Custom…` last), `Wake thread`, `Archive thread` or `Unarchive
  thread` and `Delete thread`.
- Delete opens `delete-dialog`: `Delete thread "TITLE"?`, `This
  permanently clears conversation history for this thread.`,
  `delete-cancel` and `delete-confirm`; Escape or `delete-scrim` cancel.
  Confirming sends nothing when a run was queued or started in the thread
  meanwhile; otherwise it opens the next thread (`app.sidebar.settle`), as
  archiving the open thread does. When the open thread is deleted from elsewhere the app
  opens the newest active thread in its project, else the project's hero.
- Snoozing, archiving and unpinning fade `undo-notice` into the sidebar
  footer, between Settings and the connection dot, for 5 seconds:
  `Snoozed,`, `Archived,` or `Unpinned,` then `undo` (`Undo`, with the
  tooltip `Undo  ⌘Z`).
  `undo`, or ⌘Z outside a text field, restores the previous snooze time (or
  wakes), unarchives or pins again. After a bulk action
  (`app.sidebar.select`) the notice counts the threads, `Archived 3,`, and
  undo restores them all.

Verify: `--scene triage` (snoozed shelf, undo notice), `--scene
delete-confirm`; UI script: hover `thread-ID`, click `snooze-ID`,
`menu-pick` `snooze:MS`; `t list` shows `snoozed`. `menu-pick`
`snooze-custom` shows `snooze-dialog`.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::triage` (undo, its expiry, selection after
  archiving the open thread and after a delete)
- `crates/mikage-ui/src/snooze_choice.rs::all`
- `crates/mikage-ui/src/snooze_choice.rs::remaining`
- `crates/mikage-ui/src/component/triage.rs::snooze`
- `crates/mikage-ui/src/snooze_form.rs::new` (the hour before the clocks
  change)
- `crates/mikage-ui/src/snooze_form.rs::until` (what the fields accept)
- `crates/mikage-ui/src/view/tests.rs::snooze` (`Custom…`, the error, Enter, a
  refusal)
- `crates/mikage-ui/src/state/tests.rs::bulk` (one of several refused)
- `crates/mikage-ui/src/view/tests.rs::thread_menu` (a delete confirmed after a run
  was queued)

**`app.sidebar.select`** Select several threads and act on them at once.

Behaviour:

- ⌘-clicking a row adds it to the selection or takes it out; the first
  ⌘-click also selects the open thread when it is listed. ⇧-clicking a row
  selects every row from the anchor to it, in the order the sidebar shows,
  shelves that are open included; the anchor is the row last ⌘-clicked, or
  the open thread when nothing is selected, and a second ⇧-click replaces
  the range the first one made. With the focus ring on a row
  (`app.keyboard`), ⇧Up and ⇧Down move the ring one row and select from the
  row the ring started on, growing or shrinking the range.
- While anything is selected, the selected rows are the filled ones and the
  open thread keeps only its bold title; no hover card shows
  (`app.sidebar`). The selection (`Batch`) is apart from the open thread:
  selecting opens nothing. Escape, `bulk-clear`, opening a thread or view,
  and an action on a selected thread, in bulk or alone, clear it; an action
  on a thread outside it does not. Only listed rows count: a thread that
  is deleted, archived, or hidden by a closed shelf, a collapsed project or
  another scope is not acted on and leaves the selection.
- With two or more selected, `bulk-bar` shows above the sidebar footer:
  `bulk-clear` (`Clear selection  esc`), `bulk-count` (`3 selected`, or
  `3` in a sidebar under 240 wide), then five icon buttons, each with a
  tooltip such as `Pin 3 threads`: `bulk-pin`, `bulk-snooze` (opens the
  snooze menu of `app.sidebar.triage`, `Custom…` included),
  `bulk-settle`, `bulk-archive` and `bulk-delete`. A slot acts on the
  selected threads its single-thread action is available for and counts only
  those; with none, Pin, Snooze and Settle become `bulk-unpin`,
  `bulk-wake` and `bulk-unsettle` when those apply, and a slot with
  nothing to do is dimmed.
- Secondary click, or ⇧F10, on a selected row opens the same actions as a
  menu: `Pin (N)` or `Unpin (N)`, `Snooze (N)` with the snooze choices or
  `Wake (N)`, `Settle (N)` or `Un-settle (N)`, then `Archive (N)` and
  `Delete (N)…` in red, the last two disabled at 0. On a row that is not
  selected it clears the selection and opens that row's menu
  (`app.thread-menu`).
- Each action sends the single-thread command (`pin-thread`,
  `snooze-thread`, `close-thread`, `reopen-thread`, `archive-thread`,
  `delete-thread`) once per thread, in the sidebar's order. Delete first
  opens `delete-dialog` once: `Delete 3 threads?`, `This permanently
  clears conversation history for these threads.`, or the dialog of
  `app.sidebar.triage` when only one can be deleted. When the open thread is
  settled, archived or deleted with the others, the app opens the first row
  after it that stays, else the nearest before it (`app.sidebar.settle`).
  Refusals are reported together: `Could not archive 1 of 3 threads:`
  and the first refusal's reason; one thread's refusal is the reason alone. Snooze, Archive and Unpin can be undone as
  one (`app.sidebar.triage`).

Verify: `--scene multi-select`; UI script: `{"hold": "cmd"}`, tap two
`thread-ID` rows, `{"hold": ""}`, tap `bulk-archive`; `t list` shows
both `archived`.

Coverage:

- `crates/mikage-ui/src/batch.rs::toggle`
- `crates/mikage-ui/src/batch.rs::extend` (a range, a second range from the
  same anchor, a row that is not listed, a range after its last row has gone)
- `crates/mikage-ui/src/state/tests.rs::bulk` (commands in order, the next thread,
  the undo count, refusals reported together, a deleted thread leaves the
  selection, an action on a thread outside the selection keeps it)
- `crates/mikage-ui/src/view/tests.rs::multi_select` (⌘-click, ⇧-click, Escape,
  another scope and back, ⇧Down and ⇧Up from the ring, the menu,
  `delete-dialog`)

**`app.sidebar.scope`** Scope the sidebar to a project.

Behaviour:

- `project-scope`, beside `search` in the title bar, opens `All
  projects`, the projects by name and `Add project…`, with a check on the
  current choice. Picking a project lists only its threads, grouped or flat,
  shelves included; the button then shows the project's badge and its help
  reads `Projects: NAME`. The palette's `Scope sidebar to a project` page
  offers the same choices.
- The scope is a device preference, `project-scope` in the app's
  `settings.json`, and is dropped when its project is removed.
- A scoped list with no rows shows `No active threads in NAME` (or `No
  threads in NAME yet`) and `show-all-projects`.

Verify: `--scene sidebar-scoped`; UI script: click `project-scope`,
`menu-pick` a project id, read the sidebar.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::project_scope`
- `crates/mikage-ui/src/state/tests.rs::rows` (scoped)
- `crates/mikage-ui/src/preferences.rs::load`

**`app.project.remove`** Remove a project from the app.

Behaviour:

- The project menu (secondary click on `project-ID`) ends with `Remove
  project…` in red, and the palette offers `Remove project NAME` for the
  current project; both are disabled while one of its threads is running.
- They open `remove-dialog`: `Remove project "NAME" and delete its N
  threads?` (or `Remove project "NAME"?`), the path, what is deleted,
  that worktrees with uncommitted changes and the project folder are kept,
  `This action cannot be undone.`, then `remove-cancel` and
  `remove-confirm`; Escape or `remove-scrim` cancel. Confirming sends
  `remove-project` with `force` (`project.remove`); when the project goes,
  its selection, scope and collapsed state go with it.

Verify: `--scene remove-confirm`; UI script: secondary-click `project-ID`,
`menu-pick` `remove`, tap `remove-confirm`; `t project list`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::project_scope` (confirm, removal clears
  the scope)

**`app.sidebar.pin`** Pin a thread to the top of the sidebar.

Behaviour: ⇧⌘P, the `Pin thread` / `Unpin thread` action and the thread menu
(`app.thread-menu`) send `pin-thread` (`thread.pin`). A pinned
row sorts first. Grouped, hovering it turns its project chip into a crossed-out
pin (`unpin-ID`); flat, it shows a pin (`unpin-ID`) after its project chip,
which turns crossed-out on hover. Clicking `unpin-ID` unpins.

Verify: UI script: secondary-click `thread-ID`, `menu-pick` `pin`; `t list
--json` shows `"pinned":true` and the row moves to the top.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::pin`
- `crates/mikage-ui/src/view/tests.rs::thread_menu` (⇧⌘P, `pin`)

**`app.sidebar.rename`** Rename a thread inline.

Behaviour:

- Double-clicking a row, F2 on a focused row (`app.keyboard`), or `Rename…`
  in its menu, swaps its title for the `rename` field with the title selected;
  `Rename thread` in the header menu, or F2 with no row focused, does the same
  in the breadcrumb.
- Enter or moving focus away sends `rename-thread` with the trimmed title
  (`thread.rename`), unless it is unchanged; Escape cancels. An empty title
  sends nothing and shows `Thread title cannot be empty.` Enter and Escape
  give keyboard focus back to what had it, so a row renamed with F2 keeps its
  focus ring. When the server refuses, a banner says why and the field comes
  back with the title as typed, focused unless another field is being typed in.

Verify: UI script: double-click `thread-ID`, type `bar`, Enter; `t list` shows
`bar`.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::rename`
- `crates/mikage-ui/src/view/tests.rs::thread_menu` (double-click, Enter,
  Escape, a refusal)
- `crates/mikage-ui/src/view/tests.rs::keyboard_navigation` (F2, focus returns)

**`app.thread-menu`** Act on a thread from its menu.

Behaviour: secondary-clicking a row opens `Pin` / `Unpin` (⇧⌘P) for open
threads, `Settle` (⇧⌘S) for open threads or `Un-settle` (⇧⌘S,
`app.sidebar.settle`) for settled ones, and `Mark unread` (`app.unread`) on a
thread whose answer has been read, then `Rename…`, then `Copy link` (`app.links`) and `Copy other` with `Thread ID`,
`Branch` (when the thread has one) and `Path`. Clicking the breadcrumb title
(`crumb-title`, which shows a chevron on hover) opens the same menu worded `Pin
thread`, `Settle thread` or `Un-settle thread` and `Rename thread`, with `Mark unread`
after `Rename thread`, led by `Find in thread`
(`app.find`), `New thread on BRANCH`, which opens the project's hero with
the thread's branch as the base branch (`branch` in the composer), and `Fork
from last response` (`app.fork`), disabled until a run has finished.

Verify: UI script: secondary-click `thread-ID` or tap `crumb-title`, then
`menu-pick` an id (`find`, `branch-off`, `fork`, `pin`, `settle`, `unsettle`, `unread`, `rename`,
`link`, `thread-id`, `branch` or `path`).

Coverage:

- `crates/mikage-ui/src/view/tests.rs::thread_menu` (`pin`, `find`, `unread`, `branch-off`)
- `crates/mikage-ui/src/view/tests.rs::settle` (`unsettle`)

**`app.hero`** Start a thread in a project.

Behaviour: selecting a project (or the first project when nothing is selected)
shows `hero`: `What should we build in NAME?`, the composer, and under it
`hero-options`: `placement` (`app.composer.placement`), `branch` (`app.composer.branch`) and `permissions`
(`app.composer.permissions`). ⌘N, the sidebar's `new-thread` row and
the `New thread` action select the current project's hero and focus its
composer; with no project the row opens a thread without one
(`app.project.open`).

Verify: UI script: ⌘N, then read `hero` in the tree.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::new_thread` (⌘N and ⇧⌘N focus the composer)
- `crates/mikage-ui/src/view/tests.rs::inbox` (⌘N from the Inbox)
- `crates/mikage-ui/src/view/tests.rs::nav` (`new-thread`)

**`app.composer.submit`** Send a prompt.

Behaviour:

- Enter in `composer` submits the trimmed text. A prompt with attachments or
  review comments (`app.review-comment`), which are sent after the text, needs
  no text; a composer with none of these does nothing.
  Shift+Enter or Option+Enter inserts a newline. With the send shortcut set
  to ⌘Enter (`app.settings`), ⌘Enter submits and Enter, with or without
  Shift or Option, inserts a newline; the hints below and the `send`
  tooltip name the chosen keys. The field is two lines tall
  and grows with its text to nine, then scrolls.
- If the thread has a pending text question, the text answers it, and
  `question-ID/submit` (`Submit`) beside `send`, or above it where the composer
  is too narrow for both, does the same.
- If the selected thread has a running run, the send key steers with the
  prompt or queues it, as `Follow-up behavior` says (Steer by default), and
  ⌘Enter (⇧⌘Enter when the send key is ⌘Enter) does the opposite for that one
  message (`app.composer.queue`).
- If the thread has a pending approval that is not a question, sending the
  text declines it (`run.send`), so the agent stops waiting and the text runs
  next; the placeholder reads `Send feedback to
  decline this request` (`app.approval`).
- Sending to a paused thread resumes its queue (`run.resume`).
- On the hero it creates a thread titled with the prompt's first line, cut to
  60 characters (`thread.title`), or without text `Attached image`, `Attached
  images` or `File: NAME`, on the chosen base branch, selects it if the
  hero is still open, applies the model choices made in the picker (`configure`), then sends the
  prompt with the chosen harness. In a thread it sends to that thread. The
  composer's attachments go with the prompt (`app.composer.attach`). The
  composer, its attachments, its review comments and the cached file list are
  cleared, and the composer keeps the focus.
- A prompt over 120,000 characters is not sent: the draft stays and the banner
  reads `Message not sent: prompt is N characters; the limit is 120000`
  (`run.send`).
- If the server rejects `create-thread`, `configure`, `send` or the answer to a
  question, the banner reads `Message not sent: REASON` and the prompt and
  attachments go back into the composer they came from: the thread's, or the
  hero's, with its base branch, if no thread was created. In a
  composer the user has typed into or attached to since, the prompt goes above
  the newer text, with a blank line between, and its attachments go first.
- `send` reflects the state: send, empty, steer or queue (running with a draft), stop or
  stopping, or update while a queued message is edited (`app.composer.queue`).

Verify: UI script: focus `composer`, type `foo`, Enter; `t list` shows a thread
titled `foo` with a run.

Coverage:

- `tests/ui.rs::send` (in a thread; the hero path, which creates a thread, has
  none)
- `tests/ui.rs::attach` (a newline and an attachment)
- `crates/mikage-ui/src/state/tests.rs::submit` (offline and over-long paths,
  declining a pending approval, attachments without text)
- `crates/mikage-protocol/src/prompt_text.rs::title`
- `crates/mikage-provider-acp/src/acp_session.rs::blocks` (blank text is not
  sent to the agent)
- `crates/mikage-ui/src/state/tests.rs::unsent` (a rejected prompt comes back, above
  newer text)
- `crates/mikage-ui/src/view/tests.rs::send_key` (both send keys, idle and
  running)
- `crates/mikage-ui/src/component/send_state.rs::new`
- `crates/mikage-ui/src/view/tests.rs::palette` (`Create` fills the composer)

**`app.composer.queue`** Queue or steer while a run is running.

Behaviour:

- While the selected thread runs, `send` is labelled `Steer message` or
  `Queue message` by `Follow-up behavior` (`app.settings`, Steer by default),
  and its tooltip reads `Steer ↩ · Queue ⌘↩` (`Steer ⌘↩ · Queue ⇧⌘↩` when the
  send shortcut is ⌘Enter; reversed when the setting is Queue). The send key,
  or `send`, does what the setting says; the alternate key in `composer` does
  the opposite for that message. Steering sends with mode `steer`
  (`run.steer`), queueing with `queue` (`run.queue`). Either clears the composer.
- A steer goes into the transcript at once (`app.transcript`). While the queue
  is paused, one the agent has not read is listed with the queued runs.
- The thread's queued runs are listed above the composer in the order they
  will run (`run.queue`; `queued`). The list starts with `queued-count`,
  `3 queued`, and shows the first 3 rows; with more, `queued-more` reads
  `Show more` and shows them all (scrolling past 8), then `Show fewer`. A row
  (`queued-RUN`) is a hollow ring, `New session` for a fresh run, and the
  prompt's first line, or its attachments' names when it has no text.
  `queued-RUN/remove` cancels that run (`run.cancel`).
- `queued-RUN/now`, `Send now`, sends that message at once (`steer-run`,
  `run.steer`): into the running turn (`Send into the current turn`), where
  it moves to the transcript like any steer, or, with the queue paused, as the
  next turn (`Start a turn with this message`). A fresh run and a steer have
  no `Send now`.
- With two or more queued, hovering a row shows `queued-RUN/up` and
  `queued-RUN/down` (`Move up`, `Move down`), which swap it with its
  neighbour (`move-run`, `run.move`); the one that cannot move is disabled.
  The row being edited has neither these nor `Send now`.
- `queued-RUN/edit`, or ⌥↑ in `composer` for the last one listed, loads that
  run's prompt and attachments into the composer. The card starts with `editing`,
  `Editing in the composer` and `editing-cancel`, and `send` is a check labelled
  `Update queued message`. Either send key or `send` updates the run in place
  (`run.edit`); like a new message, it needs text or an attachment. Updating, `editing-cancel` and Escape bring back what the
  composer held before. ⌥↑ does nothing more while editing, and moves the caret
  when nothing is queued.
- If the run starts or is removed during the edit, editing ends and the text goes
  into the thread's draft, above what it held, with a blank line between. An
  update the server rejects reads `Message not sent: REASON` and goes back to
  editing, or into the draft if the run is no longer queued. An edit is not kept
  across a relaunch.
- When the queue is paused (`run.resume`), the list starts with `paused` in
  place of `queued-count`: `Paused · N queued` and `resume`, which resumes
  it. Sending a prompt also resumes it.
- The browser demo queues the same way: a queued run starts when the one
  before it ends, and a stop pauses the queue.

Verify: `--scene queued`, `--scene queued-many`, `--scene paused`; or UI
script: send `wait`, type `foo`, Enter, read `queued`, press ⌥↑, type `bar`,
Enter; `t show` lists the run as `foobar`. Tap `queued-RUN/remove`; `t show`
lists it `[Cancelled]`. Queue `foo` and `bar`, tap `queued-RUN/up` on `bar`,
then `queued-RUN/now` on `foo`: `t show` lists `wait` cancelled, then `foo`,
then `bar`.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::submit`
- `crates/mikage-ui/src/view/tests.rs::queue` (`remove`, `resume`, `now`, `up` and
  `down`)
- `crates/mikage-ui/src/view/tests.rs::queue_folds` (the count, `Show more`)
- `crates/mikage-ui/src/view/tests.rs::edit_queued` (⌥↑, the pencil, cancel, update, a
  rejected update, and a run removed during the edit)
- `crates/mikage-ui/src/demo/stage/tests.rs::script` (the browser demo edits, moves
  and sends now a queued run)
- `crates/mikage-ui/src/view/tests.rs::send_key` (steer and queue with each send
  key and setting)
- `crates/mikage-ui/src/view/tests.rs::steer` (a steer is in the transcript, or in the
  list while paused)

**`app.composer.fresh`** Start a fresh session with the next message.

Behaviour:

- Choosing `/clear` in the slash menu (`app.composer.slash`), or sending
  exactly `/clear` in any case, sends nothing. It empties the text and shows
  `fresh` above it: `Your next message starts a fresh session`, `The agent won't
  see earlier messages in this thread.` and `fresh-keep` (`Keep the current
  session`), which puts it back. Escape does the same when there is nothing to
  send, before it stops a run (`app.stop`).
- Attachments and review comments (`app.review-comment`) stay in the composer
  and go with the fresh message, which needs no text when it has either. A fresh
  start alone is nothing to send.
- The next message is sent with mode `fresh` (`run.fresh`). While a run is
  running it queues whatever `Follow-up behavior` says, and `send` offers only
  `Queue`.
- It is part of the draft, so it survives switching threads and quitting
  (`app.composer.draft`), comes back when the server rejects the message, and
  comes back with a fresh message that is edited from here (`app.rewind`).
- In a thread with no messages, while a text question waits for an answer and
  while a queued message is edited (`app.composer.queue`), there is no `/clear`
  of ours, and typing it sends it as text.

Verify: `--scene fresh`; or UI script: in a thread with a message, type
`/clear`, Enter, `echo`, Enter; the transcript shows `New session` above
`echo`.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::submit` (typed `/Clear`, which keeps an
  attachment and a comment; queued, not steered)
- `crates/mikage-ui/src/state/tests.rs::completions` (chosen from the menu)
- `crates/mikage-ui/src/state/tests.rs::persist_drafts`
- `crates/mikage-ui/src/state/tests.rs::unsent`
- `crates/mikage-ui/src/view/tests.rs::escape`

**`app.composer.draft`** Keep each thread's unsent prompt.

Behaviour: each thread, the hero, the `automations` page and each question
answered in the Inbox keep their own text and attachments, and the composer
shows the ones for what is selected. A draft of whitespace with no attachments,
review comments, open comment box or fresh start is dropped when the selection
changes. When a question expires or is answered
elsewhere, an answer typed in the Inbox moves to its thread's draft.

Drafts survive quitting: the app writes every thread's draft and the hero's,
text, attachment paths, review comments (`app.review-comment`) and a fresh
start (`app.composer.fresh`), to `drafts.json` in the data directory
(`MIKAGE_DATA`), 300 ms after the last change, on every selection change and
on quit, and restores them at launch (the caret goes to the end). Once the app
has caught up with the server, drafts of threads that no longer exist are
dropped. A file that cannot be read or does not parse shows ``failed to parse
drafts `PATH`; drafts will not be saved`` (`failed to read` when it cannot be
read) and is left exactly as it is until a launch that loads it, like
`settings.json` (`app.settings`). Scenes, the web demo and
`MIKAGE_DEMO=1` keep drafts in memory.

Verify: UI script: type `foo` in one thread, click another thread's row, type
`bar`, click back; read `composer` (`foo`). Quit and relaunch; select the
other thread and read `composer` (`bar`).

Coverage:

- `crates/mikage-ui/src/state/tests.rs::drafts`
- `crates/mikage-ui/src/state/tests.rs::question` (an answer in the Inbox)
- `crates/mikage-ui/src/state/tests.rs::persist_drafts` (debounce, flush on select
  and quit, restore, dropping a missing thread's draft, a broken file)
- `tests/ui.rs::draft` (a thread's draft survives a relaunch)

**`app.composer.recall`** Bring back an earlier prompt.

Behaviour: with the composer focused and empty, Up fills it with the last
prompt a person sent in the selected thread, with the caret at the end, and Up
again with the one before it; at the oldest it stays. Down walks forward, and
past the newest it empties the composer. Prompts from agents, tasks and
automations, prompts of rewound runs and prompts without text are skipped; a fork recalls the
prompts it inherited. Attachments are not recalled. Once the recalled text is
edited it is a draft like any other, and Up and Down move the caret again. A
composer that already holds text, the hero and an open completion menu keep
the arrows.

Verify: UI script: tap `composer`, press Up, read `composer` (the thread's
last prompt); press Down, read `composer` (empty).

Coverage:

- `crates/mikage-ui/src/view/tests.rs::recall`

**`app.composer.suggestion`** Send the message mikage expects next.

Behaviour:

- After a turn, the suggested message (`run.suggestion`) takes the place of the
  composer's placeholder.
- Tab or Right in the focused composer makes it the composer's text with the
  caret at the end. It is then a draft like any other; nothing is sent until the
  user sends it.
- Escape dismisses it for that run on this device, until the app quits. Escape
  still closes what is open over the page, ends an edit and drops a fresh start
  first; with a suggestion showing there is no run to stop.
- It shows only in a thread whose composer is empty (no text,
  attachments or comments), with no fresh start armed (`app.composer.fresh`),
  no approval or question waiting, no queued message being edited and the
  server connected. Emptying the composer shows it again; sending any message
  ends it at once.
- Typing replaces it, and Up and Down recall prompts as before
  (`app.composer.recall`, `app.composer.type`).

Verify: `--scene suggestion`; or UI script on the demo: tap `composer`, type
`foo?`, Enter, wait for the turn, press Tab, read `composer` (`What happens when
the app reconnects?`).

Coverage:

- `crates/mikage-ui/src/view/tests.rs::suggestion`

**`app.composer.type`** Type or paste from anywhere into the composer.

Behaviour: when a thread or the new-thread hero is showing, no text field has
focus and nothing is open over the page (a dialog, the palette, Settings or
Usage, a menu, the model picker, the commit form, the sidebar sheet or a
maximized inspector), a printable key is inserted at the composer's caret and
the composer takes focus, so the rest of the word follows it. A paste does the
same with the clipboard's text, or attaches what it holds
(`app.composer.attach`). Shift is allowed; keys with ⌘, ⌥ or Control are not
redirected, and neither is a space or other blank text. Keys that already mean
something keep their meaning: j, k and o in the Inbox, T, D and F while the
inspector shows `Open a surface`, the approval keys, and everything typed or
pasted into a focused terminal.

Verify: UI script: tap the thread's header, type `foo`, read `composer`
(`foo`).

Coverage:

- `crates/mikage-ui/src/view/tests.rs::type_to_focus` (a key, a paste, and the
  Inbox keeping its keys)

**`app.composer.attach`** Attach files to a prompt.

Behaviour: `attach` (a paperclip at the bottom left of the card) opens the
system's file picker, which allows several files; files dropped on the card
(`composer-card`, whose ring turns `focus` while they are over it) are
attached the same way. Each chosen image (`.png`, `.jpg`, `.jpeg`, `.gif`,
`.webp`) or video (`.mov`, `.mp4`, `.m4v`) is shown above the text as a
thumbnail (`attachment-N`, in `thumbnails`) whose remove button
`attachment-N/remove` appears on hover; a video's thumbnail is its first frame
under a play mark, with its length once that is known. Clicking a thumbnail
opens the viewer on it, and Left and Right step through the draft's images and
videos (`app.transcript`). Every other file, and an image or video that cannot
be decoded, is listed (`attachment-N`: icon, name, directory, and a remove
button `attachment-N/remove`); a file already attached is not added twice.
Sending passes them as `send` attachments (`run.send`), and the user's message
shows images and videos as thumbnails and other files as chips
(`run-ID/attachments`). Attachments are paths on this machine,
read by the server when the turn starts. A picker that cannot open shows its
error in the banner. The browser demo has no file picker, so it shows no
`attach` button and takes no drops.

Each file is checked against the attachment limits (`run.send`) as it is
attached, counting what the draft already holds. One that is refused is left
out and the banner says why, as in `'NAME' exceeds the 10 MB attachment
limit.`; a file that cannot be read counts as empty.

A large image is attached as a smaller copy, `attachments/ID/NAME` in the data
directory. A PNG or JPEG whose longest edge is over 2000 px is scaled to
2000 px and encoded as it was, a JPEG at quality 92. An image that is then
still over 10 MiB, of any type, becomes a JPEG on white (`NAME` ending in
`.jpg`), at quality 92, 85, 78 and 68, then at 75% and at 55% of that size,
until it fits; one that never fits is attached as it is, and refused. An image
over 50 MiB, or one that cannot be decoded, is not scaled, and an image whose
copy the draft already holds is not added twice. Only the app scales
images: the server and the CLI apply the limits to the files they are given.

Pasting into the composer, focused or not (`app.composer.type`), or into a side
chat's (`app.side-chat`), attaches:

- Copied files, like dropped ones, unless the clipboard also holds text other
  than their names.
- An image, as `attachments/ID/pasted-image.png` in the data directory, with a
  new `ID` for each paste, unless the clipboard also holds text. Text that
  comes with HTML holding only an image, as when an image is copied in a
  browser, does not count. A large one is scaled down first, like a chosen
  file.
- 32 KiB or more of text, as `attachments/ID/pasted-text.txt`. For 8 s, or
  until dismissed, the banner reads `Large paste attached as pasted-text.txt ·
  SIZE · Use ⌘⇧V to keep a large paste inline.`

Any other text is inserted, and ⌘⇧V inserts text whatever its size. A file that
cannot be written shows its error in the banner and attaches nothing. An answer
to a question carries no attachments, so there, and in the browser demo, only
text is pasted, and always inserted.

When the app has first caught up with the server after its launch, it deletes
the directories under `attachments` that are at least a day old and that no run
in the log and no draft, in memory or in `drafts.json`, uses. It deletes
nothing while another app has the same data directory open, when the drafts
cannot be read, or while the banner shows an error.

Verify: `--scene attachments`, `--scene video --settle` (an image and a video
in the draft and in a message; `--settle` waits for thumbnails to decode); or UI script: tap `attach`, answer the dialog
with `{"type": "file-dialog", "paths": [PATH]}`, type, Enter; `t show` lists
`+ PATH`. For a paste: tap `composer`, `{"type": "paste", "png": PATH}` or
`{"type": "paste", "text": TEXT}`, Enter.

Coverage:

- `tests/ui.rs::attach` (a picked and a dropped file, and Shift+Enter for a
  newline)
- `crates/mikage-ui/src/state/tests.rs::attach` (picker errors, a refused file, and
  a wide image attached as a smaller copy)
- `crates/mikage-ui/src/shrunk.rs::new` (which images are scaled, to what, and
  the steps down to a limit)
- `crates/mikage-ui/src/state/tests.rs::paste` (a paste at and just under 32 KiB, a
  second one, ⌘⇧V, and an image, small and wide, in a draft and in an answer,
  with the composer focused and not)
- `crates/mikage-ui/src/state/tests.rs::paste_editing` (an image pasted into a queued
  message being edited, saved without text)
- `crates/mikage-ui/src/state/tests.rs::paste_unwritable`
- `crates/mikage-ui/src/pasted.rs::new` (what wins on a clipboard that holds
  several forms)
- `crates/mikage-ui/src/state/tests.rs::sweep` (what runs and drafts use is kept)
- `crates/mikage-ui/src/attachments.rs::sweep` (recent directories, another
  app, unreadable drafts)
- `crates/mikage-ui/src/state/tests.rs::native_file_dialogs` (the native picker is
  built in)
- `crates/mikage-ui/src/state/tests.rs::drafts`

**`app.composer.branch`** Pick the base for a new thread.

Behaviour: on the hero, `branch`, under the composer, shows the current branch
and opens a menu of up to 40 branches from `project.branches`; choosing one sets the base for the next
thread in that project. The choice is cleared when the selection changes. The
chip is hidden for `Current checkout` (`app.composer.placement`).

On a detached HEAD the chip reads `HEAD` and still lists the branches. The
chip is hidden until the branches are listed. When they cannot be, it reads
`List branches again` and asks again on click; the banner gives the reason
only when that click is refused, not when the app listed them by itself (on
opening the hero, and each time the window gets the focus). A click while the
server is away leaves the chip as it is.

Verify: UI script: click `branch`, click a branch row, submit; `t list --json`
shows `base` at that branch's commit.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::branch` (the label, `HEAD` when detached)
- `crates/mikage-ui/src/view/tests.rs::branch_stays_with_project`
- `crates/mikage-ui/src/view/tests.rs::branches_listed_again` (a refusal on
  opening, on focus and after a click, and a click while offline)

**`app.composer.placement`** Choose where a new thread works.

Behaviour: on a project's hero, `placement`, under the composer, opens
`placement-menu` with `placement-worktree` (`New worktree`, `A separate copy on
its own branch`) and `placement-checkout` (`Current checkout`, `Your own files in
PATH, on BRANCH`, or `not on a branch` on a detached HEAD). It starts at `New
worktree` every time: the choice is cleared when the selection changes and is not
a setting. The branch is read again when the window gets the focus. `No project`
has no chip. Once the thread exists its place is fixed and `details-worktree`
shows it (`app.details`).

Verify: `--scene placement`; UI script: tap `placement`, `placement-checkout`,
type a prompt and press Enter; the new thread's details read `Current checkout`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::placement`

**`app.composer.permissions`** Choose how much the agent may do unasked.

Behaviour:

- `permissions` shows the harness's `mode` option (`harness.config`) under
  one of four names, by the mode's rank (`task.delegate`): `Supervised`
  (`default`, `manual`, `read-only`), `Auto-accept edits` (`acceptEdits`,
  `workspace-write`), `Auto` (`agent`, `auto`) and `Full access`
  (`agent-full-access`, `build`, `bypassPermissions`). Any other mode, such
  as `plan`, shows the harness's own name for it. Without a `mode` option
  there is no button.
- In a thread it sits in the composer footer, beside the model; on the hero
  it sits under the composer (`app.hero`).
- It opens `permissions-menu`: `Permissions`, one segment per name
  (`permission-supervised`, `permission-auto-accept-edits`,
  `permission-auto`, `permission-full-access`), and the chosen one's
  description. A segment picks the first of the harness's modes with that
  rank, like a choice in the picker (`app.picker`); a segment the harness
  has no mode for is dimmed and does nothing. Escape or `permissions-scrim`
  closes it.
- In a settled thread the button is dimmed like the model chip (`app.picker`).

Verify: `--scene permissions`; or UI script: in a thread, tap `permissions`,
then `permission-full-access`; `t list --json` shows `config` with `mode`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::permissions`
- `crates/mikage-ui/src/component/permission.rs::of`
- `crates/mikage-ui/src/component/permission.rs::value`

**`app.composer.context`** Show how full the context window is.

Behaviour:

- In a thread whose agent has reported its context window (`run.usage`),
  `context` is a ring between the model and permission buttons, filled
  clockwise from the top by the share used, up to a full circle. It is
  yellow from 80% and red from 90%. Its label reads `Context: 82% used, 164K
  of 200K tokens`.
- Resting the pointer on it for half a second, or focusing it from the
  keyboard, opens `context-card` above it: the percentage and a bar, the
  tokens used, left and in the window, the last reported turn's input (cache
  writes included), cached and output tokens, and what the thread has cost.
  What the agent did not report is left out. From 80%, when the agent offers
  a `compact` command, it adds `Send /compact to free up space.`
- The card closes when the pointer or focus leaves, or another thread is
  selected. It takes no clicks, and pressing the ring does nothing: the
  composer keeps focus.
- After a compaction the ring shows the smaller usage the agent reports, once
  the turn ends (`run.compaction`).
- There is no ring on the hero, for an agent that reports no window (Pi),
  in a fork before its first turn ends, or after a rewind until the next
  report (`thread.rewind`).
- In a narrow composer the model's label gives way first, then the
  permission's, then the ring. The icons and `send` always stay: beside a
  panel in the narrowest window the composer also moves closer to the edges.

Verify: `--scene demo` (34%) or `--scene slash` (82%, with `/compact`); UI
script: move to `context` and read `context-card` from the tree.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::context`
- `crates/mikage-ui/src/view/tests.rs::composer_toolbar` (what gives way beside
  a panel, and Stop pressed there)
- `crates/mikage-protocol/src/state/tests.rs::usage` (cleared by a rewind)

**`app.composer.slash`** Complete commands and files.

Behaviour:

- Typing `/` at the start of the composer lists the session's slash commands
  matching the text up to the first space (`slash-menu`, rows `slash-N`); with
  none, `No matching command.` mikage's own commands come first, for every
  harness and before a session exists. They are one table (`Builtin`) that the
  menu, the reading of a sent message and the list in
  `docs/reference/shortcuts.md` share:

  | Command | Detail | Offered | An agent's command of that name |
  | --- | --- | --- | --- |
  | `/model [NAME]` | `Switch response model for this thread` | In a thread's composer and the new-thread one | Listed after ours |
  | `/side [QUESTION]` | `Ask a side question in a new side chat` | In a thread with messages, but not in a side chat's pane | Hidden while ours is offered |
  | `/btw [QUESTION]` | `Same as /side` | As `/side` | Hidden while ours is offered |
  | `/fork` | `Fork from the last response` | In a thread with a finished run | Always hidden |
  | `/clear` | `Start a fresh session; earlier messages stay visible` | In a thread with messages | Hidden while ours is offered |

  None is offered while a text question waits for an answer or a queued
  message is edited (`app.composer.queue`). A command that is not offered is
  not ours: its text is sent as typed.
- A sent message is one of these commands when it starts with the name, in any
  case; `/fork` and `/clear` must be the whole message. `/side` and `/btw`
  start a side chat (`app.side-chat`), `/clear` arms a fresh session
  (`app.composer.fresh`), and `/fork` forks from the last response
  (`app.fork`) and empties the text once the request is sent, leaving
  attachments and review comments in the composer.
- `/model` empties the text and opens the model picker (`app.picker`) with
  `model-search` focused. `/model NAME` chooses the model whose name or id is
  NAME, or else the only model the picker's search finds for NAME, as choosing
  it in the picker does; when none or several match, the picker opens on that
  search. When the agent publishes its own `/model`, the menu lists both, ours
  first, and a `/model` that is sent as a message goes to the agent: only
  choosing our row opens the picker. In a settled thread it changes nothing,
  keeps the text and gives the reason in the banner (`app.picker`).
- Typing `@` starts a file mention: the app fetches `project.files` for the
  thread (or project) once per mention, so files added since the last one
  are listed, and lists up to 50 matches, showing `Searching
  workspace files...` until they arrive and `No matching files.` when none
  match. A failed fetch, such as in a settled thread whose worktree is gone,
  reads `Could not list files.` and shows its error in the banner.
- Up and Down move, Enter or Tab insert `/NAME` or `@PATH` followed by a space
  (or act on `/model`, `/fork` and `/clear`, which take the text away), Escape
  dismisses the menu for the current text. Clicking a row does the same.
  After an insert the composer keeps focus, so typing goes on.

Verify: `--scene slash`; or UI script: type `@`, wait, Tab; read `composer`;
type `/model`, Enter; `model-menu` is shown.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::completions` (a new mention fetches again;
  mikage's own commands first, one `/clear` and one `/fork`, the agent's
  `/model` after ours)
- `crates/mikage-ui/src/view/tests.rs::slash` (typing goes on after Enter or Tab)
- `crates/mikage-ui/src/view/tests.rs::builtins` (`/model` from the menu, with a
  name that one model and that several match, `/fork`, and a `/model` the
  agent owns)
- `crates/mikage-ui/src/builtin.rs::documented` (the documentation lists the
  table)
- `crates/mikage-ui/src/view/tests.rs::slash_files_refused`

**`app.composer.strip`** Show harness problems.

Behaviour:

- A working run shows nothing here: its status is in the transcript
  (`app.transcript`), and the placeholder stays the same. A waiting approval
  or question shows nothing here either: the card or the question panel says
  so.
- `notice` shows, from the harness probe and with the harness's label,
  `Sign in to NAME` (`unauthenticated`), `NAME is not installed`
  (`missing`), `NAME is unavailable` (`error`), `NAME needs attention`
  (`warning`) or `NAME is turned off` (`disabled`), with the probe's message
  or the first sign-in method beside it, or, for a `ready` or `checking`
  harness whose version is `broken` or `unsupported`, `NAME VERSION is known
  to be broken` or `NAME VERSION is unsupported`; nothing otherwise. Its
  `notice-refresh` probes the harness again (`harness.probe`) and
  `notice-setup` (`Open provider setup`) opens Settings on Providers
  (`app.settings.providers`); a signed-out harness with an `agent` method also
  gets `notice-sign-in` (`harness.sign-in`). Worktree setup is shown in the
  transcript (`app.transcript.setup`).
- `neighbor` reads `TITLE is working in this checkout too` when another thread
  has a queued or running run in the project's checkout this thread works in, or
  the hero has chosen, and `TITLE has queued messages for this checkout` when
  its queue is paused, such as at a usage limit (`run.limit`); `neighbor-open` selects it. A delegated task and its
  parent do not name each other.
- `fresh` shows below either (`app.composer.fresh`).

Verify: `--scene signed-out`; UI script against a
fake harness that is not signed in.

Coverage:

- `crates/mikage-ui/src/component/composer.rs::unavailable`
- `crates/mikage-ui/src/view/tests.rs::shared_checkout`

**`app.stop`** Stop a run.

Behaviour:

- Escape (when the picker is closed, the composer has nothing to send and is
  not set to start a fresh session, and neither `path` nor a review comment is
  focused), `stop` and the stop state of `send` send `stop` for the
  thread's running run, which cancels it and pauses the runs queued behind it
  (`run.cancel`, `run.resume`). The button and the run's `run-ID/working`
  header show `Stopping…` for up to 10 seconds or until the run ends; a
  failed stop clears it.
- If the run is still running 10 seconds after the stop, `run-ID/working`
  reads `Not responding to stop` and offers `force-stop` (`Force stop`), which ends the
  run's session (`harness.session-end`): the run fails with `session ended`
  and the queue stays paused. Stop can be pressed again meanwhile.

Verify: UI script: send `wait`, press Escape; `t show` ends with `[Cancelled]`.
Send `stuck`, press Escape, wait 10 seconds, tap `force-stop`; `t show` ends
with `[failed: session ended]`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::escape`
- `crates/mikage-ui/src/view/tests.rs::queue` (`force-stop` ends the session)
- `crates/mikage-ui/src/state/tests.rs::stopping`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::force_stop`

**`app.picker`** Choose harness, model, reasoning and mode.

Behaviour:

- `model-picker`, or `/model` in the composer (`app.composer.slash`), opens
  `model-menu` above the chip, never below it: with no
  room above, it stays above and slides down inside the window. `/model` in a
  side chat (`app.side-chat`) opens it above the pane's composer, narrow enough
  for the pane, with the reasoning levels under the models and no
  `picker-manage`. A window under 570 points wide (a phone, a small window with
  large text) also puts the levels under the models, and keeps this menu
  shorter than itself. It has a rail
  (`rail-favorites`, then `rail-NAME` per harness, then `picker-add-provider`),
  a search field (`model-search`), models (`model-NAME-VALUE`), reasoning
  levels (`level-VALUE`), other settings (`setting-ID`) and a footer with the
  speed control (`speed-VALUE`, for a `speed` option), `picker-manage`
  (`Manage providers…`) and the mode control (`picker-mode`). Options come
  from the thread's latest session, the harness's latest session anywhere, or
  else the harness's probe (`harness.probe`), so every ready harness lists its
  models before its first session.
- The rail lists ready harnesses first, then, after a divider, harnesses that
  are not usable (not signed in, needing attention, failed, or on their first
  check): dimmed, with a status dot and the probe's status line as the tip.
  Choosing one shows `picker-setup` instead of models: its status line and
  message and the one action that helps (its sign-in methods, `picker-recheck`,
  or `picker-providers`); the models appear once it is ready. Disabled and
  missing harnesses are hidden unless they are the thread's or the hero's
  harness. The Settings → Threads default harness menu and the automation form
  list harnesses the same way, adding the status to unusable ones.
  `picker-add-provider` opens the Add provider dialog
  (`app.settings.providers`) and `picker-manage` Settings → Providers.
- A model row's star (`star-NAME-VALUE`, shown on hover, on the highlighted row
  and always on a favourite) adds or removes a favourite, saved as
  `harness.NAME.favorites` (`configure-settings`, `settings.configure`) so
  every app shares it. Stars pressed before the server has answered add up.
  Favourites sort first in their harness; `rail-favorites` lists every
  harness's favourites, or `No favorites yet`. Models in
  `harness.NAME.hidden` are left out (`app.settings.providers`).
- A harness lists its first four models, its favourites and the chosen model;
  `picker-more` (`Show more` / `Show less`) shows the rest. Searching lists
  every match.
- The reasoning column, other settings and mode control follow the browsed
  rail: another harness's rail shows that harness's options with nothing
  chosen yet, and choosing one there switches to that harness like choosing
  its model.
- Choosing a model in another harness switches the harness and clears earlier
  choices. In a thread whose harness is locked, other rails are disabled with
  the tip `Start a new thread to switch harnesses`.
- In a settled thread `model-picker` and `permissions` are dimmed and do
  nothing, with the tip `This thread is settled. Un-settle it to change its
  model, effort or permissions.` A picker that is open when the thread is
  settled closes. A message still reopens the thread (`run.send`), with the
  choices it had, and brings both back.
- In a thread, choices send `configure` (`harness.config`). On the hero the
  harness starts as the project's default harness with its saved defaults
  (`settings.configure`); choices are kept and applied to every thread the
  hero starts with their harness until the app quits or a default is saved. In
  a project whose default is another harness, they do not apply.
- On the hero, when the chosen harness or a choice differs from the saved
  defaults for all projects, the footer shows a quiet `picker-default` (`Set
  as default`). It saves the harness and choices for all projects
  (`configure-settings`) and clears the hero's own choices.
- Up, Down and Enter choose from the filtered list; Escape or `picker-scrim`
  closes it.

Verify: `--scene picker`, `--scene picker-setup` (an unusable harness), `--scene defaults` (Set as default); UI script clicking `model-picker` then a `model-...`
row; `t list --json` shows `config`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::picker` (Set as default, favourites, two
  stars before the first lands, a refused star, Show more, speed)
- `crates/mikage-ui/src/view/tests.rs::picker_fits` (inside a narrow and a short
  window, with the sign-in instruction in full)
- `crates/mikage-ui/src/view/tests.rs::settled_choices` (dimmed in a settled
  thread, `/model` there, a message still goes out, back once it reopens)
- `crates/mikage-ui/src/state/tests.rs::listed` (ready first, hidden harnesses)
- `crates/mikage-ui/src/state/tests.rs::persist` (favourites persist)
- `crates/mikage-ui/src/state/tests.rs::catalog`
- `crates/mikage-ui/src/state/tests.rs::options`
- `crates/mikage-ui/src/component/picker.rs::shorten`

**`app.approval`** Answer approvals in the app.

Behaviour:

- The pending approval of a running run shows in the transcript, after the
  run's items, as the card `approval-ID`: a title by tool kind (`Command
  approval`, `File change approval`, `File read approval`, else the agent's
  title), `N of M` when several are waiting, the command or the paths in a
  well, `This command requires approval` for commands, and the buttons
  `approval-ID-decline` (`Decline`: the reject-once option, else
  `declined`) and `approval-ID-OPTION` (`Approve`, the allow-once option).
  `approval-ID-more` opens `Cancel` (`declined`), `Always allow this
  session` (the allow-always option) and the remaining options by name.
- Enter approves (when nothing is focused or the card is), ⌘Enter allows
  always, ⌘Backspace declines; these do nothing while typing in a field, or
  when the approval has no option of that kind, or while a dialog, menu,
  Settings, Usage, the palette or the sidebar sheet is open. Shift+Enter is not
  handled. While a dialog is open only Escape is handled, and it closes that
  dialog, not what is under it. A dialog closes by itself when what it asks
  about is gone.
- A settled approval leaves a receipt, `approval-ID/asked`, among the steps of
  its run, after the items the run had when it asked: `Allowed once`, `Always
  allowed`, `Declined`, `Always declined` or `Expired`, then ` · ` and the
  command, or the agent's title for anything but a command. A question shows
  its text and the answer, or `Declined` or `Expired` like the rest. The row
  opens to `approval-ID/asked/prompt`: the whole request, with the paths its
  title leaves out, or the question with its options and typed answer. Steps
  that are only receipts and thoughts show without a `run-ID/group-N` row, and
  receipts do not count in its sentence.
- The composer stays; sending text declines the thread's approvals and queues
  the text (`app.composer.submit`). Questions dock above the composer
  instead (`approval.question`).
- ⇧⌘A and `Go to what needs you` select the next thread that needs you, in the
  Inbox's order and starting over after the last. With only the open thread
  waiting, or none, they do nothing.

Verify: `--scene approval`; `--scene receipts` (each answer, one open); UI
script against a fake agent that asks permission: press Enter, then `t show`
shows the run continuing and the tree shows `approval-ID/asked`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::approve`
- `crates/mikage-ui/src/view/tests.rs::layers` (keys under dialogs, menus and pages)
- `crates/mikage-ui/src/view/tests.rs::nav` (⇧⌘A)
- `crates/mikage-ui/src/state/tests.rs::attend` (each waiting thread in turn)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::session` (the run the
  card sits under)
- `crates/mikage-ui/src/component/part.rs::split` (where receipts sit)
- `crates/mikage-ui/src/component/receipt.rs::new`
- `crates/mikage-ui/src/state/tests.rs::question`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::send_declines_approvals`

**`app.palette`** Search commands, projects, threads and messages.

Behaviour:

- ⌘K (or `search` in the sidebar title bar) opens `palette` with `palette-input` (`Search commands,
  projects, and threads...`), grouped under `palette-group-Actions`,
  `palette-group-Settings` (only while searching), `palette-group-Projects`,
  `palette-group-Threads` and `palette-group-In messages`; rows are `palette-N`
  and `palette-footer` shows key hints. Threads that need you sort first.
- `palette` sits 576 wide with its top at 25% of the window (no lower than 90%
  of the window less 420, no higher than 10%) and is at most 420 tall; rows
  that do not fit scroll with the choice.
- Actions are listed only when available: `New thread in PROJECT` (⌘N, also
  ⇧⌘N), `New thread in...`, `New thread without a project` (⌥⌘N), `Go to what needs you` (⇧⌘A), `Retry failed run` (⌘R), `Cancel worktree setup`
  (`app.transcript.setup`), `Find in
  thread` (⌘F, `app.find`), `Go to file` (⌘P, `app.file`), `Previous turn` and `Next turn` (`app.minimap`),
  `Fork from last response` (`app.fork`), `Copy thread`
  (⇧⌘C, with the title beside it), `Copy link` (`app.links`), `Pin thread` or `Unpin thread` (⇧⌘P),
  `Settle thread` or `Un-settle thread` (⇧⌘S), `Snooze thread`, `Wake thread`, `Mark unread` (`app.unread`), `Archive thread`
  or `Unarchive thread`, `Delete thread` (`app.sidebar.triage`), `Copy other`, `Open in EDITOR` (the editor chosen in
  settings), `Add project` (⌘O), `Open inbox` (⌘I), `Open scheduled tasks`, `Open
  usage` (⌘U), `Open settings` (⌘,), `Open documentation`, `Open keyboard
  shortcuts`, `Check for updates` (`app.settings.about`), `Change appearance` (⌥⇧⌘A), `Change theme` (⌥⌘A), `Actual size`
  (⌘0), `Zoom in` (⌘=, also ⇧⌘=) and `Zoom out` (⌘-) (`app.zoom`), `Toggle thread
  details` (dimmed, with the reason beside it, while details have no room,
  `app.details`), `Toggle diff panel` (⌘D), `Toggle sidebar` (⌘B) and `Ungroup
  sidebar threads` or `Group sidebar threads by project`.
- The keycaps beside an action are its shortcut in the keymap
  (`app.keybindings`); the ones above are the defaults.
- `New thread in...`, `Go to file`, `Copy other`, `Add project`, `Change appearance` and `Change theme` end in a chevron and
  open a page in the palette: the placeholder becomes `Search...` (`Search files...` for `Go to file`),
  `palette-back` replaces the search icon and the footer reads `Backspace Back`
  and `Esc Back`. `New thread in...` lists `Projects`: the current project
  (`Current · ROOT`), `No project` (⌥⌘N, `project.scratch`), then the other
  projects with their roots; choosing one opens its hero (`app.hero`).
  `Copy other` offers `Thread ID`, `Branch` and `Path` (the worktree);
  `Add project` lists `Sources`, each with a line of description: `New
  project`, `Open folder…` and `Clone from URL` (`app.project.open`);
  `Change appearance` offers `System`, `Light` and `Dark`, marking the
  `Current` one. Backspace on an empty query, Escape or
  `palette-back` return to the actions; ⌥⇧⌘A opens the appearance page directly.
- `Change theme` lists every theme (`app.settings`) with two swatches, its canvas
  and accent, marking the `Current` one, and ⌥⌘A opens it directly. While light and
  dark mode share a theme it is one list, and choosing a theme sets it for every
  mode it supports. While they differ it has two groups, `For light mode` and `For
  dark mode`, each listing the themes that support its mode and setting only that
  mode.
- Settings rows (`Editor` in General, `Color scheme` in Appearance), found by
  their name, their pane or `Settings`, open the settings dialog at that pane.
- From 3 characters, `In messages` lists threads whose prompts or answers
  contain the query, matched as one phrase the way `app.find` matches. Settled
  threads are included; archived threads, thoughts and tool output are not. A
  thread already listed by its title or project is skipped, and a fork lists
  only its own messages. There is one row per thread and at most 10, with your
  messages before agents' and then the newest first. A row shows the thread's
  title, `You:` or `Agent:` with the text around the first match, every match
  in semibold, and the message's age. A scheduled task's prompt counts as
  yours, a prompt from another thread as an agent's. Messages that arrive after
  the first search are found once the palette is reopened.
- Choosing a message selects its thread and opens `find` with the query, at the
  first match in that message (`app.find`).
- When no command, setting, project or thread matches and a project is
  selected, the palette offers `New thread "QUERY"`, above any messages. It
  opens the project's hero with QUERY in the composer, above any draft already
  there. When no message matches either, it reads `Nothing called "QUERY".`
- Up, Down and Enter choose; Escape, ⌘K or `palette-scrim` close it.
- While the palette is open every other shortcut does nothing, as in the menu
  bar (`app.menu`).

Verify: `--scene palette`, `--scene palette-messages`, `--scene
palette-projects`, `--scene palette-themes`; UI script: ⌘K, type, Enter; ⌘K, type `copy other`, Enter;
⌘K, type a word from an answer, Down to its row, Enter.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::palette` (`New thread "QUERY"` keeps the
  draft)
- `crates/mikage-ui/src/view/tests.rs::focus` (the keyboard stays in it)
- `crates/mikage-ui/src/view/tests.rs::palette_messages`
- `crates/mikage-ui/src/view/tests.rs::palette_pages`
- `crates/mikage-ui/src/passage.rs::plain` (the quick check never hides a
  match)
- `crates/mikage-ui/src/passages.rs::search` (order, one row per thread)
- `crates/mikage-ui/src/snippet.rs::new`
- `crates/mikage-ui/src/action.rs::available`
- `crates/mikage-ui/src/action.rs::clip`
- `crates/mikage-ui/src/action.rs::name`

**`app.menu`** Reach every command from the menu bar.

Behaviour:

- The desktop app builds its menus from the action table: every action names
  its menu, or none, in `Action::menu`, and an item takes its label and
  availability from the row the palette uses and its shortcut from the keymap
  (`app.keybindings`). An item's id is its action's
  (`toggle-sidebar`, `find-in-thread`). The web build has no menu.
- `mikage`: `Check for updates` (`app.settings.about`), then `Settings…`
  (⌘,), under About; Rune supplies About, Services, Hide, Hide Others, Show
  All and Quit.
- `File`: `New thread in PROJECT` (⌘N), `New thread in...`, `New thread
  without a project` (⌥⌘N); `Add project` (⌘O); `Remove project`.
- `Edit` is Rune's: Undo (⌘Z), Redo (⇧⌘Z), Cut (⌘X), Copy (⌘C), Paste (⌘V)
  and Select All (⌘A) go as keys to whatever has focus, so they act on the
  composer, every text field and the terminal; then Start Dictation… and
  Emoji & Symbols (⌃⌘Space).
- `View`: `Toggle sidebar` (⌘B), `Scope sidebar to a project`, `Ungroup
  sidebar threads`; `Toggle thread details`, `Toggle diff panel` (⌘D),
  `Toggle terminal` (⌘J); `Search` (⌘K); `Go back` (⌘[), `Go forward` (⌘]),
  `Previous thread` (⇧⌘[), `Next thread` (⇧⌘]); `Go to what needs you` (⇧⌘A),
  `Open inbox` (⌘I), `Open scheduled tasks`, `Open usage` (⌘U); `Change
  appearance` (⌥⇧⌘A), `Change theme` (⌥⌘A); `Actual size` (⌘0), `Zoom in`
  (⌘=), `Zoom out` (⌘-) (`app.zoom`). mikage adds no full screen item:
  AppKit puts its own Enter Full Screen, and its tab bar items, in a menu
  titled View, and an item of mikage's would be a second one.
- `Thread`: what the palette offers for the open thread. `Retry failed run`
  (⌘R), `Fork from last response`; `Find in thread` (⌘F), `Previous turn`,
  `Next turn`; `Rename thread` (F2), `Pin thread` (⇧⌘P), `Settle thread`
  (⇧⌘S), `Snooze thread`,
  `Wake thread`, `Mark unread`; `Copy thread` (⇧⌘C), `Copy link`, `Copy other` (a submenu: `Thread ID`,
  `Branch`, `Path`), `Open in EDITOR`; `Archive thread`, `Delete thread`.
- `Window` is Rune's: Minimize (⌘M), Zoom, Close (⌘W) and Bring All to Front.
  Close goes to the app as a key first, so ⌘W closes the terminal tab while
  the terminal has focus (`app.terminal`) and the window otherwise. mikage
  adds no Close item of its own.
- `Help`: `Open documentation`, which opens the documentation in the browser,
  and `Open keyboard shortcuts`, which opens Settings at Keybindings.
- An action the palette would not offer, or dims, is a disabled item, without its
  shortcut. While Settings or Usage is open only the General items are
  enabled; while the palette, the image viewer or a dialog is open, none of
  mikage's are. The menus are set again whenever any of this changes.
- A shortcut runs its action once: the app's key handler sees the key first,
  and the menu item acts only when no handler took it.

Verify: UI script: tap a thread, `{"menu": "find-in-thread"}`, type `bar`;
`find` reads `bar` and `No matches`. A disabled item fails the script with
`menu item is disabled: ID`. The menu bar itself shows only in a visible app.

Coverage:

- `tests/ui.rs::menu` (the installed item runs its action, once a thread
  enables it)
- `crates/mikage-ui/src/menu_bar.rs::model` (every menu, and what Settings
  disables)
- `crates/mikage-ui/src/menu_bar.rs::shortcuts` (the key handler takes every
  shortcut the menus show; an item behind a dialog does nothing)

**`app.settings`** Change how the app looks, opens worktrees and sends prompts.

Behaviour:

- `settings` in the sidebar footer, ⌘, and the palette's Settings rows open
  `settings-dialog` over `settings-scrim`, 40 in from the top and bottom
  and at most 1280 wide, centred with at least 40 on each side: a nav
  (`settings-general`, `settings-appearance`, `settings-keybindings`,
  `settings-providers`, `settings-tools`, `settings-threads`, `settings-worktrees`,
  `settings-archive`, `settings-about`) beside `settings-header`
  (`Settings / PANE`) and `settings-close`. Escape, `settings-close` or the
  scrim close it; opening Usage replaces it. Settings, Usage, the palette and
  dialogs hold the keyboard while open, and closing one gives it back to the
  field that had it. A click inside one that misses its controls does nothing.
- General: `Open in` picks the editor (`editor-N`, one per installed editor)
  that thread details and the `Open in` action use. `Thread notifications`,
  under Notifications, is the menu `notifications` (`app.notify`). `Send shortcut`, under
  Composer, picks the key that sends a prompt: `send-key-0` (Enter; ⇧Enter
  is a newline, the default) or `send-key-1` (⌘Enter; Enter is a newline)
  (`app.composer.submit`). `Follow-up behavior`, beside it, picks
  `follow-up-0` (Steer, the default) or `follow-up-1` (Queue): what the send
  key does with a prompt while a run is running (`app.composer.queue`).
  `Group threads`, under Sidebar, picks
  `grouping-project` (By project, the default) or `grouping-flat` (None)
  (`app.sidebar`). `Keep awake while agents work`, under Maintenance, is the
  switch `agents.keep-awake`, which sends `configure-settings` for all projects
  (`server.keep-awake`). `Delete old logs`, below it, is the switch
  `delete-old` and, when on, the field `delete-old-days` (1 to 3650, 30 at
  first): `logs.delete-old` for all projects (`server.logs`).
- Appearance: `Color scheme` cards `appearance-system`, `appearance-light` and
  `appearance-dark` with previews; System follows macOS. `Text size`, under
  Text, is the menu `text-size` (`app.zoom`). `Themes`, under it, has a
  card per theme, `theme-ID`, with a preview and a swatch for each mode the theme
  supports: Ink (`ink`, the default), Mist, Moss, Clay, Paper (light only), Dusk
  (dark only), then your own. `theme-ID-light` and `theme-ID-dark` on the card pick
  the theme for that mode, and the chosen one has a check. Pressing the card picks it for
  the mode in use, or for its only mode, and outlines the card in use. The app,
  highlighted code and open terminals change at once.
- `theme-add` (`Add theme`) picks a JSON file and copies it to `themes` beside
  `settings.json`, whose `.json` files the app reads at launch in name order. It adds a
  card but does not switch to it. The web demo has only the built-in themes. A file is one
  theme for one mode:

  ```json
  {
    "name": "Foo",
    "appearance": "dark",
    "canvas": "#1a1416",
    "accent": "#e6c36a",
    "colors": {"ink.secondary": "#b8a9ae"}
  }
  ```

  `canvas` is the page and `accent` the primary button, focus ring, links and
  selection; every other color is derived from them. `colors` is optional and sets
  tokens from `etc/design/tokens.json` by name, as `#rrggbb` or `#rrggbbaa`. mikage
  does not check the contrast of the ones it sets.
- A theme file that does not load is skipped and shows ``failed to parse theme `PATH`: REASON``
  or ``theme `PATH` sets an unknown color `TOKEN` ``; at launch only the first is shown.
  Adding a file whose name belongs to a theme with another name shows ``another theme is
  already saved at `PATH` ``; one with the same name replaces it, and one whose file name
  belongs to a file that does not load changes nothing and shows that file's error.
  `MIKAGE_DEMO=1` keeps an added
  theme in memory. While Settings is open,
  `error` sits at the top of its pane. A mode whose chosen theme is missing shows Ink
  and keeps the choice.
- While Settings or Usage is open, only its own keys and the General shortcuts
  act, with ⌘, and ⌘K; the rest do nothing until it closes.
- Keybindings: every palette action and its shortcut, which can be changed
  (`app.keybindings`).
- Threads (`New threads`): `threads-scope` picks All projects or one project;
  `default-harness` picks the default harness and `default-option-ID` a
  default for each of its options (from the picker's catalog), each sending
  `configure-settings` for that scope (`settings.configure`). Under a project
  each row reads `Overridden for this project.` or `Inherited from All
  projects.`, and an overridden menu starts with `Use All projects` (`Use the
  built-in default` for All projects), which clears it. `Settle inactive
  threads`, under Settling, is the switch `settle-inactive`: off it reads `Off`,
  on it starts at 7 days, and `settle-inactive-days` takes another number like
  `delete-inactive-days` (`app.settings.worktrees`,
  `thread.settle-inactive`). `settle-inactive-reset` (`Use All projects`)
  clears a project's override. `Suggest next prompt`, under Text generation, is
  the switch `text.suggestions` (`run.suggestion`), and `suggestions-reset`
  clears a project's override.
- The app saves its settings to `settings.json` in `MIKAGE_CONFIG` (default
  `mikage` in the user's config directory) whenever one changes and restores
  them at launch: the color scheme, the theme for each mode (`light-theme` and
  `dark-theme`), the text size, the editor (by name), the notification mode, the send shortcut, the follow-up behavior,
  the sidebar grouping and its collapsed projects, whether the sidebar, thread
  details and diff panel are shown, the sidebar's
  and diff panel's widths (once a drag ends), the diff panel's split, wrap
  and whitespace toggles, and the update check with what it last found
  (`app.settings.about`). A setting missing from the file keeps its default, so
  a file written before a setting existed still loads. A save writes a temporary
  file beside it and renames it into place, so one that fails leaves the old
  file as it was; it keeps the file's mode and, when the file is a symlink,
  replaces its target. `keybindings.json`, `drafts.json` and added themes are
  saved the same way. A file that cannot be
  read or does not parse shows ``failed to parse settings `PATH`; settings
  will not be saved`` (`failed to read` when it cannot be read) and is left
  exactly as it is: the app runs on the defaults and writes nothing to it until
  a launch that loads it. Scenes and the web demo keep settings in memory;
  `MIKAGE_DEMO=1` reads the file and never writes it.

Verify: `--scene settings`, `--scene themes`, `--scene keybindings`, `--scene threads`; UI script: drag `sidebar-resize` 64 right, ⌘B,
⌘,, tap `settings-appearance`, tap `appearance-light`;
`settings.json` reads `"appearance": "light"`, `"sidebar": "hidden"` and
`"sidebar-width": 320.0`, and the next launch opens light without the sidebar.

Coverage:

- `tests/ui.rs::settings`
- `crates/mikage-ui/src/utf8_path_ext.rs::replace`
- `crates/mikage-ui/src/view/tests.rs::settings` (`grouping-flat`, a theme per mode,
  the text size)
- `crates/mikage-ui/src/view/tests.rs::focus` (keyboard)
- `crates/mikage-ui/src/view/tests.rs::inside` (clicks that miss a control)
- `crates/mikage-ui/src/view/tests.rs::defaults` (Threads pane, project override and
  reset, Settle inactive threads, Check every, Keep awake)
- `crates/mikage-ui/src/appearance.rs::dark`
- `crates/mikage-ui/src/preferences.rs::load`
- `crates/mikage-ui/src/state/tests.rs::persist`
- `crates/mikage-ui/src/theme.rs::contrast` (every built-in theme)
- `crates/mikage-ui/src/theme/gallery.rs::files` (adding, loading and refusing
  theme files)

**`app.zoom`** Make everything in the window larger or smaller.

Behaviour:

- `Text size` in Settings → Appearance is the menu `text-size`: 80%, 90%,
  100% (the default), 110%, 125% and 150%. `Zoom in` (⌘=, also ⇧⌘=) and
  `Zoom out` (⌘-) step through the same sizes and `Actual size` (⌘0) returns
  to 100%, from the palette, the View menu (`app.menu`) and their shortcuts
  (`app.keybindings`), also while Settings or Usage is open. `Zoom in` at
  150%, `Zoom out` at 80% and `Actual size` at 100% are unavailable.
- The size is Rune's UI zoom: the whole interface scales at once, text, icons,
  spacing, the diff and the terminal, whose columns and rows follow. The
  layout is the one a window that much smaller or larger would have, so a
  1100 point window at 150% is narrow (`app.narrow`). Native menus keep the
  system's size.
- On macOS the traffic lights stay centred in the title bar as it grows and
  shrinks.
- The size is saved per device in `settings.json` as `text-size`
  (`app.settings`).

Verify: UI script on the demo: ⌘= three times, then ⌘, and tap
`settings-appearance`; `text-size` reads `150%` and `settings.json` reads
`"text-size": "largest"`. `--chrome` draws the traffic lights.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::zoom` (the shortcuts, and the layout
  following the size)
- `crates/mikage-ui/src/view/tests.rs::settings` (the menu)
- `crates/mikage-ui/src/menu_bar.rs::model`
- `crates/mikage-ui/src/preferences.rs::load`
- `crates/mikage-ui/src/state/tests.rs::persist`

**`app.keybindings`** Change keyboard shortcuts.

Behaviour:

- One keymap, the action table's defaults under the user's overrides
  (`Keymap`), answers the key handler, the palette's keycaps, tooltips,
  buttons, menus, the menu bar (`app.menu`) and Settings → Keybindings.
- Settings → Keybindings lists every palette action under Navigation
  (`keybindings-navigation`), Threads (`keybindings-threads`) and General
  (`keybindings-general`), in palette order. A row (`keybinding-ID`, ID being
  the command's id, which hovering its name shows) has its name, `Custom` when
  it is changed, `keybinding-key-ID` with its keycaps or `Unassigned`, and
  `keybinding-more-ID` when there is something to undo.
- `keybinding-key-ID` starts recording for that command and reads `Press
  keys…`. The next key combination becomes the command's only shortcut.
  Escape cancels and leaves Settings open. Recording is one state, the command
  being recorded, and ends when Settings shows another pane or closes.
- A shortcut is ⌘ (Ctrl off macOS) with a letter, digit or symbol, and any of
  ⌃, ⌥ and ⇧, or a function key, F1 to F24, without ⌘ and with any of ⌥ and
  ⇧ (`Stroke`). A symbol typed with ⇧ is kept as its key, so ⇧⌘[ is `[` with
  ⇧, on a US layout. Anything else reads `A shortcut is ⌘ with a letter, digit
  or symbol, or a function key.` ⌘Q with any modifier, ⌘H, ⌥⌘H, ⌘M, ⌘W, ⌃⌘F,
  ⌘Space, ⌘`, F11 and ⌃ with a function key read
  `KEYS is reserved by the system.`: they belong to macOS and to the items
  Rune and AppKit put in the menu bar (`app.menu`), which would go on acting.
  The editing keys ⌘A, ⌘C, ⌘V, ⌘X, ⌘Z and ⇧⌘Z and
  the fixed ⌘1 to ⌘9, ⌘G, ⇧⌘G, ⇧⌘V and ⇧F10 read `KEYS is reserved by mikage.`
  A key the file could not give back, such as an unshifted `+` or a letter
  outside ASCII, reads `KEYS cannot be saved as a shortcut.` Recording goes on
  after a refusal.
- A combination another command has reads `Conflicts with OTHER.` under the
  row, which shows the combination, beside `keybinding-replace` (`Replace`)
  and `keybinding-cancel` (`Cancel`). Nothing changes until Replace, which
  leaves the other command unassigned and gives this one the keys. Two commands
  never share a combination.
- `keybinding-more-ID` opens a menu: `Reset to default` on a changed row and
  `Unassign` on a row with a shortcut. A reset whose default another command
  has taken asks in the same way. `keybindings-reset-all` (`Reset all`), shown
  when anything is changed, restores every default.
- The terminal's keys while it has focus (`app.terminal`) and Usage's period
  keys (`app.usage`) are not in the keymap and win where they apply.
- The desktop app saves the overrides to `keybindings.json` in `MIKAGE_CONFIG`,
  beside `settings.json`, whenever the keymap changes, and reads it at launch.
  The pane names the path. The file is an object from command id to a
  shortcut, `mod` then any of `ctrl`, `alt` and `shift` then one key, joined
  with `+` (`"toggle-sidebar": "mod+shift+b"`), or a function key without
  `mod` (`"rename-thread": "shift+f2"`), or to `null` for no shortcut.
  It holds only what differs from the defaults.
- An unknown command, a key that is not a shortcut or is reserved, and a key
  another command has each fall back to the default, and `keybindings-notice`
  at the top of the pane gives the path and every error. The file is left alone
  until the next change, which rewrites it and clears the notice.
- A file that cannot be read or does not parse shows ``failed to parse
  keybindings `PATH`; keybindings will not be saved`` (`failed to read` when it
  cannot be read) and is left exactly as it is: the defaults apply, changes last
  until the app quits and the pane names no path. The banner shows one line for
  each of the app's files that did not load.
- Scenes and the web demo keep the keymap in memory; `MIKAGE_DEMO=1` reads the
  file and never writes it.

Verify: `--scene keybindings`; UI script: ⌘,, tap `settings-keybindings`, tap
`keybinding-key-toggle-sidebar`, ⌘E; `keybindings.json` reads
`"toggle-sidebar": "mod+e"`, and after Escape ⌘E hides the sidebar and ⌘B does
nothing.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::keybindings` (record, cancel, refusals,
  conflict and replace, the new key acts and the old one does not, reset,
  unassign, reset all)
- `crates/mikage-ui/src/keymap.rs::documented` (`docs/reference/shortcuts.md`
  has every default and reserved key, and no other)
- `crates/mikage-ui/src/keymap.rs::ids` (the command ids, a file format)
- `crates/mikage-ui/src/keymap.rs::defaults` (no default conflicts or is
  reserved, and each has a menu key equivalent)
- `crates/mikage-ui/src/keymap.rs::load` (overrides, unknown command, bad key,
  reserved key, conflict)
- `crates/mikage-ui/src/chord.rs::parse`
- `crates/mikage-ui/src/chord.rs::refusal`
- `crates/mikage-ui/src/chord.rs::shifted` (function keys, symbols typed with
  ⇧)
- `crates/mikage-ui/src/state/tests.rs::persist_keymap` (saved only when changed,
  restored, the demo and a file that does not parse write nothing)

**`app.settings.archive`** Restore or delete archived threads.

Behaviour: `settings-archive` (`Archive`) lists archived threads newest first
under `Archived threads`, grouped under their project's chip and name, each
`archived-ID` with its title,
`Created AGO`, `unarchive-ID` (`Unarchive`) and `delete-ID` (`Delete`,
which asks first, `app.sidebar.triage`). With none it reads `No archived
threads` and `Threads you archive stay here and can be restored at any
time.`

Verify: `--scene archive`.

Coverage: none (`--scene archive`).

**`app.settings.about`** See the version, find the folders, and learn of a newer release.

Behaviour:

- `settings-about` (`About`) shows, under `App`, `Version VERSION` with
  `Current version of the application.` and `Build` with the build's
  architecture and system (`aarch64-macos`); `about-build` (`Copy`) copies
  `mikage VERSION (BUILD)` and reads `Copied` for a second. Under `Links`,
  `about-documentation`, `about-changelog` and `about-releases` (`Open`) open
  the documentation, the site's changelog and the releases page on GitHub in
  the browser. Under `Folders`, `about-data` and `about-config` (`Reveal`)
  show the data directory (`server.serve`) and the config directory
  (`app.settings`) in the file manager; when they are one directory there is
  one row, `Data and config folder`.
- The desktop app asks
  `https://api.github.com/repos/terror/mikage/releases/latest` for the latest
  release when it starts and, while it runs, a day after the last answer; and
  whenever `about-update` (`Check for updates`), the palette's
  `Check for updates` or the menu item (`app.menu`) is used, which also opens
  About. The request carries `User-Agent: mikage` and nothing about the app's
  version, the machine or the user. While it runs the row reads `Checking…`;
  a release no newer than the app turns the button to `Up to date`. A request
  that fails (offline, an error status, a tag that is not
  `MAJOR.MINOR.PATCH`) makes the row read `Couldn't check for updates.`, unless
  a newer release is already known, and turns the button to `Try again`; nothing
  else in the app shows it, and the app asks again by itself after an hour.
- A newer release makes the row read `Update VERSION available.` and turns
  `about-update` into `Download`, which opens that release's page on GitHub,
  or into `Update` in a copy that can install it (`app.update`).
  It also shows `update` (`Update`) in the sidebar footer, left of the
  connection dot, which opens Settings at About; the pill gives way to
  `undo-notice` (`app.sidebar.triage`) while that shows.
- A copy that a package manager installed is updated by it, so About shows
  the command in place of `Download`: the row reads `Update VERSION
  available. Run this to install it:` with the command on the next line, and
  `about-update` is `Copy command`, which copies it and reads `Copied` for a
  second. The app decides from where its own executable is, with links
  resolved: in `.cargo/bin` it is Cargo's (`cargo install --locked --git
  https://github.com/terror/mikage --tag VERSION mikage mikage-desktop`); in
  an app bundle, while Homebrew has a `Caskroom/mikage` folder under
  `/opt/homebrew` or `/usr/local`, it is Homebrew's cask (`brew upgrade
  terror/tap/mikage`); anywhere else it was downloaded.
  Such a copy never downloads or replaces itself.
- `update-check` (`Check for updates automatically`), on by default, turns
  the daily request off; `Check for updates` still asks.
- `settings.json` keeps `update-check` (`daily` or `manual`),
  `update-due` (when to ask next, in Unix milliseconds: an hour after a request
  is sent, moved to a day after its answer) and
  `latest-release` (the version it found), so a restart neither asks again
  before then nor forgets the update. The release page's address is built
  from that version, never read from the answer.
- Scenes, the demo (`MIKAGE_DEMO=1`) and the web build never ask: About shows
  the version, the build and the links, with no check, switch or folders, and
  `Check for updates` is unavailable. `--scene about` answers the check from
  memory with the next minor version.

Verify: `--scene about`, `--scene about-failed`, `--scene about-command` (a Homebrew copy with an
update); UI script: tap `about-update`; the row reads `Update VERSION
available.`; tap `settings-close`, tap `update`; Settings opens at About.
The scenes of a copy that installs the update are under `app.update`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::about` (and a failed check, with and
  without the updater)
- `crates/mikage-ui/src/state/tests.rs::updates` (once a day, turned off, an hour after a failed
  request, also after a restart, a release the app has caught up with)
- `crates/mikage-ui/src/github.rs::get` (the request and its answers, against
  a local listener)
- `crates/mikage-ui/src/version.rs::parse`
- `crates/mikage-ui/src/install.rs::of` (which copies a package manager owns)
- `crates/mikage-ui/src/install.rs::command`
- `crates/mikage-ui/src/preferences.rs::load`
- `crates/mikage-ui/src/menu_bar.rs::model` (the menu item, disabled without
  a release feed)

**`app.update`** Install a newer release from About, on macOS.

Behaviour:

- A copy of `Mikage.app` that came from the disk image can replace itself:
  on macOS, running from a `.app` bundle, installed by neither Homebrew nor
  Cargo (`app.settings.about`). A release build of such a copy starts Rune's
  updater service (`Upgrade`, `crates/mikage-ui/src/upgrade.rs`). Homebrew
  and Cargo copies, Linux, scenes, the demo (`MIKAGE_DEMO=1`), the web build,
  headless runs and any run with `MIKAGE_CONFIG`, `MIKAGE_DATA` or
  `RUNE_DIRS_ROOT` set start none and keep `Download` or their command.
- Nothing is downloaded until `about-update` (`Update`) is pressed, and
  nothing restarts until `Restart to update` is. The daily check stays the
  one in `app.settings.about`; the service makes no request of its own.
- `Update` asks
  `https://github.com/terror/mikage/releases/latest/download/latest.json`
  for the release's manifest, with `User-Agent: mikage` and nothing about the
  app's version, the machine or the user, then downloads this Mac's
  `.app.zip` from the address the manifest names. The row reads
  `Downloading VERSION…`, then `Downloading VERSION… 42%`, and
  `about-update` is `Cancel`, which stops the request or the download and
  returns to `Update VERSION available.`
- The manifest is used only if one of the two public keys in
  `crates/mikage-ui/src/public_key.rs` signed it for this app, artifact and
  channel, and its sequence is not below the last one this copy accepted; the
  archive only if its size and SHA-256 are the ones the manifest signed. The
  release page's address is still built from the version.
- A verified archive is unpacked under
  `~/Library/Caches/io.github.terror.mikage/Updates`, or beside the app when
  that is on another volume. The row reads `VERSION is ready.` and
  `about-update` is `Restart to update`. Quitting instead leaves the app as
  it is; the next launch offers `Update` again, which finds the archive
  already there.
- `Restart to update` quits the app, swaps the bundle and opens the new one.
  If the new copy does not open, the old one is put back. While any thread
  has a running run or a terminal running a job it first asks `Restart and stop
  N running conversations and N terminal jobs?`, naming only what runs, with
  `restart-confirm` (`Restart`) and `restart-cancel` (`Not now`): the new app
  replaces the server it started (`app.connect`), which ends those turns, and
  the terminals end with the app. The dialog closes by itself once none is
  running.
  The row reads `Restarting into VERSION…`.
- When the copy cannot be replaced (opened from the disk image or a
  quarantined folder, or its folder is not writable), the manifest or the
  archive is refused or cannot be fetched, or the new copy did not start, the
  row gives the reason in one line, such as `Move mikage to Applications so
  it can update itself.`, and `about-update` is `Download`, which opens the
  release page. The next check for updates, daily or asked for, offers
  `Update` again.
- The sidebar's `update` pill follows along: `Update`, `Downloading…`,
  `Downloading 42%`, `Restart to update`, `Restarting…`. It always opens
  Settings at About.
- `defaults write io.github.terror.mikage DisableUpdates -bool true` turns
  the service off; `Update` then says so and offers `Download`.
- A debug build starts the service only when `MIKAGE_UPDATE_FEED` (the
  manifest's address) and `MIKAGE_UPDATE_PUBLIC_KEY` (64 hex digits) are
  set, and then checks and downloads by itself, and restarts by itself with
  `MIKAGE_UPDATE_RESTART=1`, which is how `bin/test-update` runs a whole
  update against a local feed.

Verify: `--scene about-update`, `about-downloading`, `about-ready`,
`about-restart` and `about-refused`. In `about-update`, UI script: tap
`about-update`; the row counts up to `VERSION is ready.`; tap
`about-update`, then `restart-cancel`. A real update: `just test-update`
on a Mac, which builds two bundles, signs a local feed with a new key, and
has the app download the newer one, keep the old one when it quits, and
install the new one by a restart.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::upgrading` (the whole path with
  Rune's service, a fake platform and transport: download, progress, cancel
  before and during the download, ready, quitting without installing, restart
  with and without running runs and one that fails, and a manifest that is
  unsigned, signed by another key or older than one already seen; which
  copies get a service)
- `crates/mikage-ui/src/public_key.rs::trusted` (the two keys, pinned)
- `crates/mikage-ui/src/manifest.rs::verify` (what the release workflow
  runs against `latest.json`)
- The bundle swap and relaunch themselves: none (`just test-update`).

**`app.settings.providers`** See every harness's health in Settings, and add,
turn on and configure harnesses.

Behaviour:

- `settings-providers` opens `Coding agents`: `Check every`, then a list with
  one row per harness (`harness.list`), `provider-NAME`, with the brand mark
  (a copy's is its base's), the label, `vVERSION` when the probe has one, a
  status line (`provider-NAME/status`) and an enable switch
  (`provider-NAME/enabled`), ending in `providers-add` (`Add provider`).
  The status line is `Checking provider status`, `Disabled for new
  sessions`, `Failed its startup checks`, `Not installed`, `Ready` or
  `Authenticated · ACCOUNT`, `Not signed in` or `Needs attention`,
  followed by `· Known broken version`, `· Unsupported version` or `·
  Limited support` from the probe's verdict; a harness with no probe yet reads
  `Waiting for the server`.
- The switch sets `harness.NAME.enabled`, or clears it when the new value is
  the built-in default (`server.harness-config`).
- Beside the list, the selected row's (else the first's) instance card,
  `instance-NAME`: label and version, `instance-reset` (`Reset`, on a
  built-in with saved configuration) or `instance-remove` (`Remove`, on an
  added harness), the status line (`instance-status`) with the probe's
  message and sign-in methods (`harness.sign-in`), `Display name`
  (`instance-label`), `Binary path` (`instance/program`), `Launch
  arguments` (`instance/arg-N`, `instance/add-argument`), `Variables`
  (`instance/variable-N/name`, `/value` or `/secret`, `/toggle` to keep the
  value as a secret, `/remove`, `instance/add-variable`; a stored secret
  shows `Stored on the server` and is kept unless a new value is typed) and
  `Text generation model` (`instance-text-model`). Editing shows
  `instance-save` and `instance-discard`; Save sends the changed keys in one
  `configure-settings` (`settings.configure`); when the server refuses them,
  the card stays as typed, new secrets included, and `instance-error` shows
  the refusal. Before sending, `instance-error` shows what is wrong with the
  card: `Enter the executable to run.`, `` `NAME` is not a variable name: use
  letters, digits and _. ``, `` `NAME` is set twice. `` or `` Enter a value
  for `NAME`. ``.
- `Models` lists the harness's models (`harness.probe`) with their count:
  `instance-star-VALUE` toggles a favourite (`app.picker`) and
  `instance-shown-VALUE` (`Show in picker`) toggles `harness.NAME.hidden`.
- Reset and Remove ask first (`instance-dialog`, `instance-confirm`,
  `instance-cancel`, Escape or the scrim). Reset clears the
  harness's global keys but its option defaults; Remove clears every key of
  the harness in every scope, secrets included, and the server drops it.
- `providers-add` and the picker's `picker-add-provider` open
  `add-provider-dialog`, three steps: `Provider` (a tile per built-in,
  `add-provider-NAME`, and `add-provider-local`, `Local ACP command`),
  `Identity` (`add-provider-label` and `add-provider-id`, for a copy
  `NAME-2` and `LABEL 2` with the first free number) and `Config` (binary
  path, arguments and variables as on the card). `add-provider-next`
  (`Next`, then `Add provider`), `add-provider-back` and
  `add-provider-cancel` (or Escape, or the scrim) move between them. An id
  that is not a harness name fails with `Use lowercase letters and digits,
  with single hyphens between words.`, one in use with `` `NAME` already
  exists. ``, and a local command without a binary with `Enter the
  executable to run.` (`add-provider-error`). Adding sends `base`, the
  changed fields and, for a base that is turned off, `enabled`, and closes
  when the server accepts them, selecting the new harness, which the server
  probes (`server.harness-config`); when it refuses, the dialog stays as
  typed and `add-provider-error` shows the refusal.
- The header shows `Checking…` while any probe is `checking`, else `Updated
  DURATION ago` (or `Updated just now`) from the latest probe outcome the app
  has seen, and `providers-refresh` sends `probe` for every enabled harness
  (`harness.probe`).
- `Check every` picks the background re-check interval (`reprobe-1`,
  `reprobe-5`, `reprobe-15`, `reprobe-60` minutes; `harness.probe`) with
  `configure-settings` (`settings.configure`).

Verify: `--scene providers` (every status, a harness turned off),
`--scene provider-edit` (an edited card with a secret and models),
`--scene provider-add`, `--scene provider-add-refused` and
`--scene provider-edit-refused` (a refusal in each form); in the app,
Refresh turns each card to `Checking provider status` and back, and adding a
local ACP command running `$AGENT` lists it as `Ready`.

Coverage:

- `crates/mikage-ui/src/component/providers.rs::status`
- `crates/mikage-ui/src/instance.rs::changes`
- `crates/mikage-ui/src/state/tests.rs::providers` (adding, the id check, a
  refusal of the dialog and of the card, the switch, reset and remove)
- `crates/mikage-orchestration/src/orchestrator/tests.rs::refresh`

**`app.settings.tools`** Add, edit, turn off and remove the MCP servers every
agent gets.

Behaviour:

- `settings-tools` opens `MCP servers`: one row per server
  (`server.mcp-servers`), `mcp-NAME`, with its name, its command and
  arguments or its URL (`mcp-NAME/address`), a switch (`mcp-NAME/enabled`),
  `mcp-NAME/edit` and `mcp-NAME/remove`; with none, `mcp-empty` reads `No
  MCP servers`. The palette's `MCP servers` row opens the pane.
- The switch sets `mcp.NAME.enabled` to `false`, or clears it to turn the
  server on again.
- `mcp-add` (`Add server`) opens `mcp-form-dialog`, `Add MCP server`:
  `Name` (`mcp-form/name`), `Connect with` (`mcp-form/kind-command` or
  `mcp-form/kind-url`), then for a command `Command` (`mcp-form/command`),
  `Launch arguments` (`mcp-form/arg-N`, `mcp-form/add-argument`) and
  `Environment variables` (`mcp-form/variable-N/name`, `/value` or
  `/secret`, `/toggle`, `/remove`, `mcp-form/add-variable`), and for a URL
  `URL` (`mcp-form/url`) and `Headers` (`mcp-form/header-N/name`,
  `/value`, `/remove`, `mcp-form/add-header`), whose values are always
  secrets. The fields scroll when the window is short. `mcp-NAME/edit` opens
  the same dialog as `Edit NAME`, without the name and the choice; a stored
  secret shows `Stored on the server` and is kept unless a new value is typed.
- `mcp-form-save` (`Add server` or `Save`) sends the changed keys in one
  `configure-settings` (`settings.configure`) and closes when the server
  accepts them; when it refuses, the dialog stays as typed and
  `mcp-form-error` shows the refusal. Before sending, `mcp-form-error`
  shows what is wrong with the form: `Start the name with a lowercase letter, then use
  lowercase letters, digits, - and _.`, `` `mikage` is the name of mikage's
  own server. ``, `` `NAME` already exists. ``, `Enter the executable to
  run.`, `Enter an http:// or https:// URL.`, `` `NAME` is not a variable
  name: use letters, digits and _. ``, `` `NAME` is not a header name: use
  letters, digits, - and _. ``, `` `NAME` is set twice. `` or `` Enter a
  value for `NAME`. ``. `mcp-form-cancel`, Escape or the scrim close it
  without saving.
- `mcp-NAME/remove` asks first (`mcp-remove-dialog`, `mcp-remove-confirm`,
  `mcp-remove-cancel`); Remove clears every key of the server, secrets
  included.
- The dialogs close if the server they show is removed elsewhere.

Verify: `--scene mcp-servers` (a URL, a command, one turned off), `--scene
mcp-server-add`, `--scene mcp-server-edit`, `--scene mcp-server-refused` (a
refusal from the server), `--scene mcp-servers-empty`; in
the app, add a server and `mikage config list` shows its keys.

Coverage:

- `crates/mikage-ui/src/mcp_form.rs::changes`
- `crates/mikage-ui/src/mcp_form.rs::errors`
- `crates/mikage-ui/src/view/tests.rs::mcp_servers` (the switch, removing, adding,
  a refusal and an unchanged edit)

**`app.settings.worktrees`** Choose how worktrees start, their cleanup rules, and run cleanup.

Behaviour:

- `settings-worktrees` (`Worktrees`) opens `Creation`: `worktrees-scope` picks
  All projects or one project, each change in the pane sending
  `configure-settings` for that scope (`settings.configure`). `Start from
  remote` is the switch `worktree.start-from-remote`, on by default
  (`worktree.start-from-remote`); under a project it reads `Overridden for
  this project.` or `Inherited from All projects.`, and
  `start-from-remote-reset` (`Use All projects`) clears the override.
- `Branches`: `Branch prefix` is the text field `branch-prefix`
  (`worktree.branch-name`), reading `No prefix` when empty, before a dimmed
  `/thread-title`. Enter or leaving the field saves it without a trailing
  `/`; a prefix that is not allowed goes back to the saved one.
  `branch-prefix-reset` clears a project's override.
- `Cleanup` (`worktree.cleanup`): under a project,
  `worktree-cleanup` (`Automatic worktree cleanup`) picks Inherit (clears
  `worktree.cleanup`), Off or Custom; the rules show for All projects and for
  Custom.
- The rules: switches `worktree.delete-merged` and `worktree.delete-unchanged`;
  `delete-inactive` reads `Off` until switched on, which starts at 8 days, and
  then `delete-inactive-days` takes 1 to 3650, saved on Return or when it loses
  focus for the scope it was typed in (anything else, or the value it already
  has, is dropped). The field keeps what was typed while the change is on its
  way, and shows the saved value again once it loses focus; `worktree-keep`
  picks Uncommitted changes,
  Edited tracked files or Any local files, its description under the title.
- `Cleanup now`: `cleanup-now` (`Delete now`) sends `cleanup` (`cli.cleanup`)
  and reads `Deleting…` while it runs. With no rule on for any project it is
  dimmed, does nothing and reads `Turn on a cleanup rule to use this.`
  `Last run` reads `Last run WHEN. SIZE recovered.` with `cleanup-summary`
  (`N removed, N kept[, N failed]`), or `Cleanup hasn't run yet.`
- The demo removes every settled or archived thread's worktree.

Verify: `--scene worktrees --size 1200x1200`, tall enough to show `Cleanup
now`; UI script: tap `settings`, `settings-worktrees`,
`worktree.delete-unchanged`, `cleanup-now`; `cleanup-summary` reads `0
removed, 0 kept`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::cleanup`
- `crates/mikage-ui/src/view/tests.rs::worktree_creation`
- `crates/mikage-ui/src/view/tests.rs::cleanup_days_keep_what_was_typed`
- `crates/mikage-ui/src/view/tests.rs::cleanup_days_stay_with_scope`
- `crates/mikage-protocol/src/state/tests.rs::rules`

**`app.usage`** See the usage harnesses report.

Behaviour:
- `usage` (`Usage  ⌘U`) in the sidebar footer, ⌘U and `Open usage` in the
  palette open `usage-dialog` over the app; `usage-close`, the scrim and
  Escape close it, and opening Settings replaces it.
- The header reads `Usage / All providers`. `usage-providers` opens a menu of
  every harness with recorded usage (`usage-provider-HARNESS`, checked while
  shown), and the label becomes the one harness left or `N providers`; Escape
  closes the menu first. The tabs are `Cost` (C), `Tokens` (T) and `Limits`
  (L, the default). On Cost and Tokens, periods `Past 24h` (⇧⌘1), `7 days`
  (⇧⌘2), `30 days` (⌥⌘3, the default) and `90 days` (⌥⌘4) end now and bucket
  by local hour or day.
- `Limits` (`usage-limits`) shows each harness's latest snapshot
  (`run.quota`), `Updated AGO`, then each pool (its label and `Unavailable`
  or `Exhausted`, and description) and meter (`usage-meter-ID`): its label,
  `N% left` or the remaining amount and unit, a bar with a tick where even
  spending would be (red at 10% left or less; help with the window left, pace
  and reset time) and the time to reset. With none it reads `No harness has
  reported its limits yet.`
- The overview shows the period's total (cost per currency, or processed
  tokens), `N sessions` and the tokens without a reported cost, then a row
  per harness ranked by the metric with its sessions, value and share, or
  `Unavailable` and `Cost unavailable · N tokens` when it reports no cost.
  Beside it a chart (`Daily cost`, `Hourly cost`, `Daily processed tokens` or
  `Hourly processed tokens`) stacks each bucket by harness.
- `Totals` lists processed tokens, cached input, uncached input and output;
  on Tokens, `Tokens by type` splits them.
- `Breakdown` ranks models (`Model`) with cost (`Unpriced` without one),
  share and tokens, or lists each day (`Day`, `Hour` for Past 24h) by
  harness with the total and tokens. With nothing recorded it reads `No
  activity in this window.`
- Every number is what a harness reported (`run.usage`); mikage prices
  nothing. Usage of deleted threads still counts.

Verify: `--scene usage`, `--scene usage-empty`, `--scene usage-limits`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::usage`
- `crates/mikage-ui/src/report.rs::new`
- `crates/mikage-ui/src/component/usage.rs::formatting`
- `crates/mikage-ui/src/limit.rs::new`

**`app.automations`** Describe, see and run automations; change them by
talking to an agent.

Behaviour:

- The sidebar's `automations` row and the `Open scheduled tasks` palette action
  open `automations` in the main pane under the header `Scheduled`: a
  heading `Scheduled` over `Ask an agent to run work on a schedule. Open
  one to change it.`, then the hero's composer (`composer-card`) with a
  draft of its own: `automation-request` (placeholder `Describe what should
  run and when…`), `attach` (`app.composer.attach`), `model-picker`
  (`app.picker`, choosing for this box only) and `automation-submit` (`Set
  up scheduled task`); under the card the project it sets up in
  (`automation-request-project`) and `permissions`
  (`app.composer.permissions`). There is no branch chip and no slash menu.
- `automation-request-project` is a folder chip naming the project (default:
  the first project) and a menu of the projects, then `No project`, as the
  hero's project menu orders them (`app.project.open`). `No project` shows a dashed
  folder and sets the automation up in a thread without a project
  (`project.scratch`, opened on first use without leaving the view), so its
  runs start in threads without a project too.
- `automation-submit` (or the send key in the box) starts a thread in that
  project (`thread.create`) with the harness and options picked in the box,
  as the hero applies its picks, and its attachments, and opens it unless you
  have left the view. When the server refuses the thread, or a later step in
  it, the request returns to the box without the instructions, above anything
  typed there since. The first prompt is the request, a blank line, then
  instructions: set it up with `create_automation` (`mcp.create_automation`), runs post in this thread,
  where the user changes it by talking to the agent, pass the picked
  harness and options (`Pass harness: "NAME" and options: {…}`, the
  settings' values with the picks over them; no options when there are none)
  so runs use them, confirm the title and schedule, and do the work now only
  for a dry run. The box and its attachments empty; an empty box sends
  nothing.
- With no automations, `Recommended` lists three templates as rows
  (`automation-example-N`), each a glyph, a title, its request and a `+`:
  `Summarise commits` (`Every weekday at 9am, summarise yesterday's
  commits`), `Fix failing CI` (`Every hour, check CI on master and fix
  failures`) and `Update dependencies` (`Every Monday, update dependencies
  and open a PR`). Pressing one puts its request in the box and focuses it;
  nothing is sent.
- With automations, the templates give way to `Tasks` with three pills
  on its right, `automation-filter-active`, `automation-filter-paused` and
  `automation-filter-all` (`Active`, `Paused`, `All`; `Active` until
  another is pressed, for as long as the app runs), then one row per
  automation the filter keeps, in id order (`automation-ID`), divided by
  hairlines: a clock glyph (a pause glyph
  when paused), the title, and a line joining the schedule in words (`Every 6
  hours`, `Daily at 2:00 AM`, `Weekdays at 9:30 AM`, `Mondays at …`, `Mon,
  Wed, Fri at …`, `Hourly at :05`, `Once at TIME`, else `Cron EXPR`),
  `Next run in DURATION` (`Running now` while its last run is queued or
  running, `Not scheduled` with no next run), `Skipped the last run` after a
  skip (the reason is the row's tooltip) and the project. A paused row is
  muted and leads with `Paused`. When the filter keeps none,
  `automations-none` reads `Nothing on the clock` over `Describe what should
  run above and an agent will set it up.`, or for `Paused` `No paused
  tasks` over `A task you pause waits here until you resume
  it.`
- Pressing a row opens the automation's thread, where its runs and the
  conversation that set it up are, and focuses the composer: changing the
  automation is talking to the agent there. When it has no thread yet, or its
  thread was closed, `open-automation` (`automation.fire`) starts one and
  the app opens it. There is no form.
- Hovering a row shows `automation-ID/menu` (`Actions for TITLE`): `Run now`
  runs it now, `Pause` or `Resume` (`automation.manage`), and `Delete`
  deletes it without asking.
- The web demo seeds three automations, one skipped and one paused, and
  answers every action.

Verify: `--scene automations`, `automations-empty`, `automations-picker`,
`automation-setup` and `automation-thread` (a setup thread with a run of its
automation); UI script on `--scene automations`: tap
`automation-filter-paused` and only the paused row is listed. UI script: tap `automation-example-0`, tap
`automation-submit`: the app opens a new thread whose first message starts
`Every weekday at 9am, summarise yesterday's commits`.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::automation` (setting up with the picked
  harness and options, no project, and opening the automation's thread or
  asking the server for one)
- `crates/mikage-ui/src/state/tests.rs::unsent` (a refused request returns to the
  box, above newer text)
- `crates/mikage-ui/src/view/tests.rs::nav` (the picker opens from the box)
- `crates/mikage-ui/src/component/automations.rs::words`
- `crates/mikage-ui/src/component/automations.rs::upcoming`
- `crates/mikage-ui/src/demo/stage/tests.rs::run_automation` (the browser demo runs
  one again while its last run is running)

**`app.copy`** Copy a thread as markdown.

Behaviour: ⇧⌘C and `Copy thread` copy `# TITLE`, then for each run `## You` with
the prompt and `## Agent` with its messages joined by blank lines (left out when
there are none).

Verify: unit.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::markdown`

**`app.links`** Open a thread or a prefilled prompt from a link.

Behaviour: the app bundle registers the `mikage` URL scheme
(`CFBundleURLTypes` in `crates/mikage-desktop/assets/Info.plist`; `bin/app`
gives the development bundle `mikage-dev`, and both builds read either). macOS
hands a link to the running app, or starts the app and hands it over; the app
comes forward and holds the link until it is connected.

- `mikage://threads/ID` opens that thread. `Copy link`, in the thread menus
  (`app.thread-menu`), the palette (`app.palette`) and the menu bar
  (`app.menu`), copies it.
- `mikage://new?prompt=TEXT` opens the new-thread page (`app.hero`) of the
  current project with the prompt in the composer, and `&project=NAME` names
  another project mikage already has. The `linked` notice says `Prompt added
  from a link. Read it before you send.` until `linked-dismiss`. A draft that
  is already there stays: the notice asks `There is already a draft here.
  Replace it with the linked prompt?` with `linked-dismiss` (`Keep draft`) and
  `linked-replace` (`Replace draft`).
- A prompt is at most 8,000 characters, percent-encoded UTF-8 with `+` for a
  space. Line endings become `\n`, and characters that do not show (controls,
  zero-width and bidirectional marks, tags, a joiner outside an emoji) are
  removed; the notice then says how many and that the prompt may be malicious.
  A prompt of only such characters is refused.
- A link never sends a message, starts a run, adds a project or changes a
  setting. Other parameters are ignored. A link that is not one of these two,
  names a thread or project mikage does not have, or does not parse is dropped
  with `Could not open the link: REASON` in the notice (`app.connect`).
- A link that opens puts away whatever covers the page: a menu, the palette,
  Settings, Usage, the viewer and a dialog. A dialog with typed text stays while
  it still applies: `Add project`, `Add provider`, an MCP server and
  `Custom snooze` over the new page, and the commit dialog when its thread is
  the one that opens; otherwise its message is kept (`app.commit`).

Verify: `--scene linked-prompt`, `--scene linked-draft`; UI script: a step
`{"t": 1, "open_url": "mikage://new?prompt=foo"}` delivers a link as macOS
does, then read `linked` and `composer` in the tree.

Coverage:

- `crates/mikage-protocol/src/link.rs::from_str`
- `crates/mikage-protocol/src/linked_prompt.rs::from_str`
- `crates/mikage-ui/src/view/tests.rs::arrivals`
- `crates/mikage-ui/src/view/tests.rs::links`
- `crates/mikage-ui/src/action.rs::clip` (`Copy link`)

**`app.retry`** Retry a failed or stopped run.

Behaviour: `run-ID/retry` on a failed run, or beside `Run interrupted` on a
stopped run, sends the same prompt and attachments again to the thread as a new run,
fresh if that run was (`run.fresh`), unless a run is already running. When the thread's last run failed, ⌘R and
`Retry failed run` do the same. A run the agent started (`run.wake`) has no
prompt to send again, so it offers none of these. When the run failed because
the thread's worktree failed or its setup was cancelled, the new run sets the
worktree up again first (`worktree.add`): `setup` shows the stages and
`Cancel` again (`app.transcript.setup`), the run reads `Waiting for the
agent` until the worktree is ready, and it fails with the reason when setup
fails or is cancelled again.

Verify: `--scene failed`, `--scene paused`; UI script against a fake agent
that fails once, clicking `run-ID/retry`. UI script against a project whose
`mikage.toml` has `setup = ["test -e $MIKAGE_ROOT/foo || sleep 60"]`: create a
thread with a prompt, tap `setup-cancel`, create `foo` in the project, tap
`run-ID/retry`, and the tree shows `setup-stage-0` and then the run's answer.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::retry`
- `crates/mikage-orchestration/src/orchestrator/tests.rs::setup_cancel` (the
  worktree is set up again before the run)
- `crates/mikage-ui/src/view/tests.rs::queue` (retrying a stopped run)

**`app.limit`** Get past a usage limit.

Behaviour:

- A run that hit a usage limit (`run.limit`) ends in `run-ID/limited`, a yellow
  card: `Usage limit reached`, then `Resets 7:00 PM, in 2h 14m` (`Resets Mon
  9:00 AM, in 4d 3h` on another day), or the agent's message without a time,
  and `Queued messages are paused.` when there are any.
- `run-ID/resume-at-reset` (`Resume at reset`) turns the card into `Resumes 7:00
  PM` with `run-ID/cancel-resume` (`Cancel`, `run.limit-resume`).
  `run-ID/snooze` (`Snooze until reset`) snoozes the thread (`thread.snooze`),
  unless it already sleeps until then. `run-ID/try-now` (`Try now`) continues
  at once.
- Without a reset time, or once it has passed (`Reset 7:00 PM`), only `Try now`
  is left. The card of an earlier limit has no buttons.
- The sidebar row shows a yellow clock and the reset time (`app.sidebar`).

Verify: `--scene limited`; UI script against a fake agent: send `limit TIME`,
click `run-ID/resume-at-reset`, then `run-ID/cancel-resume`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::limit` (each button; snoozing again from
  another time; no reset time)
- `crates/mikage-ui/src/component/status.rs::of_thread`
- `crates/mikage-ui/src/component/stamp.rs::display`

**`app.transcript`** Show a thread's runs.

Behaviour:

- `transcript` scrolls with new output while at the bottom. 96 or more above
  the end, `scroll-end` (`Scroll to end`) floats above the composer and
  scrolls back down; sending scrolls to the end. With the composer or nothing
  focused, PageUp and PageDown page the transcript, Home goes to the top and
  End to the end.
- Each run (`run-ID`) shows the prompt in a user bubble, rendered as
  Markdown; agent-sent runs show `From TITLE`; task runs show the task line
  and the result; runs the agent started (`run.wake`) show `run-ID/woken`,
  a row that names what finished, and are exported without a `## You` section. A prompt of about 16 wrapped lines or more clips with a fade
  and `run-ID/more` toggles `Show full message` and `Show less`, at once:
  opening keeps the top of the message where it was, and closing keeps the
  button under the pointer where the transcript can scroll that far.
- `run-ID/new-session` (`New session`), a quiet divider, stands above a run
  that started a fresh session (`run.fresh`), unless it is the first. The runs
  above it stay readable.
- `run-ID/compaction-N` is a row among a run's steps, where the agent
  compacted its context (`run.compaction`): `Compacting context…` shimmering
  while it runs, then `Context compacted` with `150K → 32K tokens` after it
  (nothing after it when the harness gave no sizes), `Context compaction
  failed` with a red cross and the harness's message, or `Context compaction
  stopped`.
- `run-ID/retrying-N` is a row among a run's steps, where the harness retried
  a failed model request (`run.retry`): `Retrying provider (2/10)` shimmering
  while it waits, then `Provider recovered (2/10 retries)`, `Provider error
  after 10/10 retries` behind a red cross, or `Provider retry stopped (2/10)`.
  The harness's reason follows in a quieter colour, with `Retrying in 8s.`
  while it waits (`500ms` under a second), and the limit is left out when the
  harness gave none.
- Clicking an image or a video above the bubble (`run-ID/attachment-N`) opens
  it in a viewer (`viewer-dialog`) under its name, at its own size or as large
  as the window allows. When the message has several, the name is followed by
  `(N/M)`, and `viewer-previous` and `viewer-next`, or Left and Right, step
  through them, images and videos together, wrapping. `viewer-close`, Escape
  or a click outside closes it. An image that can no longer be read says
  `Image unavailable. The file may have been moved or deleted.`.
- A video (`.mov`, `.mp4`, `.m4v`) plays in the viewer (`viewer-video`) as
  soon as it opens, muted. Under it, `viewer-controls` holds `viewer-play`
  (`Pause`, `Play`), the time as `0:03 / 0:12` (`viewer-time`),
  `viewer-scrubber`, which seeks, and, unless the video has no sound,
  `viewer-mute` (`Unmute`, `Mute`). A click on the picture or Space pauses and
  resumes, and a video that has ended plays again from the start. Closing the
  viewer or stepping to another item stops it. A video that cannot be read or
  played says `Video unavailable. The file may have been moved or deleted, or
  its format cannot be played.`. Above a bubble, a video's thumbnail is its
  first frame under a play mark, with its length; where that frame cannot be
  decoded the video stays a chip.
- A running run starts with `run-ID/working`, `Working for DURATION` ticking
  each second, over a rule (`app.stop` words it while stopping); then
  `run-ID/thinking` (`Thinking`) until the agent's first output, and its live
  steps and text. When it completes, the header gives way to `run-ID/fold`.
- A finished run folds its steps and retries, and the text the agent wrote
  between them, under `run-ID/fold` (`Worked for DURATION`); plans and the
  last reply stay below the rule, with no steps. A closed fold keeps the run's
  latest compaction under it; a compaction alone does not make a run fold. While a run is live,
  steps group into summaries such as `Ran N commands` and `Explored ...`,
  with tools (`run-ID/tool-N`), file changes with line counts
  (`run-ID/change-N`) and thoughts (`run-ID/thought-N`). An open fold shows
  each stretch of steps between two messages as `run-ID/group-N`: one row with
  a sentence such as `Changed 1 file, ran 1 command, and performed 1 other
  action` and the time the run started (`stamp`), closed by default, that
  opens to its thoughts and calls one row each, in order; a stretch of only
  thoughts shows its thought rows. A plan is one row, `Tasks DONE/TOTAL ·
  STEP`, that opens (`run-ID/plan-N`) to its steps. A pending approval adds
  its card and a settled one its receipt (`app.approval`), a question its
  `Input requested` row (`approval.question`).
- An expanded file change shows its diff, preceded by each file with `+A −D`
  when it touched more than one. Hovering the row shows
  `run-ID/change-N/open` (`Open diff`), an icon beside the counts that opens
  the inspector on that call's edits (`app.inspector`, `Tool call`).
- A tool row with detail shows a chevron on hover and opens on click to a well
  (`run-ID/tool-N/detail`): a command shows `$ COMMAND` and its output, with
  `exit N` when a failed call's output names its exit code; a read, search or
  fetch shows its target (`PATH:LINES`, `PATTERN in PATH`, the URL or query)
  and its result; other tools show their input as compact JSON and their
  output. A focused row opens with Enter or Space. Output keeps its last 12
  lines for commands and its first 12 otherwise, with `run-ID/tool-N/all`
  (`Show all N lines`, `Show less`), and follows the call's updates while it
  runs; a finished command that printed nothing says `No output.`.
- `run-ID/footer` explains unusual endings: `Run interrupted · Stopped by
  user`, `Hit the token limit`, `Hit the turn limit`, `Ended` and `The
  model declined`; `Run interrupted` comes with `run-ID/retry`
  (`app.retry`). A run that a steer cancelled (`run.steer`) folds like a
  finished one and reads `Cut short by the next message`, with no retry. Failed
  runs show
  `run-ID/failed` (`Failed after DURATION`) with `run-ID/retry` and
  `run-ID/copy`. Cancelled runs show `run-ID/note`. A steer the agent has not
  read yet shows `run-ID/waiting` (`Waiting for the agent`); other queued runs
  are left out of the transcript and listed above the composer
  (`app.composer.queue`).
- Hovering a user bubble reveals `run-ID/actions`: the time it was sent
  (`stamp`, the full date on hover), `run-ID/edit` (`Edit from here`,
  `app.rewind`) and `run-ID/copy-prompt`. Rewound runs are hidden. Hovering a finished run's last message reveals
  `run-ID/meta` with `run-ID/copy-reply`, `run-ID/reply`, `run-ID/fork`
  (`app.fork`) and the time it finished; a finished run with only tool calls
  shows `run-ID/meta` with just `run-ID/fork` and the time under its work.
  A fork's inherited runs offer neither
  `run-ID/edit` nor `run-ID/fork`. `Reply to this response` quotes the message into the composer as a
  Markdown blockquote above the draft and focuses it. A copy button shows a
  check for a second.
- Links to local files (absolute, `file://`, or relative to the worktree, with
  an optional `:LINE`, `:LINE:COLUMN`, `:LINE-LINE` or `#L12C3`) are teal and
  open in the chosen editor at that line and column, or in Finder when there
  is none (`app.editor`); right-click offers `Open in EDITOR`, `View in mikage` (for a file in
  the thread's worktree; it opens the file in the right panel at the link's
  line, `app.file`), `Open diff`
  (`open-diff`), `Reveal in Finder`, `Copy relative path` and `Copy full
  path`. `Open diff` shows when the newest of the thread's turns that changed
  a file matching the link (its path relative to the worktree, or a bare name
  that matches exactly one of that turn's files) is unambiguous; it opens the
  inspector on that `Turn N` with the file expanded. Web links carry a
  globe, or the GitHub mark, open in the browser, and right-click offers
  `Open link` and `Copy link`. Hovering a code block shows its language
  and `…/code-N/copy` (`Copy code`). A finished `sh`, `bash`, `zsh`, `fish` or
  `shell` block without control characters also shows `…/code-N/run` (`Run in
  terminal`): it shows the thread's terminal, opening one when there is none,
  runs the block there and focuses it (`app.terminal`). Tables span the
  column.
- A Markdown image that names a local GIF, JPEG, PNG or WebP file (absolute,
  `file://`, or relative to the worktree) draws in the message, at its own
  size up to the column's width, and a click opens it in the viewer. One that
  names a local MOV, MP4 or M4V video draws its first frame under a play mark
  the same way, and a click plays it in the viewer. Any other image, one from
  the web included, shows its alt text; nothing is fetched.
- Selecting text in the transcript shows `cite` (`Cite`) above the
  selection's first line, or under its last line when the header is in the
  way. It puts the selection above the draft as a Markdown blockquote, clears
  the selection and focuses the composer.
- Work the agent has running in the background (`run.jobs`) is one line after
  the last run, `session-ID/jobs`: `Running · TITLE` and how long it has run,
  ticking, or for several a count by kind such as `Running 1 subagent and 2
  commands` and their titles. `session-ID/jobs/details` (`Details`, `Hide`)
  then lists each with its time. While no run is going,
  `session-ID/jobs/stop` (`Stop`) ends all of it by ending the session, and
  says `Stopping…` until it has; the next prompt resumes the conversation.
- A delegated task is one row, `task-ID` under the run that delegated it and
  `run-ID/task` above the result of a task run: the child's harness mark in a
  ring that turns while it works, is blush while it waits for you, red when
  it failed and a quiet line once it ended; the title; `Done`, `Failed`,
  `Cancelled`, `Waiting for you` or, while working, the child's newest tool
  call; and how long it ran, ticking while it works. The row opens the child
  thread, and a finished task's result follows it as an answer, flush with
  the row.

Verify: `--scene demo`, `--scene worklog` (an open fold with an open group),
`--scene woken` (a run the agent started), `--scene jobs` (work still running),
`--scene tasks` (a task in every state on claude-code and codex),
`--scene tools` (an expanded failed command and a running one), `--scene reply-image` (an image in a reply), `--scene reply-video --settle` (a video in a reply), `--scene video-viewer --settle` (the viewer playing a video, which a script can pause with a tap on `viewer-video`), `--scene shell` (a shell block to run), `--scene compaction` (a compaction in a folded run, one on its own and one
running), `--scene retry` (a retry that recovered in an open fold, one that
gave up and one waiting), `--scene reading` (a folded prompt, a plan, a table, a code
block and links); script on `--scene reading` tapping `composer` and
pressing Home shows `scroll-end`; script on `--scene reply-image` dragging
across a line of the reply shows `cite`; UI script against a fake agent that streams a tool call
and a message, reading `run-ID/...` keys from the tree; move the pointer over a
bubble and click `run-ID/copy-prompt`.

Coverage:

- `tests/ui.rs::transcript`
- `crates/mikage-ui/src/component/step.rs::live`
- `crates/mikage-ui/src/component/step.rs::plan`
- `crates/mikage-ui/src/component/jobs.rs::title`
- `crates/mikage-ui/src/component/tally.rs::display`
- `crates/mikage-ui/src/component/work_kind.rs::of`
- `crates/mikage-ui/src/component/change.rs::files`
- `crates/mikage-ui/src/component/change.rs::new`
- `crates/mikage-ui/src/component/detail.rs::new`
- `crates/mikage-ui/src/component/detail.rs::shown`
- `crates/mikage-ui/src/state/tests.rs::turn_of`
- `crates/mikage-ui/src/view/tests.rs::fold`
- `crates/mikage-ui/src/view/tests.rs::prompt_fold_holds_its_place`
- `crates/mikage-ui/src/view/tests.rs::open_diff`
- `crates/mikage-ui/src/view/tests.rs::tool_detail`
- `crates/mikage-ui/src/view/tests.rs::scroll`
- `crates/mikage-ui/src/view/tests.rs::cite`
- `crates/mikage-ui/src/view/tests.rs::terminal_chat`
- `crates/mikage-ui/src/component/transcript.rs::runnable`
- `crates/mikage-ui/src/view/tests.rs::viewer`
- `crates/mikage-ui/src/viewer.rs::step`
- `crates/mikage-protocol/src/attachment.rs::media`
- `crates/mikage-ui/src/view/tests.rs::queue` (stopping background work)
- `crates/mikage-ui/src/component/transcript.rs::clip`
- `crates/mikage-ui/src/component/plan.rs::label`
- `crates/mikage-ui/src/component/task.rs::label`
- `crates/mikage-ui/src/component/elapsed.rs::prose`
- `crates/mikage-protocol/src/state/tests.rs::run_times`
- `crates/mikage-ui/src/state/tests.rs::copied`
- `crates/mikage-ui/src/state/tests.rs::locate`
- `crates/mikage-ui/src/state/tests.rs::quote`
- `crates/mikage-ui/src/component/stamp.rs::display`
- `crates/mikage-ui/src/thumbnails.rs::picture`

**`app.find`** Find in thread.

Behaviour:

- ⌘F, or `Find in thread` in the palette, opens `find` at the top right of
  the transcript and focuses its query; ⌘F
  again selects the query. It reads `N of M`, or `No matches`, with
  `Previous match`, `Next match` and `Close find`.
- Typing highlights every match, folding case, width and unaccented letters,
  in prompts, answers (as rendered Markdown, across formatting), thoughts,
  tool detail (a command, input, target or output, and an edit's diff) and the
  requests in approval receipts, and
  moves to the first match. Enter and ⌘G go to the next, ⇧Enter and ⇧⌘G to the
  previous, wrapping at the ends.
- The current match is drawn stronger and scrolled into view. A match inside
  a closed turn fold, summary, thought or tool row, or in output lines hidden
  behind `Show all N lines`, opens them; they stay open.
- Escape, or `Close find`, closes it and clears the query; switching threads
  closes it too.
- With the focus in the diff panel and its Diff tab open, ⌘F opens the same
  bar docked above the patches instead, as `Find in diff`. It searches the
  added, removed and context lines of the files shown there, and moving to a
  match expands its file and scrolls to the line. There is one find at a
  time: ⌘F in the other place moves it there with its query. Closing or
  hiding the diff panel, or covering it with a side chat, ends a find in the
  diff.
- With the focus in a terminal, ⌘F opens the same bar at the top right of
  that terminal instead, as `Find in terminal`, over the `terminal-toolbar`
  and no wider than the terminal's pane.
  It searches the screen and the scrollback line by line (a match does not
  span a wrapped line), starts at the newest match, nearest the prompt, and
  scrolls a match outside the view to the middle of it. Output that arrives
  is searched as it lands. Escape, or `Close find`, returns the focus to the
  shell; closing that terminal or hiding the drawer ends the find.

Verify: `--scene find`; UI script on a thread: ⌘F, type a word from a
folded turn, Enter; the tree shows `find/status` reading `2 of N` and the
fold open. On `--scene file-tree`: tap a diff line, ⌘F, type a word. On
`--scene terminal-scrollback`: tap `terminal-1`, ⌘F, type `error`, Enter;
`--scene terminal-find` shows the result.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::find`
- `crates/mikage-ui/src/view/tests.rs::diff_tools` (in the diff)
- `crates/mikage-ui/src/view/tests.rs::terminal_find` (in a terminal)
- `crates/mikage-ui/src/terminal.rs::find` (the scrollback)
- `crates/mikage-ui/src/component/work.rs::window`
- `crates/mikage-ui/src/action.rs::available`

**`app.transcript.setup`** Show worktree setup as it happens.

Behaviour:

- While a thread's worktree is being added or set up, and after that has
  failed or been cancelled, `setup` stands at the end of the transcript. Its
  header reads `Setting up worktree…` beside the time since the first stage
  began, ticking each second, then `Worktree setup failed` or `Worktree setup
  cancelled` beside the time it took (`Opening checkout…` and `Checkout
  could not be opened` in a project's checkout). It goes when the worktree
  is ready, and runs again when a run sets a failed worktree up again
  (`app.retry`).
- Under a rule, one row per stage (`setup-stage-N`, `worktree.add`): `Fetch
  base branch`, `Check out files`, then each setup command as written. A
  finished stage has a check, the running one a spinner, a failed one a red
  cross, a cancelled one a bar and one that has not run a dashed circle. Each
  shows how long it took, in tenths of a second under ten seconds, and the
  running one counts up.
- `setup-tail`, under the running command, shows the last 4 lines it printed
  (`worktree.setup`), and goes when the command ends.
- After a failure, `setup-error` shows the message.
- `setup-cancel` (`Cancel`), and `Cancel worktree setup` in the palette, send
  `cancel-worktree` (`worktree.add`) while the worktree is being added or set
  up.

Verify: `--scene setup`, `--scene setup-cancelled` and `--scene setup-failed`; UI script against a
project whose `mikage.toml` has `setup = ["sleep 60"]`: create a thread, and
the tree shows `setup-stage-1`; tap `setup-cancel`, and `setup-header` reads
`Worktree setup cancelled`.

Coverage:

- `crates/mikage-ui/src/component/setup.rs::tail` (the tail is kept until the
  stage changes; the action is offered only while setup runs)

**`app.minimap`** Move between turns.

Behaviour:

- A thread with two or more prompts shows `minimap` at the left edge of the
  transcript: one tick per prompt (`turn-RUN`), centred, squeezed to fit when
  there are many. Background wake-ups and the results of delegated tasks have
  no tick. It is hidden below 768 wide, and when the transcript leaves less
  than 48 beside the column.
- The current turn's tick is drawn stronger. It is the turn last jumped to
  while its prompt is in view, else the last turn at the end of the
  transcript, else the last one whose prompt has reached the top.
- Hovering a tick opens `minimap-card` beside it with the prompt and the start
  of its reply. It stays while the pointer is over it.
- A tick, or `minimap-jump` in the card (both `Jump to message: PROMPT`),
  scrolls the prompt to 40 below the header, or as near as the end of the
  transcript allows, and stops following new output.
- `minimap-previous` (`Previous turn`) and `minimap-next` (`Next turn`) jump to
  the turn beside the card's and show it in the card; each is disabled at its
  end.
- `Previous turn` and `Next turn` in the palette (`app.palette`) move from the
  current turn. They have no key and are listed only when there is a turn to
  move to.

Verify: `--scene minimap`; UI script: `move` to a `turn-RUN`, tap it, then tap
`minimap-previous`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::turns`

**`app.rewind`** Edit from here.

Behaviour: `run-ID/edit` on an idle thread opens `rewind-dialog` (`Edit
from here?`) over a scrim. `rewind-cancel`, the scrim and Escape close it, and
it closes by itself when the turn is rewound elsewhere.
`rewind-keep` (`Revert and keep changes`) rewinds the thread to before the
run (`thread.rewind`), and `rewind-files` (`Revert files too`, shown only
when the run has a checkpoint and the thread has its own worktree that no side
chat may have changed, `thread.side-chat`, and no other thread is working in)
also restores
the worktree; either focuses
the composer, and once the thread is rewound puts the run's prompt and
attachments in the thread's draft, above what is already there. A refusal shows
as an error and leaves the draft alone. While the thread has a queued or
running run, the button shows `Interrupt the current turn before reverting
checkpoints.` in the banner instead, and in a settled thread `Un-settle the
thread first.`.

Verify: `--scene rewind`; UI script: send `baz` then `tool`, tap
`run-RUN/edit` and `rewind-files`; `composer` reads `tool`, the
transcript shows only `baz` and `bar`, and `foo` is gone.

Coverage:

- `tests/ui.rs::rewind`
- `crates/mikage-ui/src/demo/stage/tests.rs::rewind` (the browser demo reverts files)
- `crates/mikage-ui/src/state/tests.rs::edit` (the draft is kept, a refusal)
- `crates/mikage-ui/src/state/tests.rs::edit_settled`
- `crates/mikage-ui/src/state/tests.rs::rewind_dialog_closes_with_its_turn`
- `crates/mikage-ui/src/view/tests.rs::rewind_files` (not in a checkout, nor
  while another thread works in the worktree)

**`app.fork`** Fork from a response.

Behaviour: `run-ID/fork` (`Fork from this response`) on a finished run of
the selected thread, `Fork from last response` in the thread menu
(`app.thread-menu`) and the palette (`app.palette`), and `/fork` in the
composer (`app.composer.slash`) fork the thread (`thread.fork`) and select
the fork, unless by then you are elsewhere or typing in a dialog: the app
moves for the answer to a request (a fork, an opened project, an automation's
thread or `Run now`) only if you are where you asked for it. A fork's
transcript shows the inherited runs, then `forked-from` (`Forked from conversation`) with
`forked-from/open` (`Open source conversation`), then its own runs; the
source shows `fork-ID` (`Conversation fork`) with `fork-ID/open` (`Open
fork`) after the forked run. The browser demo forks in memory.

Verify: `--scene fork`, `--scene fork-source`; UI script: send `tool`, tap
`run-RUN/fork`; the selected thread is `foo fork` with `forked-from`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::thread_menu` (the menu item)
- `crates/mikage-ui/src/view/tests.rs::fork` (the button on a run with only tool
  calls)
- `crates/mikage-ui/src/state/tests.rs::visited` (the fork is selected only for a
  person who stayed)
- `crates/mikage-ui/src/view/tests.rs::builtins` (`/fork`)
- the lineage rows: none (scenes only)

**`app.side-chat`** Ask a side question beside a thread.

Behaviour:

- Sending `/side QUESTION` or `/btw QUESTION`, in any case, in a started thread
  sends `start-side-chat` (`thread.side-chat`) with the question and the
  composer's attachments, empties the composer and opens `side-chat` on the
  right when the server answers. The keyboard stays in the main composer.
  Without a question the pane opens with `side-composer` focused. When it fails,
  the banner reads `Could not start a side chat: ERROR` and the text comes back.
- The pane takes the right panel's place, width and `inspector-resize` edge (a
  sheet over the thread in a narrow window). It shows the side chat's own
  transcript (`side-transcript`, or `side-chat-empty` before the first message),
  with its approvals, questions, queued messages and `Stop`, and a composer
  whose `side-send` works like `send` (`app.composer.queue`). A paste there
  attaches as in the main composer, with the same previews and limits
  (`app.composer.attach`), to the side chat's own draft, which a refused send
  gives back and closing the pane keeps. It has no `attach` button and takes no
  drops. Review comments the side chat already has (`app.review-comment`) are
  listed there too: `comment-ID/remove` removes one, and pressing `comment-ID`
  selects the side chat to open its line. Typing `/` there opens the same
  `slash-menu` (`app.composer.slash`), whose commands act on the side chat:
  `/model` opens the picker (`app.picker`) above the pane's composer for the side
  chat's model, `/fork` forks the side chat and `/clear` starts its next message
  in a fresh session. `/side` and `/btw` are not offered in the pane, and there
  are no file mentions. An option of its question card, clicked or chosen with
  Option and its digit while the keyboard is in the pane, answers the side chat's
  question, and `Retry` there sends the prompt to the side chat again.
- `side-chat-open` (`Open in main view`) selects the side chat. `close-side-chat`,
  or Escape in the pane when there is no queued message being edited and no run
  to stop, closes the pane, keeps the thread, and shows the diff panel again if
  it was open. `toggle-panel` and opening a diff replace the pane with the diff
  panel.
- The app remembers each thread's pane until it quits. A side chat shown in the
  pane is marked read (`app.unread`).
- In the sidebar a side chat nests under its parent (`app.sidebar`). Its header
  in the main view has `open-parent` (`Open parent thread`), its transcript
  shows only its own runs, and `/side` there starts a side chat of its own. The
  browser demo answers side chats in memory.

Verify: `--scene side-chat`, `--scene side-chat-main`; UI script: send `wait`,
then `/side echo`; `side-chat` shows the answer while `run-ID/working` still
shows in the thread.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::side_chat` (started, failed, focused without a
  question, sent from the pane, closed, opened and back)
- `crates/mikage-ui/src/view/tests.rs::side_chat_commands` (the slash menu, and
  `/model`, `/fork` and `/clear` acting on the side chat, in the narrowest pane)
- `crates/mikage-ui/src/state/tests.rs::paste_beside` (an image and a large text
  attached to the side chat only, kept when it closes and after a refused send)
- `crates/mikage-ui/src/view/tests.rs::side_chat_comments` (its review comments,
  removed and opened from the pane)
- `crates/mikage-ui/src/view/tests.rs::side_chat_escape`
- `crates/mikage-ui/src/view/tests.rs::side_chat_targets` (an option clicked and
  by key, and `Retry`, with a question pending in the parent too)
- `crates/mikage-ui/src/demo/stage/tests.rs::side_chat`

**`app.details`** Show thread details.

Behaviour: `toggle-details` and `Toggle thread details` show `details`, a
sidebar 280 wide between the conversation and the diff panel, when the two have
at least 940 points between them. With less room (a smaller window, a wider
sidebar or the diff panel) `toggle-details` is dimmed, does nothing and reads
`Widen the window to show details`, and so do its palette row and its menu item,
so the saved choice never changes while it cannot show. Its bar takes the header's panel buttons. Under
`Workspace` and `Git`, `details-worktree` (with `Current checkout` beside the
folder in a project's checkout) reveals the worktree in Finder, `details-editor` opens it in the chosen installed editor (`Open in
NAME`; the editors of `app.editor`), `details-editors` chooses the
editor, `details-branch` (the worktree's branch, such as `mikage/fix-login`; `details-detached`,
`Detached HEAD`, on no branch) opens the branch picker once the worktree is
ready (`app.branches`) and, when the branch has an upstream, shows how many commits it is
ahead (`details-ahead`, `↑N`) and behind (`details-behind`, `↓N`), leaving out
a count of zero (`worktree.sync`), and `details-changes` (`Changes`, `Uncommitted` while
`git status` lists anything or nothing has changed, else `Committed`, `+N
−N`) toggles the diff panel. The `Git` section is left out until the thread has a
worktree: while its first one is being added or set up, and after that failed
or was cancelled. Once the worktree is ready, `details-commit` is
the first Git action that can run now, from the one table (`git_action.rs`)
that also builds the menu beside it and the buttons of the commit dialog
(`app.commit`). With uncommitted changes it reads `Commit, push & PR` when
the thread has a remote and no pull request, `Commit & push` with a remote
and `Commit` otherwise, and commits with a generated message
(`worktree.commit`, `worktree.pull-request`). With none it reads `Create
PR` once a commit was made and no pull request exists, else `Push` while the
branch is ahead of its upstream or the last commit was not pushed, which sends
`push` and commits nothing (`worktree.sync`). It never offers what the menu
refuses: a branch that is behind its upstream has no `Push`. Otherwise it
reads `Commit`, dimmed, with the help `Worktree
is clean. Make changes before committing.`. On the default branch there is no
pull request to offer, and committing first asks in `commit-dialog`:
`Commit to BRANCH?`, saying it goes straight to that branch and includes every
changed file, also ones the agent didn't touch. `commit-confirm` commits to
that branch only, and the question closes when the branch changes. In a project's checkout it also asks
while the default branch is unknown, and commits are off on a detached HEAD and
while another thread there has a queued or running run. While a commit runs it shows the
phase (`Generating commit message…`, `Committing…`, `Pushing…`,
`Generating PR content…`, `Creating pull request…`) with the help `Git
action in progress.`. `details-commit-options` (`Git action options`)
opens `git-menu`: `git-commit` (`Commit…`, which opens the commit dialog,
`app.commit`), then `git-commit-branch` (`Commit on
new branch…`, which asks for the branch's name, `app.branches`) and, with a
remote, `git-push` (`Push`, which pushes the
commits there are and commits nothing) and `git-pull` (`Pull`), and, where a
pull request can be opened, `commit-changes-pr` (`Commit, push & PR`) with
uncommitted changes, else `git-pr` (`Create PR`), which commits nothing. An
item that cannot run is
dimmed and says why under its name: `Git action in progress.`; in a settled
thread `Un-settle the thread first.`; for the commit
items `Worktree is clean. Make changes before committing.` or what blocks the
checkout, and for `Commit on new branch…` also `A run is queued or running in
this worktree. Switch branches when it finishes.`; for Push `Detached HEAD: check out a branch before pushing.`, `Branch
is behind upstream. Pull or rebase before pushing.` or `No local commits to
push.`; for Pull `Detached HEAD: check out a branch before pulling.`, `Current
branch has no upstream configured. Push with upstream first.`, `Commit or
discard your changes before pulling.`, `Branch has diverged from upstream.
Rebase or merge first.` or `A run is queued or running in this worktree. Pull when
it finishes.`. A click outside or Escape closes the menu, and so does anything
that hides details (the toggle, a narrower window, a wider or maximized panel):
a menu that is not drawn takes no keys. Push on the default
branch asks `Push BRANCH?` first, as a commit there does. While a pull runs the
row reads `Pulling…`. A thread's pull
request shows as `details-pull-request` (`#N TITLE`), which opens its URL.
Once its status is known (`worktree.pull-request-status`),
`details-pull-request-state` at the end of the row reads `Open`, `Draft`,
`Merged` or `Closed`, and while it is open or a draft
`details-pull-request-status` under it reads its checks
(`details-pull-request-checks`: `N failing` in the danger colour, else `N
pending`, else `N passing`, with every count in its help) and its review
(`details-pull-request-review`: `Approved`, `Changes requested` or `Review
required`). Selecting the thread, focusing the window and showing the details
read the status again.
A failed commit shows its message under the row (`details-commit-failure`).
At the bottom, `details-machine` names the machine the server runs on and shows
`details-cpu` (`N% of N cores`), `details-memory` and `details-disk` (`USED of
TOTAL`) over bars; memory and disk turn red from 90%. The app asks for them
(`server.machine`) every 2 seconds while the sidebar is on, and hides them when
the request fails or the connection drops.

Verify: UI script: click `toggle-details` then `details-changes`; the tree shows
`inspector`. `--scene demo` shows the branch and `Commit, push & PR` rows,
`--scene commit-generating` shows `Generating commit message…`, `--scene
pull-request` shows `#128 Add a sidebar shortcut`, `Open`, `3 passing` and
`Approved` (`--scene pull-request-draft` a draft with `2 failing` and `Changes
requested`, `--scene pull-request-merged` only `Merged`), `--scene checkout`,
`checkout-commit` and `checkout-shared` show a thread in the project's checkout, `--scene push-failed` shows
the error under `Push` and `--scene machine` shows a full memory and disk; clicking `details-commit`
in the web demo (`MIKAGE_DEMO=1`) turns `Uncommitted` into `Committed` and
shows the pull request with `3 pending`, which become `3 passing` when the
details are hidden and shown again.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::commit`
- `crates/mikage-ui/src/view/tests.rs::commit_in_checkout`
- `crates/mikage-ui/src/view/tests.rs::git_options` (the button pushes when the menu
  would, and not while the branch is behind)
- `crates/mikage-ui/src/view/tests.rs::details` (hidden and its toggle dimmed when too narrow; showing it
  reads a pull request's status again; no `Git` section before the first
  worktree)
- `crates/mikage-ui/src/state/tests.rs::sample`
- `crates/mikage-ui/src/demo/stage/tests.rs::script`

**`app.branches`** Switch and create branches from thread details.

Behaviour: `details-branch` (`app.details`) opens `branch-menu` under the row
with `branch-search` (`Search branches…`) focused, and asks for the thread's
branches (`worktree.switch`): `Loading branches…` meanwhile, `Branches could
not be listed.` when that fails. Each branch is a row `branch-row-NAME`: the
current one first (`current`), then the default one (`default`), then the rest,
newest commit first; one checked out in another worktree is dimmed
(`worktree`, with the help `Checked out in another worktree`). Typing filters
the rows without regard to case, a space also matching `-`. Up and Down move
the highlight and Enter chooses it, as a click does. The current branch closes
the menu; another sends `switch-branch`, and the menu reads `Switching to
NAME…` until the answer closes it. A refusal shows as an error and leaves the
menu open. `branch-name` (`Create branch…`), the last row, turns the field
into `New branch name`; once a name is typed, there or in the search,
that no branch has, `branch-create` (`Create branch “NAME”`) sends
`create-branch` (`Creating NAME…`). NAME is what was typed with every run of
spaces as one `-`; a name a branch already has reads `A branch named “NAME”
already exists.` instead, and choosing a name Git does not allow sends nothing
and says `` `NAME` is not a valid branch name `` in `branch-status` until the
text changes. `git-commit-branch` (`Commit on new branch…`) in the
Git options menu opens the same field, where `branch-create` reads `Commit on
“NAME”`: when the answer to that `create-branch` arrives, the app sends
`commit {branch: NAME, publish: commit}`, which commits only while the worktree
is still on it (`worktree.commit`), also when the menu was closed or another
thread selected meanwhile; the answer to any other switch is ignored. While
switching is refused (`worktree.switch`) the rows are dimmed and `branch-status` says why. A click
outside or Escape closes the menu, and so does anything that hides details
(`app.details`): a menu that is not drawn takes no keys.

Verify: `--scene branches` shows the menu; in the web demo (`MIKAGE_DEMO=1`),
select `Write release notes`, click `details-branch`, type `split` and press
Enter: the row reads `split-view`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::switch_branch` (a running run, hidden
  details, the keys, a refusal, a name Git does not allow, a commit on a new
  branch, and a late answer to another switch)
- `crates/mikage-ui/src/view/tests.rs::commit_on_new_branch_without_its_menu`
- `crates/mikage-ui/src/branch_picker.rs::choices` (order, filter, names)

**`app.commit`** Review the files and the message before committing.

Behaviour: `git-commit` (`Commit…`) in the Git options menu (`app.details`)
opens `commit-changes-dialog` (`Commit changes`) with `commit-message`
(`Leave empty to auto-generate`) focused. `commit-summary` names the folder and
the branch (`(detached HEAD)` on none); on the default branch it adds `Default
branch` and `This commits straight to BRANCH.`, and no second question follows.
The app asks for the uncommitted changes (`diff {scope: uncommitted}`,
`worktree.diff`): `Loading changed files…` meanwhile, `Changed files could
not be listed.` with `commit-files-retry` (`Retry`) when that fails. Each file
is a row `commit-file-PATH` with a checkbox and its `+N −N`; a click leaves it
out (`Excluded`) or takes it back in. A rename is two rows, the old path and
the new one. `commit-files` (`Files`) above them takes all in or out and shows
the `+N −N` of the chosen files, with `(N of M)` once some are left out.
`commit-changes-commit` (`Commit`), with a remote `commit-changes-push`
(`Commit & push`) and, where a pull request can be opened, `commit-changes-pr`
(`Commit, push & PR`) send `commit` (`worktree.commit`,
`worktree.pull-request`) with the branch shown, the message unless it is
blank, and `files` as they are ticked, so a file written after the list was
read is not in the commit. `Commit` is the filled one, and ⌘↩ in the message
sends it: nothing leaves the machine unless one of the other two is pressed.
They are dimmed until the files are listed, while none is chosen and while a
git action runs. The dialog closes when the server accepts the commit; when it
refuses, `commit-changes-error` shows the refusal under the message and the
dialog keeps its files and message. Cancel, Escape or a click outside closes
it and drops the message. Another thread opening, from the sidebar, a link or a
notification, or the worktree changing branch also closes it, but keeps the
message for the thread's next `Commit…` until the server accepts a commit of
that thread, the thread is deleted or the app quits.

Verify: `--scene commit` shows the dialog with one file left out, `--scene
commit-default` the default branch; in the web demo (`MIKAGE_DEMO=1`), click
`details-commit-options`, `git-commit`, a file and `commit-changes-commit`:
`details-changes` still reads `Uncommitted`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::commit` (a failed listing, a file left out, a
  refusal, ⌘↩ commits only)
- `crates/mikage-ui/src/view/tests.rs::commit_in_checkout` (the default branch)
- `crates/mikage-ui/src/view/tests.rs::arrivals` (the message kept, and dropped)

**`app.editor`** Open a file in an editor at its line.

Behaviour: The app offers the editors whose `.app` bundle is in
`~/Applications`, `/Applications` or the system folders, in this order:
Cursor, Trae, Kiro, VS Code, VS Code Insiders, VSCodium, Zed, Antigravity,
Devin, IntelliJ IDEA, Aqua, CLion, DataGrip, DataSpell, GoLand, PhpStorm,
PyCharm, Rider, RubyMine, RustRover, WebStorm, Xcode and Finder. The first one
installed is used until another is chosen (`app.settings`, `app.details`).
The app looks for them when it starts; a scene offers Zed and Finder whatever
the machine has, and a test only the editors it names.

A file link with a position (`src/main.rs:120:7` in a reply,
`app.transcript`; a path in the terminal, `app.terminal`) opens the file at
that line and column. Each editor takes the position through the command-line
tool inside its bundle, run directly with the path and the numbers as separate
arguments, never through a shell:

| Editor | Arguments |
| --- | --- |
| Cursor | `--classic --goto PATH:LINE:COLUMN` |
| Trae, Kiro, VS Code, VS Code Insiders, VSCodium, Antigravity, Devin | `--goto PATH:LINE:COLUMN` |
| Zed | `PATH:LINE:COLUMN` |
| The JetBrains editors | `WORKTREE --line LINE --column COLUMN-1 PATH` |
| Xcode | `--line LINE PATH` |
| Finder | none |

A link without a column leaves it out. The JetBrains editors count columns
from 0 and get the worktree only for a file inside it; Xcode takes no column.
Without a position, for a folder, for Finder, when the bundle has no such
tool, and for the `--goto` editors when the path contains a colon, the editor
opens the file or folder with `open -a BUNDLE PATH`.

Verify: with `HOME` set to a directory whose
`Applications/Zed.app/Contents/MacOS/cli` is a script that
writes its arguments to a file, `--scene reading` and a tap on the `store.rs`
link write `WORKTREE/crates/mikage-storage/src/store.rs:42`.

Coverage:

- `crates/mikage-ui/src/editor.rs::launch` (every way to pass a position, and
  the fallbacks)
- `crates/mikage-ui/src/editor.rs::bundle`
- `crates/mikage-ui/src/location.rs::parse`
- `crates/mikage-ui/src/state/tests.rs::locate`

**`app.inspector`** Review the diff.

Behaviour: ⌘D, `toggle-panel` (shown while the panel is hidden) and
`details-changes` toggle `inspector` for the selected thread, showing it
reopens the Diff tab unless a file is in front (`app.file`); its `close-inspector` hides it. Its bar holds the
`inspector-tab` tab (`Diff`), whose glyph turns into `inspector-tab-close`
(`Close Diff`) on hover, the viewed file's tab when there is one (`app.file`), and `inspector-add` (`Add panel surface`), a menu of
`Terminal` (T), `Diff` (D) and `Files` (F). With every tab closed the panel shows
`inspector-launcher`, `Open a surface` over `inspector-launch-terminal`,
`inspector-launch-diff` and `inspector-launch-files` with their keys; T, D and F work while nothing editable
has focus. Terminal shows the terminal drawer (starting a terminal when it has
none) and focuses it; Diff reopens the tab; Files opens `Go to file` (`app.file`). While the panel is open its bar,
not the header, holds `toggle-terminal`, and `inspector-maximize` (`Maximize panel`, then `Restore
panel size`) widens it over the conversation, leaving the sidebar. While it
covers the conversation, at full size or in a narrow window, Escape restores or
hides it instead of stopping the run, and the keys that answer approvals and
questions do nothing. Dragging
`inspector-resize`, its left edge, sets its width from 360 up to 70% of the
window, leaving the conversation at least 360 (540 by default). It fetches `diff.files` when shown, when the
selection changes, when the thread's changes change and on
`inspector-refresh`, and refetches a turn when the thread is rewound or a run
records its end checkpoint. The `inspector-toolbar` shows `inspector-scope` (a
menu of `Changes`, `Uncommitted`, `Latest turn` and a `Turn` submenu of
`Turn N · TIME` for each of the thread's turns with an end checkpoint, newest
first, disabled when there are none; `Tool call` while showing one call's
edits), then, for `Changes`, `vs` and `inspector-base` (a
menu of `Automatic`, the thread's base, and the project's branches and
remotes), the shown diff's `+A -D` (`inspector-stat`), `inspector-refresh`,
`inspector-expand` (`Expand all files` while every file is collapsed, else
`Collapse all files`), `inspector-stacked` and `inspector-split`,
`inspector-wrap` (on by default), `inspector-whitespace` (`Show whitespace
changes` while whitespace is ignored, the default), `inspector-tests` (`Hide
test files`, then `Show N hidden test files`; only when the diff has test
files) and `inspector-tree` (`Show file tree`, then `Hide file tree`); a panel
too narrow for one row wraps the controls onto a second. Changing the scope, base or
whitespace refetches `diff.files` with those `options`; a response for other
options is dropped. The scope is kept per thread in `settings.json`; picking
`Changes`, `Uncommitted` or `Latest turn` also makes it the default for
threads without one. `Latest turn` shows the newest turn, a `Turn N` whose
run was rewound falls back to `Latest turn`, and a vanished tool call to
`Changes`. A tool call's diff is built from its edits in the app, with paths
relative to the worktree and every file expanded. `inspector-files` lists each file as a `change-PATH` row (chevron,
`change-PATH/status`, the path `change-PATH/open` (shortened from the start, so files of one name differ), `change-PATH/copy`, `+N -N`), the status a file-plus for an added
file (`Added`), a file-minus for a deleted one (`Deleted`) and a file-diff
otherwise (`Modified`), collapsed by default; pressing it toggles its hunks, and
a file stays expanded across refreshes of the same thread. Unchanged lines fold
to `N unmodified lines`; binary files read `Binary file not shown`; a diff
without files reads `No net changes in this selection.` and `Latest turn`
without turns `No completed turns yet.` (`inspector-empty`). Until the first
response for the thread and options arrives `inspector-loading` reads
`Loading changes…`, `Loading uncommitted changes…`, `Loading checkpoint
diff…` or `Loading tool call diff…`; a failed fetch shows its error in red
(`inspector-error`) above the files. Pressing a file's path opens it in the
preferred editor, or reveals it in Finder when there is none (`app.editor`);
`change-PATH/copy` (`Copy path`, then `Copied`) copies the path relative to
the worktree; right-clicking the row offers `Open in EDITOR` (with an editor),
`Reveal in Finder`, `Copy path` (absolute) and `Copy relative path`.
`inspector-tests` hides tests and test data: a file in a `test`, `tests`,
`spec`, `specs`, `e2e`, `evals`, `cypress`, `__tests__`, `fixtures`,
`mocks`, `stubs`, `fakes`, `testdata` or `__snapshots__` directory, or
named like one (`foo.test.ts`, `foo_test.go`, `test_foo.py`,
`FooTest.java`, `foo.mock.ts`, `MockFoo.kt`, `foo.snap`); a lockfile or
generated file is never one. The file a link asked for stays shown,
`inspector-stat` still counts every file, and when no other file is left
`inspector-hidden` reads `N test files hidden` beside
`inspector-show-tests` (`Show test files`). `inspector-tree` shows
`inspector-tree-pane` at the right of the patches, 40% of the panel's width
between 160 and 280: `Files`, the number of shown files
(`inspector-tree-count`), `inspector-tree-fold` (`Collapse all folders`,
then `Expand all folders`) and the files as a tree, folders first and open,
a chain of single folders joined into one row, each file with its status
glyph. Pressing a file expands it in the patches and scrolls to it; a folder
closed by hand stays closed across refreshes of the same thread. Both toggles
are kept in `settings.json` (`test-files`, `file-tree`). ⌘F with the focus
in the panel finds in the diff (`app.find`). In a project's checkout
`inspector-checkout`, under the toolbar, says that the scope holds every change
there, also ones the agent didn't make.

Verify: `--scene inspector`, `--scene file-tree`, `--scene launcher`, `--scene turn`, `--scene tool-diff`,
`--scene no-turns`, `--scene diff-error`; UI script: tap `inspector-scope`
and pick `uncommitted`, tap `inspector-split`, `inspector-expand` and
`change-PATH`, then snap; on `--scene file-tree`, tap `inspector-tests`, then
a file in the tree.

Coverage:

- `crates/mikage-ui/src/diff_panel.rs::load`
- `crates/mikage-ui/src/preferences.rs::pick`
- `crates/mikage-ui/src/preferences.rs::load`
- `crates/mikage-ui/src/state/tests.rs::diff_source`
- `crates/mikage-ui/src/state/tests.rs::persist`
- `crates/mikage-ui/src/diff_panel.rs::toggle_all`
- `crates/mikage-ui/src/diff_panel.rs::test_files`
- `crates/mikage-ui/src/file_kind.rs::of`
- `crates/mikage-ui/src/view/tests.rs::diff_tools`
- `crates/mikage-ui/src/state/tests.rs::branches`
- `crates/mikage-ui/src/state/tests.rs::compare`
- `crates/mikage-ui/src/view/tests.rs::inspector`
- `crates/mikage-ui/src/view/tests.rs::launcher`
- `crates/mikage-ui/src/view/tests.rs::layers` (keys while it covers the
  conversation)
- `crates/mikage-ui/src/view/tests.rs::maximize`
- `crates/mikage-ui/src/view/tests.rs::resize`
- `crates/mikage-ui/src/state/tests.rs::resize`

**`app.review-comment`** Comment on lines of the diff and send the comments.

Behaviour:

- In `inspector-files`, in every scope, stacked or split, pointing at a line
  shows `plus` in its gutter. Pressing it or the line's number, dragging over
  several numbers, or a Shift-click selects lines and opens `review-box` under
  the last of them: `review-comment` (`Add a comment…`), `⌘↩ to add`,
  `review-box/cancel` (`Cancel`) and `review-box/save` (`Comment`, dimmed while
  the comment is blank). ⌘Enter or `Comment` saves, Enter adds a line, and
  Escape or `Cancel` discards what was written.
- With the diff focused, Up and Down move a line cursor, Shift with them selects
  lines, Enter opens the box for the selection, or for the cursor's line, and
  Escape clears the selection.
- There is one box at a time. Selecting other lines moves an empty box there;
  a box with unsaved words stays where it is and takes the focus back.
- A saved comment is a `note-ID` card under its last line. Pressing it edits it
  in the box, and `note-ID/remove`, shown on hover, removes it.
- The composer lists each saved comment above the text, after the attached files
  (`comment-ID`): the file's name and `L41 to L43`, `L2` for one line, with
  ` (before)` when none of the lines was added and some were removed, or when
  unchanged lines were picked on the old side. `comment-ID/remove` removes it.
  Pressing the row opens the diff in the comment's scope, with its file
  expanded, at the comment.
- Lines of a file in the file viewer take comments the same way
  (`app.file`). Such a comment belongs to the file, not to a scope: it shows
  whenever that file is viewed, its row opens the file at the comment, and it
  is sent with the quoted lines as they are, in a block named for the file's
  extension (`text` without one).
- Comments and the box belong to the thread's draft (`app.composer.draft`): both
  survive switching threads, and saved comments survive quitting. A comment
  shows in the scope it was made in; for `Latest turn` that is the turn shown.
- When the diff changes, each comment and the box move to the nearest place
  that holds exactly the lines they quote. An added line that is now
  unchanged still matches; a removed line matches only a removed line. A
  comment whose lines are gone leaves the diff, keeps its row and its quote, and
  is still sent. A box whose lines are gone, or whose scope is not shown, moves
  above the files under its file's name and lines, keeps its text and focus, and
  can still be saved.
- Sending puts each comment after the text, a blank line apart
  (`mikage-prompts`, `review-comment.txt`): `Review comment on PATH, LINES:`, the
  quoted lines as a `diff` block, fenced with more backticks than they contain,
  then the comment. Comments can be sent without text. An open box is not sent
  and stays open. A prompt that is rejected, recalled, edited in the queue or
  rewound comes back with its comments as text.
- An answer to a question leaves the comments out, and their rows stay. While a
  queued message is edited (`app.composer.queue`) they are neither listed nor
  part of the edit, and `editing` reads `Comments wait for the next message`.
- Saved comments count as something to send, as text and attachments do, so
  `send` is on and Escape does not stop the run (`app.stop`). An open box does
  not.

Verify: `--scene review`; UI script: press ⌘D, tap `change-PATH`, tap a line's
`nn`, type `foo`, press ⌘Enter, tap `composer`, press Enter; `t show` prints
the quoted line and `foo`.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::review` (select, write through a refresh that
  removes and then moves the line, save, send alone)
- `crates/mikage-ui/src/quote.rs::new` (lines, labels and quotes, stacked and
  split)
- `crates/mikage-ui/src/quote.rs::place` (lines that moved or are gone)
- `crates/mikage-ui/src/review_comment.rs::display` (the prompt, with backticks
  in the code, and for a line of a file)
- `crates/mikage-ui/src/state/tests.rs::persist_drafts` (comments survive a relaunch)
- `crates/mikage-ui/src/state/tests.rs::question` (an answer leaves them out)
- `crates/mikage-ui/src/view/tests.rs::edit_queued` (an edit leaves them out)
- `crates/mikage-ui/src/view/tests.rs::escape` (a comment and an open box)

**`app.file`** Go to a file and read it in the right panel.

Behaviour:

- ⌘P, `Go to file` in the palette (`app.palette`) or the Thread menu, and
  `Files` (F) in the panel's launcher and `inspector-add` open the palette's
  `Go to file` page for the selected thread: `palette-input` reads `Search
  files...` and the rows, under `palette-group-Files`, are the worktree's
  files (`project.files`, fetched each time the page opens), a file's name
  with its folder beside it, at most 50, narrowed and ranked as `@` mentions
  are. `palette-note` reads `Searching workspace files...` until they arrive,
  `No files found.` for an empty worktree, `No matching files.` and, when the
  listing fails, `Could not list files.`
- Choosing a file shows the right panel with the file in front, as a tab
  beside `Diff`: `inspector-tab-file` (the file's name), whose glyph turns
  into `inspector-tab-file-close` (`Close NAME`) on hover. Pressing a tab
  brings it to the front; there is one file tab, and going to another file
  replaces it. The tab shows only in the thread the file was opened in.
- The file is read with `project.file` when it is opened, whenever the panel
  refreshes the diff (`app.inspector`: the panel is shown, the thread's
  changes change) and on `file-retry`. `file-loading` reads `Loading file…`
  until the first answer; a failure shows its error in red over `file-retry`
  (`Try again`).
- `file-toolbar` holds the path relative to the worktree (`file-path`,
  shortened in the middle; right-click offers what a changed file's row does,
  `app.inspector`), `file-copy` (`Copy path`, then `Copied`), `file-meta`
  (`N lines · SIZE`), for Markdown (`.md`, `.mdx`, `.markdown`, `.mdown`,
  `.mkd`) `file-render` (`Show rendered markdown`, then `Show markdown
  source`), `file-wrap` (`Disable word wrap`, then `Enable word wrap`; the
  diff's setting) and `file-open` (`Open in EDITOR`, or `Reveal in Finder`
  without one), which opens the file in the editor at the first line in view
  (`app.editor`).
- The text shows with line numbers and syntax colours by the file's
  extension, and is read-only. Rendered Markdown (`file-preview`) draws as an
  answer does, without line numbers; the choice lasts while the app runs.
- A file longer than 1 MiB shows its start under `file-truncated` (`Showing
  the first SHOWN of SIZE.`). One that is not text reads `No preview for this
  file` over `This file is not UTF-8 text. Open it in another app to view
  its contents.` (`file-binary`), and an empty one `This file is empty.`
  (`file-empty`).
- Lines take review comments as the diff's do (`app.review-comment`): the
  gutter's `plus`, a line's number, a drag or a Shift-click open `review-box`,
  a saved comment is a `note-ID` card under its line and a `comment-ID` row
  in the composer (`NAME L8`), and pressing that row opens the file at the
  comment.
- A link to a file in an answer still opens the editor; its right-click menu
  has `View in mikage`, which opens the file here, scrolled to the link's line
  with the line selected until other lines are.

Verify: `--scene file`, `--scene file-preview`; UI script on the demo: ⌘P,
type `side`, Enter, tap a line's `n`, type `foo`, press ⌘Enter.

Coverage:

- `crates/mikage-ui/src/view/tests.rs::file` (⌘P, the listing, a failed read and
  `Try again`, a cut file, a comment on a line, rendered Markdown, the tabs)
- `crates/mikage-ui/src/view/tests.rs::file_link` (`View in mikage`)
- `crates/mikage-ui/src/file_panel.rs::load`
- `crates/mikage-orchestration/src/worktree_path.rs::load`

**`app.terminal`** Run a shell in the thread's worktree.

Behaviour: ⌘J and `toggle-terminal` show or hide the selected thread's
`terminal-drawer` below the composer, opening `Terminal 1` the first time. Each
terminal is a login shell on a pty in the thread's worktree, kept per thread
while the app runs (a thread whose worktree is gone, such as a settled one,
opens none and shows `` failed to start a shell in `PATH`: no such
directory ``) and emulated by libghostty-vt, which also answers the shell's
terminal queries; scenes show a canned session, and the web demo, which has no
emulator, an empty one. The drawer is 280 tall, resizable by `terminal-resize`
between 180 and 75% of the window. With the terminal focused, ⌘D splits side by
side and ⇧⌘D stacked (at most 4 per group), ⌘N opens a terminal in a new group
and ⌘W closes the active one, and ⌘F finds in it (`app.find`); other keys and pastes go to the shell, and wait there without holding up the
app while a program is not reading. With one
terminal the `terminal-toolbar` floats top right; with more, `terminal-list`
lists groups (`Single`, `Side by side` or `Stacked`) and `terminal-tab-N` rows
whose icon closes them. A shell that exits closes its terminal; closing the last
hides the drawer. Closing a terminal whose shell runs a foreground job asks
`close-terminal-dialog` (`Close terminal “Terminal N”?`, Cancel or Confirm;
Escape cancels); an idle shell closes at once. Deleting a thread ends its
shells, and so does settling one once its worktree is gone; a worktree that is
kept (`worktree.remove`) keeps them.
Quitting the app while any thread's shell runs a foreground job asks
`quit-dialog` (`Quit and stop N terminal jobs?`, `quit-confirm` or
`quit-cancel`), which closes by itself once none runs. Logging out or shutting
down does not ask, and a restart to update asks on its own
(`app.settings.about`).

The wheel and trackpad scroll through at least the last 1,000 lines, holding the
view while output arrives; in full-screen programs they send arrow keys. Output
that arrives while scrolled up shows `terminal-jump-N` (`Jump to bottom`), and
typing or pasting returns to the bottom. Dragging selects (double click a word,
triple click a line, past an edge scrolls), ⌘C copies the selection, and a right
click offers Add to chat, Copy, Paste and Clear. Add to chat puts the
selection above the draft as a fenced code block and focuses the composer. Hovering a URL, an OSC 8 hyperlink, or a
path that exists relative to the worktree (`path`, `path:line`,
`path:line:col`), underlines it; clicking opens the URL in the browser or the
file in the preferred editor, at the line and column (`app.editor`).

Verify: `--scene terminal`, `--scene terminal-split`,
`--scene terminal-scrollback` (scrolled up with a selection, a hovered link and
`Jump to bottom`) and `--scene terminal-close`; UI script against a live
server: tap `thread-ID`, ⌘J, type a command and Enter, ⌘D, then snap.

Coverage:

- `crates/mikage-ui/src/drawer.rs::close`
- `crates/mikage-ui/src/drawer.rs::split`
- `crates/mikage-ui/src/drawers.rs::retire` (a settled thread, its worktree kept
  and gone)
- `crates/mikage-ui/src/hyperlink.rs::detect`
- `crates/mikage-ui/src/terminal.rs::busy` (a program that does not read)
- `crates/mikage-ui/src/terminal.rs::clear`
- `crates/mikage-ui/src/terminal.rs::resize`
- `crates/mikage-ui/src/terminal.rs::spawn`
- `crates/mikage-ui/src/terminal.rs::encode`
- `crates/mikage-ui/src/terminal.rs::scroll`
- `crates/mikage-ui/src/terminal.rs::link_at`
- `crates/mikage-ui/src/terminal.rs::render`
- `crates/mikage-ui/src/terminal.rs::point_at`
- `crates/mikage-ui/src/terminal.rs::select`
- `crates/mikage-ui/src/terminal.rs::selected`
- `crates/mikage-ui/src/view/tests.rs::terminal`
- `crates/mikage-ui/src/view/tests.rs::terminal_chat`
- `crates/mikage-ui/src/view/tests.rs::terminal_close`
- `crates/mikage-ui/src/view/tests.rs::terminal_jobs` (quitting and restarting
  while a shell runs a job)
- `tests/ui.rs::terminal` (also a quit while a job runs)

**`app.inbox`** Triage everything that needs you in one place.

Behaviour:

- ⌘I and the sidebar's `inbox` row open `inbox` with lanes `inbox-lane-0`
  (Needs you), `inbox-lane-1` (Working) and `inbox-lane-2` (Recent, threads
  finished in the last 24 hours), rows `inbox-ID`, and the hint `inbox-hint`: `j k move · ↩ allow once · ⌘↩ always ·
  ⌘⌫ reject · o open`. With nothing to show it reads `All quiet.` with
  `quiet-new-thread`.
- The approval of the waiting row under the cursor is shown inline and answered
  with the `app.approval` keys. Snoozed and archived threads are not listed,
  so the cursor and the keys never reach one. j and k move the cursor, o opens the thread;
  clicking a waiting row moves the cursor, clicking another row opens it. The
  cursor stays on its thread when another starts waiting, and moves to the next
  older one, else the oldest, when its thread stops waiting.
- The header shows `Inbox` and `inbox-summary` (`N working · N waiting`).

Verify: `--scene inbox`; UI script: ⌘I, j, Enter.

Coverage:

- `crates/mikage-ui/src/component/approval.rs::subject_in_inbox` (paths are
  relative to the thread's worktree)
- `crates/mikage-ui/src/view/tests.rs::inbox` (a snoozed thread is out of reach)
- `crates/mikage-ui/src/view/tests.rs::nav` (`inbox`)
- `crates/mikage-ui/src/state/tests.rs::cursor` (the cursor stays on its thread)

**`app.unread`** Mark answers read.

Behaviour: while the window is focused and connected, selecting a thread whose
newest finished run is unread sends `view-thread` (`thread.view`) once per run;
its status word then clears. Reconnecting with such a thread selected, such as
one whose run failed with `server restarted`, does the same.

`Mark unread`, in the thread menu (`app.thread-menu`), the palette and the menu
bar's Thread menu, sends `mark-unread` (`thread.view`). It is offered for a
thread that is idle and whose answer has been read. The thread shows `New
answer` again, and when it is the open one it stays unread until it is opened
again.

Verify: UI script: let a run finish while another thread is selected, then click
`thread-ID`; `t list --json` shows `viewed`. Then tap `crumb-title` and
`menu-pick` `unread`; `viewed` is gone.

Coverage:

- `crates/mikage-ui/src/state/tests.rs::unread` (on connect)
- `crates/mikage-ui/src/view/tests.rs::thread_menu` (`Mark unread`, and reading the
  thread again by reopening it)
- `crates/mikage-protocol/src/state/tests.rs::unread` (the server side,
  `thread.view`)

**`app.notify`** Notify when a thread finishes, fails or needs you.

Behaviour:

- `Thread notifications` in Settings, under General (`notifications`), picks
  Off (the default), Notifications only, Sound only or Notifications with sound,
  for this device (`app.settings`). Picking one with notifications first asks
  the system for permission. When that is refused the choice stays as it was and
  the row reads `Allow notifications in your system settings, then choose this
  option again. Sound only is still available.`, or `Notifications are
  unavailable on this system. Sound only is still available.` where the app
  cannot post any (outside an app bundle on macOS, without a notification server
  on Linux). The next pick clears it. An answer applies only to the pick that
  asked: choosing another mode while the system asks keeps that choice.
- Live events alert: an approval in any thread (`Needs approval: TITLE`, or
  `Input needed: TITLE` for a question); the first non-blank line of the answer
  (up to 140 characters, or `Finished`) when the run of a root thread or a side
  chat completes, but not when it was cancelled; `Failed: MESSAGE` when such a
  run fails and `Usage limit reached: MESSAGE` when it hits a usage limit.
- With notifications, an alert that arrives while the window is not focused
  posts a silent system notification titled with the thread's title. Clicking it
  opens its thread the way a link does (`app.links`); a thread that is gone
  leaves ``mikage has no thread `ID` `` in the notice.
- With sound, every alert plays a system sound, focused or not: one for a
  completed run and another for the rest (Glass and Ping from
  `/System/Library/Sounds` on macOS; `complete` and `message-new-instant` from
  the freedesktop sound theme elsewhere). A sound that is still playing is not
  started again. Scenes, headless runs and the web demo play nothing.
- The dock badge shows the number of threads with a pending approval, without the
  snoozed and archived ones, like the Inbox, and clears at zero, whatever the
  mode.

Verify: unit; UI script: ⌘,, tap `notifications`, `menu-pick` `sound`, and
`settings.json` reads `"notifications": "sound"`. The badge, notifications and
sounds need a real window.

Coverage:

- `crates/mikage-ui/src/alert.rs::new`
- `crates/mikage-ui/src/state/tests.rs::alerts` (each mode, focused and not; a
  refused permission, and a granted one that arrives after another pick)
- `crates/mikage-ui/src/view/tests.rs::settings` (picking a mode)
- `crates/mikage-ui/src/state/tests.rs::threads` (attention count)
