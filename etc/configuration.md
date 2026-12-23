Configuration
=============

One registry of settings serves people, the CLI and agents. Every setting can
be changed, and an agent can change anything a person can, through the same
path, with an approval where a change could widen what agents may do. Settings
live in the event log, so every client sees them, every change has a history,
and undo is a new event. The build order is milestones C1 to C10 below, folded
into [roadmap](roadmap.md) milestones 4 and 5.

Where settings live
-------------------

A value a person would choose, and expects every client and agent to see, goes
in the log. A value that records layout, describes the machine, or must be
readable before the log opens stays in a file or a flag.

| Setting | Today | Home | Milestone |
| --- | --- | --- | --- |
| Default harness, per-harness option defaults | log | `thread.harness`, `harness.NAME.option.ID` (global, project) | C1, done |
| Probe re-check interval | log | `harness.reprobe` (global) | C1, done |
| Text generation: harness, model, titles, summaries, suggested prompts | log | `text.harness`, `harness.NAME.text-model`, `text.titles`, `text.summaries`, `text.suggestions` (global, project) | done |
| Worktree cleanup rules | log | `worktree.delete-merged`, `worktree.delete-inactive`, `worktree.delete-unchanged`, `worktree.keep` (global, project), `worktree.cleanup` (project) | done |
| Settle inactive threads | log | `thread.settle-inactive` (global, project) | done |
| Start new worktrees from the remote | log | `worktree.start-from-remote` (global, project) | done |
| Branch prefix of new worktrees | log | `worktree.branch-prefix` (global, project) | done |
| Keep awake while agents work | log | `agents.keep-awake` (global) | done |
| Delete old logs | log | `logs.delete-old` (global) | done |
| Thread option choices (model, mode, reasoning) | log: `ThreadConfigured` | thread scope of `harness.NAME.option.ID` | C9, optional |
| `appearance` (light, dark, system) | app `settings.json` | log, global, device override | C3 |
| Theme and colours | app `settings.json` (`light-theme`, `dark-theme`) and theme files in `themes` beside it | log: `theme.light`, `theme.dark` and `theme.MODE.TOKEN` colour overrides | C10 |
| `send-key`, `follow-up`, diff `split`, `wrap`, `ignore-whitespace`, `test-files`, `scope` | app `settings.json` | log, global | C3 |
| `editor`, `notifications`, `text-size`, `update-check` | app `settings.json` | log, **device** scope | C3 |
| Keybindings | app `keybindings.json`, which holds only the commands that were changed (flow `app.keybindings`) | log, `keybindings` (command id to chord) | C6 |
| Harnesses | log, `harness.NAME.*` over the built-ins; secret env values in `DATA/secrets.json` (0600) | log, global | C7, done |
| The user's MCP servers | log, `mcp.NAME.*` (flow `server.mcp-servers`); secret env values and headers in `DATA/secrets.json` | log, global | done |
| Model favourites and hidden models | log | `harness.NAME.favorites`, `harness.NAME.hidden` (global) | done |
| `mikage.toml` clone paths and setup commands | repo file | stays a repo file, read as a layer below the project | later |
| Sidebar and inspector widths and visibility, the diff's file tree (`file-tree`), sidebar project scope (`project-scope`), per-thread diff scopes, the last update check (`update-checked`, `latest-release`), drafts | app config dir | stay on the device | none |
| `--data` (`MIKAGE_DATA`), `serve --address` and `--server` (`MIKAGE_ADDRESS`), `--mcp-address`, `DATA/token` | flags with environment fallbacks, and files | stay flags; read-only startup keys in the schema | later |
| `MIKAGE_*` environment variables | env | stay env: process plumbing and test seams | none |

The CLI and the app find the server the same way, through `mikage-client`: a
flag, then `MIKAGE_ADDRESS` or `MIKAGE_DATA`, then `127.0.0.1:7271` or the
platform data directory joined with `mikage`. Only `mikage serve` creates
`DATA/token`; clients read it and fail when it is missing.

The registry
------------

The registry lives in `mikage-protocol`, so `State::apply` validates every
change (invariant 2) and the app, server and demo share it (invariant 3).

- **`SettingKey`** names a setting. It is an enum: each variant is one
  definition, and parameterised keys carry their parameters
  (`SettingKey::Option { harness, option }` is
  `harness.NAME.option.ID`). It parses from and prints as a dotted string,
  so adding a key needs no migration; renaming or removing one does, and the
  `formats` test fails on a stored key that no longer parses. Keys are
  lowercase dotted namespaces (`thread.`, `harness.`, `appearance`,
  `theme.`, `agents.`), so theme keys such as `theme.dark.accent` fit
  the same shape.
- **`Definition`** is declared once per key, as a constant: the key
  pattern, `Kind`, default, allowed scopes, `Risk`, `Pane`, label and
  description. `Definition::ALL` is the schema the CLI prints, the MCP
  `settings` tool returns and generated panes render.
- **`Kind`** checks values: `Bool`, `Days` (or `off`), `Harness`, `List`,
  `Minutes`, `Secret` (only `true` in the log; the text goes to `DATA/secrets.json`),
  `Text`, `Url` (`http://` or `https://`) and `Variable` (text that may be empty) today; `Enum`, `Color`
  and `Chords` arrive with the keys that need them. `SettingValue` is a
  boolean, an integer, text or a list of text in JSON.
- **`Scope`** is `global` or `project:ID` today. `device:ID` arrives in
  C3 and `thread:ID` in C9; both are new variants of a string, not new
  stored shapes.
- **Resolution**, most specific first: thread, project, `mikage.toml`,
  device, global, then the definition's default.
  `Settings::resolve(scope, key)` returns the value and the scope it came
  from (`None` for the default), which drives the "Overridden for this
  project" badges and `mikage config`. Typed accessors
  (`Settings::harness`, `config`, `reprobe`) keep Rust callers off
  strings.
- **Device scope**: the app makes a `DeviceId` in its config directory and
  sends it in `hello`. Device values sit in the server log under that id and
  each client applies its own. Agents can read and change them like any other
  scope.
- **First paint**: the app caches the resolved device-visible values
  (appearance, theme) in its device file until the replay arrives.

Wire and storage
----------------

- Command: `configure-settings {changes}`, each change
  `{key, scope, value?}`; a missing value clears the key. One command
  commits atomically.
- Event: `setting-changed {key, scope, value?}`, one per change. History
  comes from the log: the previous value is the one before it in the log, and
  a change is named by its sequence.
- C4 adds `actor` (`person`, `cli` or `agent {session, thread}`) and an
  optional `expected` value that refuses a stale write
  (`` setting `KEY` changed since you read it ``). Adding `actor` is an
  `Events` migration.

Three surfaces, one path
------------------------

- **App**: panes are generated from the schema (C6). `Kind` picks the
  control; a scope switcher shows override badges and Reset; `/` searches
  labels and descriptions. Structured panes (Providers, Tools) stay hand-written but
  read and write the same keys.
- **CLI**: `mikage config` `list`, `get`, `set`, `unset`, `schema` and
  `log` (C2, flow
  `cli.config`), later `undo` (C8). A run with `MIKAGE_MCP_TOKEN` set
  acts as that agent session, never as the owner.
- **Agents (MCP)**: `settings` returns definitions, resolved values and
  sources; `configure {changes, reason}` returns `applied` or
  `{approval: ID}`. Today `list_settings` and `configure_settings`
  (flows `mcp.list_settings`, `mcp.configure_settings`) refuse `Owner`
  keys, and refuse `Ask` keys until C5. The schema stays out of the instructions to keep tool
  definitions small. An agent's default scope is its thread's project.

Safety
------

Each key has a `Risk`. The orchestrator decides with the actor; people are
never asked.

| Risk | An agent may | Keys |
| --- | --- | --- |
| `Free` | change without asking | appearance, theme and colours, send key, diff options, editor, keybindings, re-check interval, keep awake, settling inactive threads, default harness, option defaults that do not widen a mode |
| `Ask` | change once the owner approves | a mode default that widens (`Access::within`; narrowing is `Free`), `agents.max-mode` (the ceiling for agent-started work), `agents.configure` (whether `Free` keys need approval too), every `harness.NAME.*` but its label, delegation limits, startup keys, worktree rules that delete |
| `Owner` | never; `` setting `KEY` can be changed only by a person `` | secret values (C7), every `mcp.NAME.*` key: an MCP server is a command the agent would run outside its approvals |

- **Approvals**: `configure` on an `Ask` key commits an approval on the
  calling session, shown in the transcript and the Inbox with the old and new
  values. It expires with the turn or session (invariant 6). Allowing it
  commits the changes with the agent as actor and wakes the thread with the
  outcome, so the tool call never blocks.
- **Automations and delegated children** carry the ceiling of whoever created
  them, and their `configure` calls follow the same rules: an unattended run
  can only queue approvals.
- **The token**: an agent that can read `DATA/token` skips every rule here.
  Harness children must not inherit a path to it, and the docs say that a
  harness with full disk access can read it anyway.
- **Audit and undo**: every change is one event. Settings → History and
  `mikage config log` list changes newest first. Undo writes the previous
  value back, refused if the key has changed since; it is a new event, so the
  log stays append-only.

Milestones
----------

| # | Milestone | Size | Roadmap | Flows | Tests |
| --- | --- | --- | --- | --- | --- |
| C1 | Registry core: `SettingKey`, `SettingValue`, `Scope`, `Definition`, `Kind`; `setting-changed` replacing `settings-configured` (migration 14); resolution with source; the three existing keys ported. Done | M | 4 | change `settings.configure` | `state/tests.rs::settings`, `state/tests.rs::errors`, `formats` |
| C2 | `mikage config` with `list`, `get`, `set`, `unset`, `schema` and `log`. Done | S | 4 | add `cli.config` | `tests/config.rs::config` |
| C3 | Shared preferences move to the log: appearance, send key, diff options, editor (device scope); `DeviceId` in `hello`; first-paint cache | M | 4 | change `app.settings` | UI unit: a change from elsewhere restyles; scene |
| C4 | MCP `settings` and `configure` for `Free` keys; `actor` (migration); `Owner` refusal; `expected`. Partly done: `list_settings` and `configure_settings` with the `Owner` refusal; no `actor` or `expected` | M | 4 | add `mcp.settings`, `mcp.configure` | `mikage-tools` unit tests |
| C5 | `Ask` approvals: an approval kind for settings (migration), the widening check, wake on outcome, `agents.max-mode` | M | 4 and 1 | add `approval.configure`; change `task.delegate` | `Fixture`: nothing commits before allow; expiry; widening asks, narrowing does not |
| C6 | Generated panes, scope switcher, Reset, search; Chat, Worktrees and Keybindings panes from the schema | M | 4 and 13 | change `app.settings` | scenes; UI unit: a generated row sends `configure-settings` |
| C7 | Harnesses as keys: `harness.NAME.*`, `secrets.json`, live reload and re-probe, `mikage config import harnesses.toml` (`serve` refuses to start while the file exists). Done | L | 5 | change `server.harness-config`, `app.settings.providers` | `orchestrator/tests.rs::configure_harnesses`, `tests/config.rs::config` (import) |
| C8 | History and undo: History pane, `config undo`, Revert on agent toasts | S | 4 | add `settings.undo` | `State`: undo refused after a newer change |
| C9 | Optional: fold `ThreadConfigured` into thread-scope keys | M | 7 | change `harness.config` | the existing `configure` tests, moved |
| C10 | Themes in the log, on the engine the app has: `theme.light` and `theme.dark` pick a palette, `theme.MODE.TOKEN` overrides one colour from `tokens.json`, contrast checked on apply; the ink palette stays the default | M | 23 | change `app.settings` | `theme::tests::contrast` over every built-in palette; scene per palette |

Order: C1, then C2, C3 and C4 in parallel, then C5 (it needs C4 and
milestone 1's ceiling) and C6, then C7, C8 and C10.
