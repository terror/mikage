AGENTS.md
=========

mikage is a native control plane for coding agents. `mikage serve` runs
harnesses (Claude Code, Codex, pi) in git worktrees, records everything in an
event log, and serves the desktop app and CLI over a WebSocket. It has no users
yet: no backwards compatibility, no migrations, no fallbacks.

Map
---

| Path | Owns |
| --- | --- |
| `crates/mikage-protocol` | Wire types, ids, and `State`, the projection of the event log. No IO, no async. |
| `crates/mikage-storage` | `Store`: the SQLite event log, command receipts and effect outbox. |
| `crates/mikage-provider` | `Driver` and `Session`, the contract every harness adapter meets, and its `conformance` test. |
| `crates/mikage-provider-acp`, `crates/mikage-provider-pi` | Adapters: ACP over stdio, pi over its RPC mode. Native messages become `ProviderEvent`s here and nowhere else. |
| `crates/mikage-orchestration` | `Orchestrator`, the only writer of the log: sessions, runs, approvals, tasks, worktrees, effects. `Fixture` for tests. |
| `crates/mikage-mcp`, `crates/mikage-tools` | The MCP listener with per-session tokens, and the tools agents call. |
| `crates/mikage-server`, `crates/mikage-client` | The WebSocket transport: bearer token, build handshake, subscribe from a sequence. |
| `crates/mikage-ui` | The Rune desktop app. Every server call goes through `State::request` and a `Remote`: `socket.rs` (the WebSocket client) natively, or `demo/` (a scripted in-memory server, also on `MIKAGE_DEMO=1`). |
| `crates/mikage-web` | The browser build of the app against the demo `Remote`, built by `just web-demo` into `www/public/demo`. |
| `src/` | The `mikage` binary and composition root: `Drivers`, `Tools`, `harnesses.toml`, subcommands. |
| `tests/` | End to end: real `mikage serve` and CLI against `fake-agent.sh`, the one fake ACP agent every layer uses (prompts pick scenarios; see `docs/flows.md`). `ui.rs` drives the app. |
| `www/` | The site: Vite, React and Tailwind, deployed to GitHub Pages with the web demo. |
| `docs/flows.md` | The behaviour contract: every flow, how to verify it, which tests cover it, and the gaps. |
| `docs/design/` | The design system. `tokens.json` is the source of the UI theme. |
| `docs/reference/` | Feature maps of the reference app. A dated snapshot; the code wins. |

Layers
------

```
protocol <- storage, provider, client, mcp
provider <- provider-acp, provider-pi
protocol, provider, storage <- orchestration <- server, tools
protocol, client <- ui <- web
```

The root binary wires everything. `bin/layers` fails on any other edge.

Invariants
----------

| # | Invariant | Enforced by |
| --- | --- | --- |
| 1 | State changes only as `Event`s committed by `Store::commit`, with their outbox entries and receipt, in one transaction. | Private `State` fields; `Store` is the only caller of `State::apply` on the server; `Fixture` checks that replaying the log reproduces the live state |
| 2 | `State::apply` either applies an event or returns `StateError` and changes nothing; rejected events are never stored. | `state.rs::errors`, `store.rs::invalid_events_are_not_persisted` |
| 3 | The app and server project the same log with the same `State`. | Shared type in `mikage-protocol` |
| 4 | Effects run from the outbox, FIFO per thread, retried only when `Effect::retryable`. | `store.rs::outbox`, `orchestrator.rs::effects_resume_after_restart` |
| 5 | After a restart, running runs fail with `server restarted`, pending approvals expire and running sessions end. Harness processes die with `serve`, even on `SIGKILL`. | `orchestrator.rs::recover`, `ProcessGroup`, `tests/restart.rs` |
| 6 | Approvals expire when their turn or session ends. | `orchestrator.rs::expire`, `State::check` after every commit in debug builds |
| 7 | A thread is locked to one harness; a session runs one run at a time; runs queue per thread. | `StateError::SessionBusy`, `State::check`, `orchestrator.rs::harness_locked`, `queue` |
| 8 | Harnesses own their tool loop. mikage adds tools only over MCP, with a token per session, revoked when it ends. | `mikage-tools`, `credentials.rs` tests |
| 9 | A subscriber replays from a sequence, then follows. One that falls 1024 behind is disconnected; `Subscription` resubscribes after its last applied sequence, so clients see each sequence once, in order. | `server.rs::rpc`, `subscription.rs::lag`, `subscription.rs::gap` |

Commands
--------

```sh
just check        # fmt, clippy, bin/ checks, unit and end-to-end tests (nextest)
just ci           # what CI runs: check, the lockfile and shellcheck
just e2e          # also drives the desktop app headlessly (slow, local only)
just mutants      # mutation-test uncommitted changes
just mutants BASE # mutation-test changes since BASE
```

Run `cargo nextest run -p CRATE NAME` while iterating and `just check`
before committing. A test that hangs is killed after 10 s and reported as
`TIMEOUT`: treat it as a failure, not as slowness.

Changes
-------

Scale rigour to risk:

| Change | Do |
| --- | --- |
| UI copy, styling, docs | `just check`; a UI script or scene for visible changes |
| A flow's behaviour | Update its `docs/flows.md` entry in the same commit; add or change the test it cites |
| `State`, `Store`, `Orchestrator`, adapters, protocol | Failing test first; `just mutants` on the touched files; no surviving mutant without a reason in the commit message |
| A new crate or dependency edge | Update Layers and `bin/layers`; ask first |

A bug fix starts with a test that fails on the bug. A mistake that happens
twice gets a check (a type, a lint, a test or a `bin/` script), not a line in
this file.

Style
-----

- snafu errors with context selectors; one type per file; one `use {}` in
  `lib.rs`, inherited with `use super::*`.
- Validated newtypes with `FromStr` at boundaries; ids come from `id!`.
- No comments. Items in alphabetical order (clippy enforces it) and a blank
  line between items (`bin/spacing` enforces it).
- Tests are white-box and minimal: `foo`/`bar` values, whole-value and exact
  error-message assertions, `case` functions for tables, `indoc!` for
  multiline text. Wait on state (`Fixture::wait`), never on time.

Rules
-----

- Never name the reference app, or people or projects whose style mikage
  follows, in code, commits, PRs or docs. `bin/forbid` checks a word list kept
  outside the repo.
- Never edit `Cargo.toml` dependencies by hand; use `cargo add`.
- Kill only processes you started, by the PID you captured.
- Tests bind port 0 and use temporary data directories; never touch the real
  data directory or port 7271.
