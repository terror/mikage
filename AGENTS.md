AGENTS.md
=========

mikage is a native control plane for coding agents. `mikage serve` runs
harnesses (Claude Code, Codex, pi) in git worktrees, records everything in an
event log, and serves the desktop app and CLI over a WebSocket. It has no users
yet: no backwards compatibility and no fallbacks, but stored data migrates
forward so the log survives upgrades. Why it exists is in
[etc/vision.md](etc/vision.md); how it fits together is in
[etc/architecture.md](etc/architecture.md).

Map
---

| Path | Owns |
| --- | --- |
| `crates/mikage-protocol` | Wire types, ids, and `State`, the projection of the event log. No IO, no async. |
| `crates/mikage-storage` | `Store`: the redb event log, command receipts and effect outbox, and the migrations that carry stored data forward. |
| `crates/mikage-provider` | `Driver` and `Session`, the contract every harness adapter meets, its `conformance` test, and `Spawner`, which starts a harness as a process or, in tests, as a task. |
| `crates/mikage-provider-acp`, `crates/mikage-provider-pi` | Adapters: ACP over stdio, pi over its RPC mode. Native messages become `ProviderEvent`s here and nowhere else. |
| `crates/mikage-orchestration` | `Orchestrator`, the only writer of the log: sessions, runs, approvals, tasks, worktrees, effects. Its functions are split by area under `orchestrator/`; `Publisher` commits, pushes and opens pull requests, and `Writer` generates titles, summaries and suggestions. `Fixture` for tests. |
| `crates/mikage-prompts` | Every prompt mikage sends to a model or agent, as minijinja templates. |
| `crates/mikage-mcp`, `crates/mikage-tools` | The MCP listener with per-session tokens, and the tools agents call. |
| `crates/mikage-server`, `crates/mikage-client` | The WebSocket transport: bearer token, build handshake, subscribe from a sequence. |
| `crates/mikage-ui` | The Rune app, shared by the desktop and web builds. Every server call goes through `State::request` and a `Remote`: `socket.rs` (the WebSocket client) natively, or `demo/` (a scripted in-memory server, also on `MIKAGE_DEMO=1`). The one other request, the release check, goes through a `Releases`: `github.rs` natively, none in the demo. Installing a release goes through an `Updater`: `upgrade.rs`, Rune's updater service, in a macOS copy from the disk image, `rehearsal.rs` in scenes, none elsewhere. |
| `crates/mikage-desktop` | The desktop build of the app: the `mikage-desktop` binary and its `Info.plist`. |
| `crates/mikage-web` | The browser build of the app against the demo `Remote`, built by `just web-demo` into `www/public/demo`. |
| `crates/mikage-changelog` | Links `(#N)` pull request references in `CHANGELOG.md` to the pull request and its author. Standalone, unpublished, no mikage dependencies. |
| `src/` | The `mikage` binary and composition root: `Drivers`, `Tools`, subcommands. The built-in harnesses are in `harnesses.toml`. |
| `tests/` | End to end: real `mikage serve` and CLI against `fake_agent.rs`, the fake ACP agent of `mikage-provider-acp`'s `fake` module as a program (prompts pick scenarios; see `etc/flows.md`). `Fixture` runs the same agent in memory. `fake_gh.rs` is the fake `gh`. `ui.rs` drives the app. |
| `www/` | The site: Vite, React and Tailwind, deployed to GitHub Pages with the web demo. |
| `docs/` | The public documentation, rendered at `/docs/`. `README.md` lists every page, in order. A numbered step ending in `<!-- until: SIGNAL -->` makes a live lesson: the step ends when the web demo reports that `Request` or `Selection` name. |
| `etc/flows.md` | The behaviour contract: every flow, how to verify it, and which tests cover it. |
| `etc/design/` | The design system. `tokens.json` is the source of the UI theme. |
| `etc/spec/` | The spec of the reference app, by area. A dated snapshot; the code wins. |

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

`mikage-ui` alone depends on `rune-update`, in native builds only;
`mikage-desktop` reaches it through `mikage_ui::handoff` and
`mikage_ui::verify`.

The root binary wires everything. The root tests add provider-acp's `fake`
feature, the fake agent, and orchestration's `fixture` feature, which has the
fake `gh` and adds provider-acp with `fake` for `Fixture`. Tests may also depend
on orchestration with `fixture`, on server and on the adapters with `fake`, and
the adapters' tests use provider's `conformance`. No other edge between crates is
allowed.

Invariants
----------

| # | Invariant | Enforced by |
| --- | --- | --- |
| 1 | State changes only as `Event`s committed by `Store::commit`, with their outbox entries and receipt, in one redb write transaction. | Private `State` fields; the server publishes only the records `Store::commit` returns; `Fixture` checks that replaying the log reproduces the live state |
| 2 | `State::apply` either applies an event or returns `StateError` and changes nothing; rejected events are never stored. | `state/tests.rs::errors`, `store.rs::invalid_events_are_not_persisted` |
| 3 | The app and server project the same log with the same `State`. | Shared type in `mikage-protocol` |
| 4 | Effects run from the outbox, FIFO per thread. A failed one is retried only when `Effect::retryable`; one that a restart interrupted runs again. | `store.rs::outbox`, `orchestrator/tests.rs::effects_resume_after_restart` |
| 5 | After a restart, running runs fail with `server restarted`, pending approvals expire and running sessions end. Harness processes die with `serve`, even on `SIGKILL`. | `orchestrator/tests.rs::recover`, `Process`, `tests/restart.rs` |
| 6 | Approvals expire when their turn or session ends. | `State::end_run`, `state/tests.rs::endings`, `State::check` after every commit in debug builds |
| 7 | A thread is locked to one harness; a session runs one run at a time; runs queue per thread. | `StateError::SessionBusy`, `State::check`, `orchestrator/tests.rs::harness_locked`, `queue`, `interleavings.rs` (generated orders of commands and turns) |
| 8 | Harnesses own their tool loop. mikage adds tools only over MCP, with a token per session, revoked when it ends. A tool can only send commands `Gate::permit` allows its caller. | `mikage-tools` (`gate.rs` matches every `Command`), `credentials.rs` tests |
| 9 | A subscriber replays from a sequence, then follows. One that falls 1024 behind is disconnected; `Subscription` resubscribes after its last applied sequence, so clients see each sequence once, in order. | `server.rs::rpc`, `server.rs::lag`, `subscription.rs::lag`, `subscription.rs::gap` |
| 10 | Whatever `State` shows as pending (a clone, a worktree being added or set up, a commit, pull or push, a cleanup, a queued run in an open thread that is not paused) has an effect in the outbox that finishes it. What an effect's rejected outcome leaves without one fails when the effect settles; what an older log left without one fails on the next start. | `Owed`, from the `pending` match of each state enum, after every commit in debug builds; `log.rs::settle`; `orchestrator/tests.rs::recover` |

Commands
--------

```sh
just check        # fmt, clippy, forbidden words, unit and end-to-end tests (nextest)
just ci           # check, the lockfile and shellcheck; CI also builds for the web
just e2e          # also drives the desktop app headlessly (slow, local only)
just mutants      # mutation-test uncommitted changes in the core packages
just mutants BASE # mutation-test core changes since BASE
```

Iterate with `cargo nextest run --workspace -E 'rdeps(CRATE)'`, not `-p
CRATE`, which builds a separate set of dependencies. Run `just ci` once,
after the final rebase, and report `git rev-parse HEAD^{tree}`: the lead skips
re-verification when the landed tree matches. A test that hangs is killed
after 8 s and reported as `TIMEOUT`.

Changes
-------

Scale rigour to risk:

| Change | Do |
| --- | --- |
| Docs, www, tooling | `just forbid` (and shellcheck for `bin/`); no cargo; GitHub CI gates the push |
| UI copy, styling | `just ci` once at the end; a scene or screenshot; `just e2e` only if a `tests/ui.rs` flow covers the view; layout follows the reference app unless `etc/design/README.md` §18 lists a departure |
| UI behaviour or a UI flow | Update its `etc/flows.md` entry in the same commit; `just ci` and `just e2e` once at the end; `cargo check -p mikage-web --target wasm32-unknown-unknown` |
| A flow's behaviour (server side) | Update its `etc/flows.md` entry in the same commit; add or change the test it cites; `just e2e` if client, server or protocol changed |
| Renaming or removing a test | Update every `etc/flows.md` citation of it in the same commit |
| `State`, `Store`, `Orchestrator`, adapters, protocol | Failing test first; `just ci` and `just e2e`. Mutants run per batch, not per change: `just mutants BASE` (orchestration, protocol and storage; timeouts count as caught), and CI on every push to master, not on pull requests; fix or justify survivors in a follow-up |
| A stored type (`Event` and what it contains, `Effect`, a `Response` kept in a receipt, the redb tables) | Add a sample to `mikage-orchestration/src/formats.rs`, and a row to its `assert_covered` for a new enum; when `formats` fails against `fixtures/vN.jsonl`, add a migration to `mikage-storage/src/migrations.rs`, named for what it adds, and run `just bless`; when a rebase conflicts there, keep both entries and bless again |
| `Upgrade`, `mikage_ui::handoff`, `bin/package`, `bin/manifest` | `just test-update` on a Mac |
| A new crate or dependency edge | Update Layers; ask first |

A bug fix starts with proof that fails on the bug; it stays as a test only if
it clears the bar under Testing. A mistake that happens twice gets a check (a
type, a lint or a test), not a line in this file.

Testing
-------

Every change needs proof that it works; not every change needs a new test.
Proof can be a test, a `mikage` CLI run, a UI script or scene, or a
screenshot, and the commit or report names it. Commit a new test only when both
hold:

- It catches a realistic regression that types, clippy, `State::check` and
  the existing tests would miss.
- It guards something that matters: the event log and `State`, approvals and
  credentials, git and worktree safety, lost or stuck runs, protocol and
  adapter correctness, or a flow in `etc/flows.md`.

Leave out tests for what types already guarantee, for copy and styling (a
scene or screenshot proves those), for glue, and for rows that take the same
branch as an existing row. Extend an existing test or `case` table before
adding one. Test at the cheapest layer that fails before the fix: `State`,
then `Fixture`, then `tests/`, then `tests/ui.rs`, which is kept to flows
only the real app can show.

Tests are deterministic:

- Wait on state or an event (`Fixture::wait`, `Server::wait`, a committed
  sequence, a child's exit or its next line), never on time. No sleeps, polling
  loops, `Instant::now` or `.elapsed()` in test code.
- Timers under test use paused Tokio time (`start_paused = true`) or injected
  intervals, not the wall clock.
- Each test owns its state: port 0 (a process-harness server reserves a port
  outside the ephemeral range, so a restart can rebind it), a temporary data
  directory, no shared globals and no environment mutation.
- `#[ignore]` is only for quarantines. The tests in `tests/ui.rs` are left out
  of every nextest profile but `e2e`, which `just e2e` uses.

A failure is a defect until shown otherwise:

- Classify it before changing anything: product, test, fixture (the fake
  agent, `Fixture`, the process harness) or environment.
- A `TIMEOUT` under load is a load problem first: rerun the test alone before
  calling it a defect, and cap heavy commands with `CARGO_BUILD_JOBS` and
  `NEXTEST_TEST_THREADS` when several agents share the machine.
- To classify, rerun the failing test once, unchanged. If it passes, it is
  flaky, which is still a bug: find the nondeterminism and remove it.
- Never turn a run green with retries, longer timeouts, weaker assertions or
  skips. CI retries a failure once only so a flake is reported as `FLAKY`
  with its output; the run still fails.
- Quarantine needs `#[ignore = "quarantine: REASON, until YYYY-MM-DD"]` and a
  fix before that date.

Budgets, measured with several agents loading the machine: the warm suite
takes about 8 s of wall time and stays under 12 s; every test finishes within
4 s (nextest reports it `SLOW` past that) and is killed at 8 s. In `just e2e`
those limits are 15 s and 45 s.

Verification time is a metric. Measure the suite (`cargo nextest run
--workspace` prints per-test times) before and after any change meant to speed
it up, and report both. `.agents/skills/test-audit` finds and removes
low-value tests; `.agents/skills/test-performance` profiles and speeds up the
suite.

Style
-----

- snafu errors with context selectors; one type per file, except that
  `Orchestrator` has a file per area; one `use {}` in `lib.rs`, inherited with
  `use super::*`.
- Validated newtypes with `FromStr` at boundaries; ids come from `id!`.
- No comments. Items in alphabetical order (clippy enforces it) and a blank
  line between items (rustfmt does not add it).
- Tests are white-box and minimal: `foo`/`bar` values, whole-value and exact
  error-message assertions, `case` functions for tables, `indoc!` for
  multiline text.

Rules
-----

- Never name the reference app, or people or projects whose style mikage
  follows, in code, commits, PRs or docs, except in the README's Prior Art
  section.
- Never edit `Cargo.toml` dependencies by hand; use `cargo add`.
- Kill only processes you started, by the PID you captured.
- Tests bind port 0 and use temporary data directories; never touch the real
  data directory or port 7271.
