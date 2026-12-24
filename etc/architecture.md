Architecture
============

One process, `mikage serve`, owns everything that lasts. Clients (the desktop
app and the CLI) hold a copy of the state, rebuilt from the same log, and send
commands back.

```mermaid
flowchart LR
  app["Desktop app<br/>(Rune)"] -- "WebSocket<br/>commands, events" --> server
  cli["mikage CLI"] -- WebSocket --> server
  subgraph serve["mikage serve"]
    server["Server<br/>token, handshake"] --> orchestrator["Orchestrator<br/>only writer"]
    orchestrator --> store[("Store<br/>redb: log, receipts, outbox")]
    orchestrator --> drivers["Drivers<br/>ACP, pi"]
    mcp["MCP listener<br/>token per session"] --> orchestrator
  end
  drivers --> harness["Harness processes<br/>Claude Code, Codex, pi, ..."]
  harness -- "MCP tools" --> mcp
  orchestrator --> git["git worktrees<br/>and checkpoints"]
```

The rules this design keeps are listed, with what enforces each, under
Invariants in [AGENTS.md](../AGENTS.md). This page explains how the parts fit.

The event log
-------------

Every change is an `Event` (`crates/mikage-protocol/src/event.rs`): a project
opened, a run queued, an item streamed, an approval answered. `Store::commit`
appends events in one redb write transaction together with the effects they cause
and the command's receipt, then applies them to `State`. `State::apply` is
pure: it either applies an event or rejects it and changes nothing, and a
rejected event is never stored.

Clients subscribe from a sequence number, replay the log, then follow it live.
The app runs the same `State` type, so the app and the server can never
disagree about what the log means. A subscriber that falls 1024 events behind is
dropped and resubscribes after the last sequence it applied.

Commands, receipts and effects
------------------------------

A client or an agent's tool sends a `Command`. The orchestrator gives it a
`CommandId`, validates it and commits the resulting events. A tool that may
retry sends the same id each time: its receipt is committed with the events, so
a retry answers the same response instead of acting twice.

Work outside the database (adding a worktree, starting a turn, committing) is
an `Effect` written to the outbox in the same transaction. A worker runs
effects first in, first out per thread, records their outcome as events, and
retries only failed effects that are safe to retry. Because effects are durable,
work queued before a crash still runs after a restart, and an effect that was
running when the server stopped runs again.

Threads, runs and sessions
--------------------------

- A **project** is a git repository. The scratch project, `No project`, is a
  repository mikage creates in its data directory.
- A **thread** belongs to a project, gets a worktree under
  `$DATA/worktrees/ID` on a branch named after its title, such as
  `mikage/fix-login`, and is locked to one harness. A
  person can start one in the project's own checkout instead; mikage does not own
  that directory, so it never resets, cleans, moves or removes it. A side
  chat is a thread that starts from its parent's conversation and shares its
  checkout, so it can answer while the parent works.
- A **run** is one prompt and the agent's turn in reply. Runs queue per thread;
  a session runs one at a time. Each run checkpoints the worktree under
  `refs/mikage/checkpoints`, which is what rewind restores.
- A **session** is a live harness process. Its approvals expire when the turn
  or the session ends.

Harnesses
---------

A harness is an external agent program. `mikage-provider` defines `Driver`
and `Session`, the contract every adapter meets, with a conformance test.
`mikage-provider-acp` speaks ACP over stdio and `mikage-provider-pi` speaks pi's
RPC mode. Native messages become `ProviderEvent`s in the adapter and nowhere
else, so the rest of mikage never sees a harness-specific shape. The built-in harnesses
come from `harnesses.toml` compiled into `mikage`; overrides and added
harnesses are `harness.NAME.*` settings in the log, and every harness is
probed on start and on each change for its models, options and sign-in state.

mikage adds tools to agents only over MCP. Each session gets its own bearer
token for the MCP listener, revoked when the session ends. The tools
(`mikage-tools`) let an agent delegate a task to a new thread and cancel it,
fork, message, list, read and triage threads, list and remove projects, commit
changes and open a pull request, and create, list and update automations.
The user's own MCP servers (`mcp.NAME.*` settings) go to every new session
beside mikage's; only a person can add or change one.

Recovery
--------

Each harness process runs in its own process group. When its session ends or
`serve` dies, even on `SIGKILL`, the group gets `SIGTERM`, and `SIGKILL` if any
of it is left a second later. On the next start, runs that were running fail with
`server restarted`, pending approvals expire and sessions end; queued effects
resume from the outbox once the MCP tools are being served.

Storage and migrations
----------------------

The log lives in one redb file. Each table is named for what it maps, as in
`SEQUENCE_NUMBER_TO_EVENT`, and events and effects are stored as JSON, so
`State` and the wire share one encoding. A statistics table records the schema
version, which is the number of steps in
`crates/mikage-storage/src/migrations.rs`. On open, an older database is
migrated forward in the same write transaction that reads its version: an
`Events` or `Effects` rewrite of each stored JSON value, or `Additive` when a
change only adds new shapes. Each step is named for what it adds, so two
branches that each add one conflict instead of merging into a single step. A
failed migration commits nothing. A newer database is refused with `upgrade
mikage`.
`crates/mikage-orchestration/src/formats.rs` checks a sample of every stored
shape against `crates/mikage-orchestration/fixtures/vN.jsonl`, the shapes
written at the current version, so a change without a migration fails before
it ships.

The app
-------

`mikage-ui` is a Rune app. The view is a function of `State`; every server call
goes through `State::request` and a `Remote`, either the WebSocket client or an
in-memory demo server that the web build and `MIKAGE_DEMO=1` use. When no
server is running, the app starts one and reports why if it stops. The same
views render headlessly for scenes, scripts and screenshots
(`--scene`, `--script`, `--snap`, `--tree`).

The app makes one request of its own: once a day, and when asked, the desktop
build asks GitHub's releases API for the latest release through a `Releases`
(`github.rs`, over the transport of `rune-update`, which uses the system's
TLS). Scenes, the demo and the web build have none, so they never ask.

On macOS a copy from the disk image can also install that release
(`app.update`). `State` holds an `Updater` and shows whatever `Updates` it
reports; `Upgrade` is the real one, Rune's updater service configured in
`Upgrade::config` to check, download and install only when asked, and to
accept only a manifest signed by a key in `public_key.rs`. `Rehearsal` plays
the same states in scenes. `mikage-desktop` calls `mikage_ui::handoff` before
it parses its arguments, because the service installs an update by starting
the new copy's executable with `--apply-update` to swap the bundles. Only a
debug build with a local feed checks and downloads by itself, for
`bin/test-update`.

The data directory
------------------

| Path | Holds |
| --- | --- |
| `mikage.redb` | The event log, receipts and outbox, locked by the running server so only one server uses the directory |
| `token` | The bearer token clients present, written only by the server |
| `secrets.json` | Secret harness variables, and the secret variables and headers of the user's MCP servers, mode 0600, kept out of the log |
| `serve.log`, `serve.log.1` | The server's own log, and the last 10 MiB it held before it was last emptied |
| `logs/` | One stderr log per harness session, deleted some days after the session ends |
| `worktrees/ID` | Each thread's worktree |
| `attachments/ID/` | Images, and text too long to keep inline, pasted into the composer, and the smaller copies of large images attached to it. At launch the app deletes those over a day old that nothing uses |
| `drafts.json` | The app's unsent prompts and review comments, which name threads in the log |
| `scratch/` | The `No project` repository |

Layers
------

```
protocol <- storage, provider, client, mcp
protocol, provider <- provider-acp, provider-pi
protocol, provider, storage, prompts <- orchestration
protocol, orchestration <- server
protocol, orchestration, prompts, mcp <- tools
protocol, prompts, client <- ui <- desktop, web
```

The root binary wires everything together. Orchestration's `fixture` feature
and the tests add a few more edges, listed in [AGENTS.md](../AGENTS.md); no
other dependency between crates is allowed.
