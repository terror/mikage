Engineering system proposal
===========================

Status: adopted. Phases 1 to 3 shipped on master on 2026-12-19, and
[AGENTS.md](../../AGENTS.md) is what came of it. The evidence below was
gathered on `1c30c36` in an isolated worktree; every experiment was reverted.

The aim is not more machinery. It is that the cheapest path for an agent is
also the correct one: the wrong import fails to compile, the forgotten test
fails a check, and the knowledge an agent needs is one file away.

1. Verdict
----------

mikage already has the hard parts right, and most of what follows protects
them rather than replacing them:

- An event-sourced core with a pure projection (`State::apply`) shared by the
  server, CLI and app, a transactional outbox (`Store::commit`) and command
  receipts.
- A narrow provider contract (`Driver`, `Session`, `ProviderEvent`) with a
  conformance test, and a clean dependency graph: the app never depends on
  orchestration, storage or adapters.
- Strict lints (clippy `all` + `pedantic` denied, item ordering,
  `unreachable_pub`), zero comments, and a fast suite: 137 tests in 1.7 s
  under nextest (about 5 s under `cargo test`), including real `mikage
  serve` end-to-end tests.
- `docs/flows.md`: 85 flows, each with behaviour, a verify recipe and test
  citations (130 citations, all of which resolve today), plus a ranked Gaps
  list. This is the best artifact in the repo and the plan builds on it.

The gaps are the ones a 3-day, 70-commit, agent-written codebase (median
commit 389 inserted lines, 27 commits over 500) predictably has:

1. Rules that live only in prose or memory, and have already been broken
   (blank lines between items: 3 violations on master; see Experiments).
2. Tests that pass on broken code. Mutation testing left 7 mutants alive in
   `state.rs` and `store.rs` and 47 in `orchestrator.rs`. One wipes the
   streamed transcript of every failed run while the whole workspace suite
   stays green.
3. Behaviour that is only covered end to end: removing the interrupt from
   `Orchestrator::cancel` passes every unit test and is caught only after an
   11 s timeout in `tests/thread.rs::cancel`.
4. Tests that hang instead of failing: 26 `watch::Receiver::wait_for` calls
   in orchestrator tests have no deadline. 51 of 203 orchestrator mutants hung
   until cargo-mutants killed them at 60 s; under plain `cargo test` an agent
   sees a silent hang, not a failure.
5. No reconnection: the server disconnects a subscriber that falls 1024
   events behind and nothing resubscribes with `after`
   (`crates/mikage-ui/src/backend.rs:79`, `src/remote.rs:20` and
   `src/subcommand/run.rs:72` all pass `None`).
6. Fake agents are 15 hand-written shell scripts (6 in `fixture.rs`, 7 in
   `acp.rs`, 1 each in `pi.rs` and `tests/server.rs`), most reading requests
   positionally with `read line`. The end-to-end one never asks permission, so
   no end-to-end test answers an approval (flows Gap 3).
7. No agent entry point: no `AGENTS.md`, so every agent rediscovers the map.

2. Architecture
---------------

### Crates

| Crate | Lines | Role | Internal deps |
| --- | --- | --- | --- |
| `mikage-protocol` | 2,987 | Wire types, ids (`id!`), `Event`, `Command`, `State` projection | none |
| `mikage-storage` | 765 | `Store`: SQLite event log, receipts, outbox, schema version | protocol |
| `mikage-provider` | 478 | `Driver`, `Session`, `ProviderEvent`, `conformance` | protocol |
| `mikage-provider-acp` | 1,914 | ACP client over stdio, `Normalize` | protocol, provider |
| `mikage-provider-pi` | 1,376 | pi RPC mode and generated extension | protocol, provider |
| `mikage-orchestration` | 4,373 | `Orchestrator`, `Repository` (git), `Effect`, `Fixture` | protocol, provider, storage (+acp for `fixture`) |
| `mikage-mcp` | 942 | MCP listener, `Credentials`, `Registry`, stdio `bridge` | protocol |
| `mikage-tools` | 1,438 | delegate, message, read, list, cancel tools | mcp, orchestration, protocol |
| `mikage-server` | 695 | WebSocket server, `Token`, `Peer` | orchestration, protocol |
| `mikage-client` | 574 | WebSocket client, build fingerprint | protocol |
| `mikage-ui` | 10,693 | Rune app | client, protocol |
| `mikage` (root) | 874 | Composition root: `Drivers`, `Tools`, `HarnessConfig`, CLI | all but ui |

### State ownership

| State | Owner | Shared as |
| --- | --- | --- |
| Event log, receipts, outbox | `Store` in `Mutex<Store>` | `Store::commit` only |
| Projected `State` | `Store` | `watch::Sender<State>`, a full clone per commit |
| Live sessions (`Arc<dyn Session>`, supervisor task) | `Orchestrator.live` | `SessionId` |
| In-flight transcripts | `Orchestrator.streams` | `Tail` on subscribe, `Update` broadcast |
| MCP tokens | `Credentials` (root wires it through `ToolServer`) | per-session bearer token |
| Client `State` | each client, rebuilt from the log | none |

### Runtime lifecycle and boundaries

```
mikage-ui ──spawns (process group)──▶ mikage serve ◀──ws + bearer── mikage thread / run
                                        │  Orchestrator::open: recover → spawn work() and react()
                                        ├── outbox worker: AddWorktree, RemoveWorktree, StartTurn
                                        ├── per session: harness child (kill_on_drop) + supervise()
                                        │      ProviderEvent → append Event / stream Update
                                        ├── git subprocesses (Repository)
                                        └── MCP listener ◀── harness, directly or via mikage mcp-bridge
```

Failure modes a reader should know:

| Failure | What happens today | Evidence |
| --- | --- | --- |
| `serve` killed mid-run | Next start fails the run with `server restarted`, expires approvals, ends sessions. Harness children are orphaned on SIGKILL (`kill_on_drop` never runs). | `recover`, `agent.rs:26` |
| Subscriber 1024 behind | Server sends Close; app shows `Lost connection` until reopened. | `peer.rs:106`, flows `app.offline` |
| Event append fails in `supervise` | Dropped silently: `self.append(event).ok()`; a run can stay `running` forever. | `orchestrator.rs:1686,1690,1735` |
| App and server of different builds | App shuts the old server down, kills it after 5 s, starts its own. | `de21ae7`, `acf7928`; flows Gap 1 untested |
| Long history | Every commit clones the whole `State`: 3.1 ms per clone at 1,000 runs × 50 items, under the store lock, growing linearly. | Experiment E10 |

### Undesirable directions and proposed changes (need approval)

| Finding | Proposal | Cost |
| --- | --- | --- |
| `orchestrator.rs` is 3,260 lines (1,847 code), one `impl` with 58 methods over 4 mutexes, a watch and two broadcasts | Split by concern into files of `impl Orchestrator` blocks (runs, sessions, approvals, tasks, effects). No behaviour change; do it when next touching it, not as a project. | M |
| `State` cloned per commit | `Arc<Transcript>` in `Run` (cheap clones), or `watch<Arc<State>>`. Add only after a benchmark shows it matters at realistic sizes. | S |
| Silent `.ok()` on `append` | One `Orchestrator::record` that logs failures with context; `bin/forbid` rejects `append(...).ok()`. | S |
| `ADDRESS` duplicated in `src/lib.rs:52` and `mikage-ui/src/lib.rs:98` | Move to `mikage-client`. | S |
| `Store` carries migrations (`TRANSCRIPTS`, `COLUMNS`) though there are no users | Delete them; bump `SCHEMA_VERSION` and fail on mismatch, as `schema_version_mismatch` already does. | S |
| No reconnection | Client resubscribes with `after` = last applied sequence and checks contiguity; app retries with backoff. | M |
| `docs/reference/gaps.md` §0 is stale (says the server is in-process; `2933888` fixed that) | Date it as a snapshot; `flows.md` is the maintained contract. | S |

Not recommended: merging crates, a plugin layer, a separate domain crate
split from `mikage-protocol`, or an actor framework. The graph is already
the right shape.

3. Mistake classes and the cheapest reliable mechanism
------------------------------------------------------

Taken from history, review of the code, and the user's recorded corrections.

| Class | Evidence | Cheapest mechanism | Status |
| --- | --- | --- | --- |
| Missing blank line between items | 3 on master, from `515092d` and `e4abb13`; rustfmt allows it | `bin/spacing` (one `rg` multiline pattern) in `just check` and CI | proposed, proven (E8) |
| Wrong crate dependency | Nothing checks; `cargo check` passes with `mikage-ui → mikage-orchestration` | `bin/layers` (`cargo metadata` + `jq`, allowed-edges table) | proposed, proven (E1) |
| Stale doc test citations | Renaming a test leaves `flows.md` pointing at nothing | `bin/flows` | proposed, proven (E2) |
| Tests that pass on wrong code | 7 surviving mutants; cancel guarded only end to end | `just mutants` on the diff for core crates; PR job | proposed, proven (E3, E6) |
| Racy tests | `c0c1305`, `bbbc565` both "wait for" fixes; `orchestrator.rs:2741` sleeps 200 ms to assert a worktree was *not* removed, which passes if removal is merely slow | Wait on a `watch` of `State` for the event that proves the outcome (`ThreadClosed` then the outbox settling), never on time; AGENTS.md rule, since a lint can't tell a wait helper from a race | partly existing |
| Forbidden names in the repo | A rule in memory only | `bin/forbid` also checks `$MIKAGE_FORBIDDEN` (a regex from `.env` locally and a CI secret) so the words never enter the repo | proposed |
| Local passes, CI fails | CI sets `RUSTFLAGS=--deny warnings`, `just ci` does not; CI skips `cargo update --locked`, `just ci` skips shellcheck | CI runs `just ci`; clippy gets `-- --deny warnings` instead of `RUSTFLAGS` | proposed |
| Tests hang instead of failing | 51 hung mutants; 26 deadline-free `wait_for` in tests | `.config/nextest.toml` with `slow-timeout = { period = "5s", terminate-after = 2 }`; `just check` and CI run `cargo nextest run` | proposed, proven (E11) |
| Lifecycle leaks: pending approvals, sessions, runs left dangling | `6802660`, `330a80f` both fix this class | Invariant check on `State` after every `apply` in tests (see 4) | proposed |
| Dropped errors | 74 `.ok()` statements (`clippy::unused_result_ok`); 9 drop event-log writes | Forbid the event-log subset only; channel sends are fine | proposed |
| Item ordering, debug macros, to-do markers, `pub` leaks | — | clippy `arbitrary_source_item_ordering`, `unreachable_pub`, `bin/forbid` | existing, proven (E7, E9) |

Rejected lints: `unwrap_used` (582 hits, nearly all in tests and on
`Mutex::lock`), `print_stderr` (10 hits, the server's only logging),
`unused_result_ok` workspace-wide (65 of 74 hits are benign channel sends).

4. Invariant inventory
----------------------

| Invariant | Current enforcement | Proposed mechanism | Cost |
| --- | --- | --- | --- |
| Crate layering (2) | none | `bin/layers` | S |
| `mikage-protocol` has no IO or async deps | none | `bin/layers` external allow-list for protocol (`camino`, `serde`, `serde_with`, `snafu`, `uuid`) | S |
| State changes only through `Store::commit` | private fields, `Mutex<Store>` | keep | — |
| `apply` is all-or-nothing | `state.rs::errors` asserts unchanged state | keep | — |
| Failed runs keep streamed items | **none** (E3) | `state.rs::failed_run_keeps_streamed_items` | S |
| No pending approval without a running session; no running run without a running session; at most one running run per session and per thread | scattered tests | `State::check` of the entities an event touched, `debug_assert`ed at the end of `apply`, so every existing debug-build test asserts it | S |
| Replay equals live: reopening the log reproduces `State` | `store.rs::reopen` | extend to the orchestrator: after each orchestrator test, `Store::open` on the same file equals `orchestrator.state()` (one line in `Fixture` drop) | S |
| Restart recovery | `recover`, `tests/restart.rs` (between runs only) | e2e: kill mid-run (Gap 2) | S |
| Cancel interrupts the harness | e2e only, 11 s to fail | unit test on the `cancel` fixture harness asserting `stopReason: cancelled` reached it | S |
| Approvals expire on turn/session end | `expire` | keep (E5 proves it) | — |
| Effects FIFO per thread, at-least-once | `outbox`, `effects_resume_after_restart` | keep | — |
| Receipts make commands idempotent | `receipts` | keep | — |
| Subscriber gets a contiguous sequence | none | client asserts `sequence == last + 1`, resubscribes otherwise | M (with reconnection) |
| MCP token scoped to one session, revoked at end | `credentials.rs`, `tools` | keep | — |
| Harness children die with the server | `kill_on_drop` (not on SIGKILL) | e2e: after `restart()`, the previous fake agent PID is gone; fix with a process group per server if it fails | M |
| Lint and style rules | clippy, rustfmt, `bin/forbid` | plus `bin/spacing` | S |
| Docs cite real tests | none | `bin/flows` | S |

5. Verification
---------------

### What exists (reuse, don't duplicate)

`docs/flows.md` defines the three layers (unit with `Fixture`, e2e with
`tests/server.rs`, UI scripts with `--script`/`--tree`) and ranks 16 gaps.
This proposal adds no new layer. It makes the existing ones prove more.

### One fake agent

Replace the 15 scripts with one file, `tests/fake-agent.sh`,
shaped like the `AGENT` loop in `tests/server.rs` (dispatch on method, not
position). The prompt text selects the scenario, so every scenario is a
deterministic, replayable sequence of provider events reachable through the
public entry points (`mikage thread send`, the protocol, the app):

| Prompt | Agent does | Covers (flows Gap) |
| --- | --- | --- |
| anything | `agent_message_chunk` `bar`, `end_turn` | existing |
| `wait` | holds until `session/cancel`, answers `cancelled` | existing |
| `ask` | `session/request_permission`, ends with the chosen option | approvals (3) |
| `question` | permission request with text input | `approval.request` |
| `tool` | `tool_call`, `tool_call_update` with a diff, writes `foo` in cwd | worktree diff |
| `config` | reports config options; `session/set_config_option` | `cli.thread-config` (8) |
| `flood N` | N chunks without waiting | subscriber lag, reconnection |
| `crash` | exits mid-turn | run failure, session end |
| `mcp` | calls the MCP URL it was given with its token | `mcp.*`, delegation (5) |

The `Fixture` harnesses (`foo`, `bar`, `config`, `expire`, `echo`,
`auth`) become `include_str!` of the same file plus a prompt, so unit and
e2e tests drive the same agent and the flows.md Verify blocks can copy it
instead of quoting a Rust string.

Real-harness replay (StrongDM's digital twin idea, scaled down) is phase 3
and only if adapter bugs from real Claude Code or Codex output appear: the ACP
driver tees wire frames to `logs/SESSION.jsonl`, and a test helper feeds a
recorded file through `Normalize` and asserts the `ProviderEvent`s. Do not
build it before a bug asks for it.

### Scenario priority

| Priority | Scenario | Layer | Entry point |
| --- | --- | --- | --- |
| 1 | Approve and decline through CLI and protocol (`ask`) | e2e | add `mikage thread approve THREAD OPTION` (also useful to agents) |
| 2 | Restart mid-run and mid-approval: `server restarted`, items kept, no orphan agent | e2e | `Server::restart` |
| 3 | Cancel reaches the harness | unit | `Fixture` `cancel` harness |
| 4 | Reconnect after lag (`flood 2000`) and after restart: client resumes, no gap, no duplicate | unit (client) + e2e (`watch --json`) | `Client`, `thread watch` |
| 5 | 8 threads sending at once, plus two sends to one thread: all complete, per-thread FIFO | e2e | `thread send` |
| 6 | Persistence: replay equals live after every orchestrator test | unit | `Fixture` |
| 7 | App starts a server and replaces a stale one (Gap 1) | UI script | `just e2e` |

### Commands

| Command | Runs | Time (warm) |
| --- | --- | --- |
| `cargo test -p CRATE NAME` | while iterating | seconds |
| `just check` | fmt, clippy `--deny warnings`, `bin/forbid`, `bin/layers`, `bin/spacing`, `bin/flows`, `cargo nextest run --workspace` | under a minute (clippy dominates; 137 tests in 1.7 s) |
| `just ci` | `just check` + `cargo update --locked` + shellcheck | same |
| `just mutants` | `cargo mutants --test-tool nextest --in-diff` on `git diff master` | ~30 s for a small diff |
| `just e2e` | also UI scripts | minutes, local |

CI: one `lint` job running `just ci`, the existing Linux and macOS test
matrix, and a PR-only `mutants` job (`--in-diff`, core crates only)
that is advisory for two weeks, then blocking. Delete the `msrv` job: it runs
`cargo check` on stable, which the test job already does.

### Proving the checks

Every new check lands with the experiment that shows it failing (section 9
is the template). Mutation testing is the standing proof for tests: a
surviving mutant in a core file is either killed by a new test or justified in
the commit message. Measured cost is low for a diff (state.rs: 35 mutants in 33 s;
store.rs: 24 in 30 s); see the baseline in section 9.

6. Workflows
------------

Scale rigour to risk. Each workflow is a few lines in a skill, not a process.

| Workflow | When | Steps | Done when |
| --- | --- | --- | --- |
| Investigate | Any non-trivial task | Read `AGENTS.md`, the flows.md entries for the area, `git log -- PATH`; reproduce with a test or the fake agent | You can name the flow ids and the test that will change |
| Architecture | New crate, new dependency edge, new `Event`/`Command`, new process | Write the change as a diff to the Layers or Invariants table and ask | User approves |
| Implement | Everything | Failing test first for behaviour; smallest diff; update flows.md in the same commit | `just check` green |
| Debug | A failure | Reproduce as a failing test before touching code; suspect the test harness before the system | The test fails for the stated reason, then passes |
| Verify | Behaviour or UI change | Drive the public entry point (`thread` CLI, protocol, UI script); for core files, `just mutants` | Evidence pasted in the PR: command and output |
| Adversarial review | Core crates, concurrency, persistence | A second agent with only the diff and AGENTS.md tries to break it; findings must come with a failing test or are dropped | No proven finding open |
| Simplify | After a feature lands | Delete what the feature made dead; collapse single-use abstractions | Fewer lines, same tests |
| Correct | A mistake happens twice | Pick the highest mechanism that works: type, visibility, lint, `bin/` script, test; add a row to section 3; only judgment calls go in AGENTS.md | The check fails on the original mistake |

### Skills (minimal)

Three project skills in `.claude/skills/`, each under 60 lines, pointing at
`AGENTS.md` and `docs/flows.md` rather than restating them:

1. `verify`: given flow ids, run their Verify recipe through the fake agent
   or a UI script and report command plus output. Replaces ad hoc
   "verify e2e" instructions.
2. `review`: adversarial review of a diff against the invariants table;
   only findings with a failing test or a concrete trace survive.
3. `correct`: turn a repeated mistake into a mechanism, prove it fails on the
   original, add it to section 3.

Investigation, implementation, debugging and simplification need no skill:
the rows above and `just check` are enough.

7. What not to build
--------------------

| Don't build | Why |
| --- | --- |
| Nested `AGENTS.md` per crate, `docs/internals`, exec-plan or ADR directories | 12 crates and one maintainer. One map plus flows.md is enough; more docs rot (`gaps.md` §0 already has). Decisions live in commit messages and the Invariants table. |
| Custom lint framework (dylint) or a `xtask` crate | Three `rg`/`jq` scripts cover every rule found; `bin/` scripts are already the convention and run under shellcheck. |
| cargo-deny, coverage gates, a second test runner config per crate | The dependency set is small and reviewed by hand; coverage percentages reward tests that mutation testing shows can be empty. nextest is adopted only for its per-test timeout. |
| Snapshot testing (insta) or golden event logs | Whole-value `assert_eq!` is the house style and already serves; with no users there is no wire compatibility to freeze. |
| Property-based state-machine testing of `State` now | `State::check` after every `apply` gets most of the value from existing tests. Revisit if a lifecycle bug escapes it. |
| Real-harness record and replay now | No adapter bug from real output yet. Add when one appears. |
| Model-routing configs, playbook catalogues, persona skills (pstack, gstack) | They solve team-scale coordination mikage doesn't have. Keep three skills. |
| Background "golden principle" cleanup agents (OpenAI) | Mechanisms in CI prevent the debt instead of sweeping it. |
| UI tests in CI now | They need a window server; try a non-blocking macOS job only after the fake agent lands. |
| Observability stack, tracing | `eprintln!` to `serve.log` is enough until a production failure needs more. |

8. Phased plan
--------------

Each phase is a handful of one-commit changes, each with its experiment.

**Phase 1: guardrails (S, about a day).** Add `AGENTS.md` (from
`AGENTS.md`) with `CLAUDE.md` as a symlink; `bin/layers`,
`bin/spacing`, `bin/flows`, `$MIKAGE_FORBIDDEN` in `bin/forbid`; nextest with a timeout; fix
the 3 spacing violations; `just check`; CI runs `just ci`; delete the
`msrv` job; add the `failed_run_keeps_streamed_items` test and kill the
other surviving mutants; `just mutants`.

**Phase 2: verification (M, 2-3 days).** One fake agent; `thread approve`;
e2e for approvals, restart mid-run, concurrency, cancel at unit level;
`State::check`; replay-equals-live in `Fixture`; `Orchestrator::record`;
PR mutants job; the three skills.

**Phase 3: behaviour fixes the tests expose (M, needs approval).**
Reconnection with contiguous sequences; harness process cleanup on SIGKILL
if the test shows orphans; delete store migrations; date `gaps.md`.

**Later, only on evidence.** Split `orchestrator.rs`; cheap `State`
clones; real-harness replay; UI scripts in CI.

9. Experiments
--------------

Each check was broken on purpose in the worktree, run, and reverted
(`git status` clean after each).

| # | Broke | Without the check | Caught by |
| --- | --- | --- | --- |
| E1 | Added `mikage-orchestration` to `crates/mikage-ui/Cargo.toml` | `cargo check -p mikage-ui` passes | proposed `bin/layers`: exit 1 |
| E2 | Renamed `tests/restart.rs::restart` | `cargo test` passes | proposed `bin/flows`: `docs/flows.md cites missing test \`tests/restart.rs::restart\`` |
| E3 | `if !transcript.is_empty()` → `if transcript.is_empty()` in `State::apply` (`RunFailed`), a cargo-mutants survivor | full `cargo test --workspace` passes, including `tests/restart.rs` | proposed `state.rs::failed_run_keeps_streamed_items`: `left: Transcript([])`; passes on real code |
| E4 | `recover` stops failing running runs | — | existing `orchestrator.rs::recover` |
| E5 | Removed `self.expire(id, "turn ended")` in `supervise` | — | existing `orchestrator.rs::expire` |
| E6 | Removed `interrupt(id)` in `Orchestrator::cancel` | all unit tests pass | existing `tests/thread.rs::cancel`, after an 11.3 s timeout |
| E7 | Added `fn zzz` before `fn query` in `store.rs` | — | existing clippy `arbitrary_source_item_ordering` |
| E8 | Removed the blank line before `fn query` in `store.rs` | `cargo fmt --check` passes | proposed `bin/spacing`; on clean master it also reports `mikage-ui/src/state.rs:473,526,833` |
| E9 | a debug macro call in a new file | — | existing `bin/forbid`: exit 1 |
| E10 | Throwaway test: 1,000 runs × 50 items of 400 bytes | — | `State::clone` 3.1 ms (release) |
| E11 | `return;` at the top of `Orchestrator::finish_tasks` | `cargo test` hangs (cargo-mutants: TIMEOUT at 60 s) | proposed `.config/nextest.toml`: `delegate_wakes_parent` and `acknowledge` reported TIMEOUT at 10 s, run ends |

Mutation baseline (`cargo mutants -p CRATE -f FILE`):

| File | Mutants | Caught | Hung (killed at 60 s) | Missed | Unviable | Wall time |
| --- | --- | --- | --- | --- | --- | --- |
| `crates/mikage-protocol/src/state.rs` | 35 | 14 | 0 | 5 | 16 | 33 s |
| `crates/mikage-storage/src/store.rs` | 24 | 16 | 0 | 2 | 6 | 30 s |
| `crates/mikage-orchestration/src/orchestrator.rs` | 203 | 61 | 51 | 47 | 44 | 16 min |

Survivors worth a test (each is behaviour a regression could silently break):

- `state.rs:146` failed runs keep streamed items (E3).
- Receipts: deleting `receipt` from the `Commit` in `create_thread`
  (`:297`), `delegate` (`:423`) and `execute` (`:720`) survives, so
  idempotent retry is tested for only some commands.
- Effect retry and backoff in `perform` (`:1054`-`:1062`): 10 survivors;
  no test retries a failing worktree effect.
- `wait_task` replaced by `Ok(true)` or `Ok(false)` survives.
- `start_session` guards (`:1457`, `:1511`, `:1531`, `:1541`) and the
  new-item flush in `stream` (`:1622`).
- `store.rs:258` (`<` to `<=` before migrating) dies with the migrations.

The 51 hung mutants are E11's problem: the 26 `wait_for` calls in
orchestrator tests have no deadline, so a broken orchestrator hangs the suite
instead of failing it. With nextest's timeout the same run would take about
4 minutes instead of 16.

The proposed scripts, as run in E1, E2 and E8:

```bash
# bin/layers
allowed='{"mikage-client":["mikage-protocol"],"mikage-mcp":["mikage-protocol"],
  "mikage-orchestration":["mikage-protocol","mikage-provider","mikage-provider-acp","mikage-storage"],
  "mikage-protocol":[],"mikage-provider":["mikage-protocol"],
  "mikage-provider-acp":["mikage-protocol","mikage-provider"],
  "mikage-provider-pi":["mikage-protocol","mikage-provider"],
  "mikage-server":["mikage-orchestration","mikage-protocol"],
  "mikage-storage":["mikage-protocol"],
  "mikage-tools":["mikage-mcp","mikage-orchestration","mikage-protocol"],
  "mikage-ui":["mikage-client","mikage-protocol"]}'
cargo metadata --format-version 1 --no-deps | jq -r --argjson allowed "$allowed" '
  .packages[] | select(.name != "mikage") | .name as $from | .dependencies[]
  | select(.name | startswith("mikage")) | select(.kind != "dev")
  | select(.name as $to | ($allowed[$from] // []) | index($to) | not)
  | "\($from) -> \(.name)"'   # any output fails

# bin/spacing
! rg --pcre2 --multiline --line-number --glob '*.rs' \
  '^(\s*)\}\n\1(#\[|(pub(\([a-z]+\))? )?(async |const |unsafe )?(fn|impl|struct|enum|trait|mod|type|const|static) )' \
  crates src tests

# bin/flows: every `path.rs::name` cited in docs/flows.md has `fn name` in path
```

10. References, and what was taken or left
-----------------------------------------

| Source | Taken | Left |
| --- | --- | --- |
| OpenAI, harness engineering | AGENTS.md as a ~100-line map; layering enforced by structural checks; lint messages that say what to do | Background cleanup agents; per-worktree observability stack |
| pstack `correct` | Mechanism hierarchy (architecture, types, lints, tests, docs last); a class counts after two occurrences; prove each check fails on a past mistake; same command locally and in CI | Playbooks, principles, model routing |
| The reference app's AGENTS.md | Router-style map; one check command; "zero new tests is valid"; never kill by pattern | Its tooling (oxlint rules, i18n) |
| openclaw | Cheapest regression that fails on the original defect; tests through public interfaces | Nested per-directory guides |
| pi | Faux provider with no real APIs; wait on effects, not `sleep` | Changelog and release process |
| gstack | Diagnose before changing code; ratchets that fail only on new violations | 80-skill catalogue, eval trial policy |
| vibeOS | Pure libraries host-testable; "if code and this file disagree, fix one in the same change" | Zero-dependency rule |
| StrongDM | Replayable, controlled scenarios (the fake agent); twins built from observed behaviour (phase 3) | Opaque-code validation stance |
| Cursor swarm economics | Planner decides, workers follow explicit specs; decorrelated review lenses | Custom VCS, megafile blocking |
