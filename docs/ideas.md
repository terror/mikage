Ideas
=====

Parity with the reference app makes mikage as good as it. This file is the list
of things that would make mikage better: features that are cheap for us because
of how mikage is built, and expensive or out of reach for a TypeScript server
with a web and React Native front end. It is ranked by value times how hard the
idea is to copy, not by build order. Sizes follow the gap plan: S is under a
day, M is one to three days, L is more.

Top 5 to build next
-------------------

1. **Prompt blame** (M, idea 1). Checkpoint the worktree after every edit tool
   call, and let any line of the diff open the prompt, run and tool call that
   wrote it. It is the foundation for ideas 2, 3 and 7, and it attacks the
   review bottleneck directly.
2. **Timeline scrubber** (M, idea 2). Drag through a thread's history and the
   whole app renders the State as it was at that sequence. Mostly a client
   change: the projection is already pure.
3. **Verified delegation** (M, idea 4). `delegate_task` takes a check command,
   mikage runs it when the child stops, and the parent only hears back when it
   passes. It turns the existing task machinery into something a coordinator can
   trust.
4. **Crash-proof by simulation** (L, idea 5). A deterministic Hegel state
   machine that crashes the orchestrator at every effect boundary and checks
   that nothing is lost or doubled. Every later feature leans on this guarantee.
5. **Run reels** (M, idea 8). Render any thread's history to frames, video or
   static HTML straight from the log with Rune's headless runner, for PR bodies
   and bug reports, from the CLI or an MCP tool.

What the reference app already has
----------------------------------

So that nothing below is parity in disguise. The reference app is event sourced
too (orchestration events and projections), captures a git checkpoint per turn,
forks and rolls back at turn boundaries, fans one prompt out to several models,
has a usage dashboard, scheduled tasks, webhook automations and a labs workflow
engine, and reaches phones through a relay with separate React Native clients.
It runs harness CLIs over SSH by installing a runtime on the host.

What mikage has that it does not:

- **One process, one binary.** Store, orchestrator, MCP listener and drivers
  live in one Rust process with an embedded redb store. There is no runtime to install
  anywhere.
- **A pure projection everywhere.** `State::apply` in mikage-protocol is the
  same code on the server, in the UI and in tests, so any client can rebuild any
  past State from `Record { at, event, sequence }`.
- **Durable fine-grained history.** `ItemUpdated { index, item, run }` persists
  every item boundary, with `ToolDetail { kind, input, content, locations }`, so
  the log knows every tool call, not just every turn.
- **Receipts and an outbox.** Commands carry a `CommandId` and effects are
  durable, so retries are exactly once and work survives crashes.
- **A GPU UI that is a function of State.** Rune renders headlessly (`--scene`,
  `--script`, `--snap`, `--frames`, `--trace`, `--html`, `App::frame_sink`) and
  the same views run on iOS, Android and the web.
- **Property and state-machine tests** (Hegel) and a provider conformance suite
  with fake harnesses.

Ranked ideas
------------

### 1. Prompt blame

**Pitch.** Click any line in the diff and see the prompt, the run and the tool
call that wrote it, with the agent's reasoning just before it.

**Why us.** The log already holds every tool call with its kind and locations. A
tree snapshot after each completed edit is a few milliseconds with the
scratch-index trick `Repository::diff` already uses. The reference checkpoints
per turn, so its best answer is "somewhere in this turn".

**Build.** In mikage-orchestration, when the supervisor flushes an `ItemUpdated`
whose `Item::ToolCall` has kind Edit, Delete or Move and status Completed,
enqueue `Effect::Checkpoint { run, index, thread }`. `Repository::checkpoint`
copies the index to a scratch `GIT_INDEX_FILE`, runs `add -A` and `write-tree`,
then chains a synthetic commit (message `<run>/<index>`) under
`refs/mikage/checkpoints/<thread>` and appends `Event::Checkpointed { commit,
index, run }`. Because the checkpoints form a commit chain, `git blame
--porcelain` over it answers attribution for free. Add `Command::Blame { path,
thread }` returning `Response::Blame { lines: Vec<Provenance> }`, a `mikage
thread blame` subcommand, and a `blame` tool in mikage-tools so agents can ask
why a line exists. In mikage-ui the inspector diff gets a provenance gutter;
clicking it selects the thread, scrolls the transcript to the item and flashes
it. In a shared workspace, edits from another thread's concurrent run are marked
ambiguous rather than guessed.

**Size.** M.

**Verify.** A Fixture test where a fake agent makes two edit tool calls across
two runs and `Response::Blame` is asserted line by line. End to end: claude-code
in a scratch repo edits one file in two prompts; `mikage thread blame T file
--json` names both runs; a UI script clicks a gutter mark and the snap shows the
transcript at that tool call.

### 2. Timeline scrubber

**Pitch.** Drag a slider and the whole app, sidebar, transcript, approvals,
tasks and diff chip, shows exactly what it looked like at that moment.

**Why us.** The UI renders from `mikage_protocol::State`, and a past State is
just another State: fold the records up to a sequence. Folding thousands of
events in Rust takes microseconds. In the reference, past UI would need a second
code path through server projections and client stores.

**Build.** `ClientMessage::Records { after, until }` backed by a range query in
`Store::records`. In mikage-ui, `State` gains `history: Option<History {
sequence, model }>`; views read `history.model` when set and the composer is
replaced by a "Viewing 14:02:31 · Return to now" bar. Keyframes (a cloned State
every 1,000 events) keep seeks short. The scrubber is scoped to the selected
thread's records, with ticks at `RunQueued`, `ApprovalRequested` and run ends,
and a time axis from `Record.at`. When checkpoints (idea 1) exist, the inspector
shows the diff at the nearest one.

**Size.** M.

**Verify.** A Hegel property in mikage-protocol: for generated valid event
sequences, replaying to sequence k equals applying the first k events
incrementally, and keyframe seeks equal full replays. A UI scene "scrub" built
from a recorded log; a script drags to three positions and each snap matches the
live app's snap at that sequence.

### 3. Fork from any moment

**Pitch.** Fork a thread at any message, tool call or checkpoint, onto any
harness, and the new thread starts with exactly that conversation and exactly
those files.

**Why us.** Checkpoints per tool call (idea 1) restore files at a finer grain
than turns, the log holds the transcript up to any item, and portable handoff
already exists in `TurnInput.handoff`. Forking onto a different harness ("let
codex continue from where claude-code was") falls out of the same path.

**Build.** `Command::Fork { harness, index, run, thread }`. `ThreadCreated`
gains `fork: Option<ForkPoint { index, run, thread }>`. `Effect::AddWorktree`
takes the checkpoint commit as its base. The first turn carries a handoff
rendered from the transcript up to the item. When the driver reports a native
fork capability (claude-code's session fork, codex's fork) and the fork point is
a turn boundary, use it instead. Sidebar rows show `Forked from <title> at
<step>` with the same nesting as task children; message and tool rows get a Fork
action.

**Size.** M.

**Verify.** Fixture: fork at the first of two edit tool calls and assert the new
worktree has only the first edit and the handoff matches a snapshot. End to end:
fork a claude-code thread onto codex and ask "what was the last thing you
changed?".

### 4. Verified delegation

**Pitch.** An agent delegates with a check like `cargo test -p foo`; mikage runs
it when the child stops, wakes the child with the failure if it fails, and only
reports to the parent when it passes or runs out of attempts.

**Why us.** The orchestrator already owns durable effects, task lineage and wake
runs (`finish_tasks`). A check is one more effect with a receipt, so a crash
mid-check retries instead of losing the task. It works the same for every
harness because the harness never sees the loop. The reference wakes the parent
on completion and leaves verification to the agents.

**Build.** `delegate_task` and `Command::Delegate` gain `check: Option<String>`
and `attempts` (default 3). `Effect::RunCheck { attempt, task }` runs `sh -c` in
the child's worktree with a timeout, reusing the runner from setup.rs, and
appends `Event::CheckFinished { attempt, output, passed, task }` with the output
tail. On failure the orchestrator queues a run on the child with `Origin::Task`
and a `<check_failed>` block; after the last attempt, `TaskEnded { state: Failed
}`. A project-wide `check` in `.mikage.toml` gives user threads the same "done
means green" loop. The task row shows "Check 2/3 · failing" with the output
folded under it.

**Size.** M.

**Verify.** Fixture with a check script that fails once then passes (it reads a
counter file): assert the exact event sequence and one wake run. End to end:
claude-code delegates to codex with `check = "test -f done.txt"` and a prompt
that forgets the file at first.

### 5. Crash-proof by simulation

**Pitch.** Kill the server, a harness or the network at any point and no prompt
is lost, no run is doubled and no approval is stranded, and a simulation proves
it on every commit.

**Why us.** `State::apply` is pure, commands have receipts, effects sit in an
outbox, and drivers are a trait with fakes, so the whole orchestrator can run
single-threaded against a fake clock and scripted harnesses. Rust makes the
seams (clock, process, git) explicit types instead of mocks of a runtime.

**Build.** A test-only `sim` module in mikage-orchestration with `SimDriver`
(stream, ask approval, hang, crash, refuse load), a manual clock and a tempdir
Store. A Hegel state machine with operations Send, Cancel, Resolve, Delegate,
Message, CrashServer (drop the Orchestrator, reopen the Store, run recovery),
CrashHarness and Advance. Invariants: every `RunQueued` reaches exactly one
terminal event; at most one running run per thread; no pending approval without
a running session; every task ends or has a live child; a fresh replay of the
store equals the live State; every receipt's command applied once. Run it under
`just sim` and in CI, and run `cargo mutants` over orchestrator.rs with the
harness failing fast.

**Size.** L.

**Verify.** The machine itself, plus planted bugs (skip recovery of queued runs,
double-apply a receipt) that it must catch, and a mutation score recorded in CI.

### 6. One UI on every surface

**Pitch.** The same mikage-ui runs on macOS, Linux, iPhone, Android and the
browser from one Rust codebase, with approvals, the Now view and the wall on
your phone.

**Why us.** Rune runs natively on iOS (Metal at 120 Hz), Android (SurfaceView
over JNI) and the web (WebGPU) with the same views, layout and glyph atlas, and
mikage-protocol's State compiles anywhere. The reference maintains a web front
end, a React Native app and a second native trial.

**Build.** Split mikage-ui into a library and per-platform shells. Put
mikage-client's socket behind a transport trait with a tokio implementation and
a `web-sys` WebSocket one for wasm. Add scoped tokens to mikage-server's
token.rs (read, approve, full) and `mikage pair` printing a QR of address plus
token. A narrow layout: the Now view as home, approvals as full-width cards with
haptics, threads as a push stack.

**Size.** L.

**Verify.** Headless snaps of every scene at 390x844 in CI; a web build served
locally against a scratch server, driven by a script that answers an approval; a
simulator build smoke test through Rune's iOS script.

### 7. Interdiff review

**Pitch.** Review only what changed since you last looked, with comments that
stay on the right line as the agent keeps editing.

**Why us.** Checkpoints and `ThreadViewed` are already events, so "since last
review" is a diff between two recorded trees, and comments are events that sync
to every client and survive restarts.

**Build.** `Event::Reviewed { commit, thread }`, `Event::ReviewCommented { id,
line, path, text, thread, commit }` and `ReviewResolved`. `Command::Diff` gains
a scope: Uncommitted, Branch, Run, or Since(commit). A pure function in
mikage-protocol maps a line through the hunks between two trees to re-anchor
comments. "Send review" queues one prompt with a `<review>` block of the open
comments. The inspector toolbar gets a "Since last review · 3 files" toggle and
gutter comments.

**Size.** M.

**Verify.** A property test that re-anchoring through an insertion above a line
moves it by exactly the inserted count and drops lines that were deleted. End to
end: comment, let the agent edit above the line, and snap the comment in its new
place.

### 8. Run reels

**Pitch.** Turn any thread, or any span of it, into a video, a frame strip or
static HTML straight from the log, for PR descriptions, demos and bug reports.

**Why us.** The UI is a function of State and Rune renders headlessly with
`--frames`, `--duration`, `App::frame_sink` and `--html`. Replaying records at
their `at` times, sped up, gives a faithful recording without a screen recorder
or a browser.

**Build.** A `ReplayBackend` in mikage-ui beside connection.rs that feeds
`Store::records` from a log file instead of a socket, timed by `Record.at` with
idle gaps compressed and a speed factor. `mikage-ui --log <path> --thread <id>
--speed 8` plus a frame sink that pipes RGBA to ffmpeg when present and writes a
PNG strip otherwise. `mikage thread reel T --out run.mp4` wraps it, and a `reel`
tool lets an agent attach a recording of its own work to the PR it opens.

**Size.** M.

**Verify.** From a fixture log, assert the frame count for a given speed and
that the frame at a run's end equals a `--snap` of the live app at that
sequence. End to end: reel a real claude-code run and read the frames.

### 9. Collision radar

**Pitch.** When two agents in a shared workspace touch the same file, mikage
notices the moment it happens and warns them, holds one, or tells them about
each other.

**Why us.** `Workspace::Shared` is the default for delegated tasks, so
collisions are real. Tool calls carry locations, the orchestrator sees every
thread in one State, and an in-process file watcher per worktree is cheap.

**Build.** `State` derives claims (path to thread, run and item) from running
Edit, Delete and Move tool calls. A `notify` watcher in mikage-orchestration
attributes edits with no reported location to whichever thread is running an
Execute tool call in that worktree. A second writer appends `Event::Collision {
path, threads }`. Policy in `.mikage.toml`: warn, message (send_message both
agents who else is editing) or hold (decline the later agent's pending approval
with an explanation). A `claims` tool lets agents check before editing. Sidebar
rows get a blush mark and the header says `Also editing: <thread>`.

**Size.** S to M.

**Verify.** Fixture with two fake agents editing one path in a shared worktree;
assert the Collision event and the messages. End to end: delegate in a shared
workspace with two prompts that both edit README.

### 10. Tournaments

**Pitch.** Send one prompt to several harness and model combinations in separate
worktrees, run the same check on each, and have a judge thread rank them; land
the winner with one key.

**Why us.** Worktrees, delegation, checks (idea 4), diffs and costs (idea 15)
compose; harness processes are cheap to spawn from a native server; the wall
(idea 12) can show every entrant streaming side by side. The reference fans out
but leaves comparison to you.

**Build.** `Command::Race { check, entrants, judge, project, prompt }` creates a
parent thread with one worktree task per entrant. When every `TaskEnded`
arrives, a judge run on the parent gets each diff, check result, time and cost,
and must call a `pick` tool, which appends `Event::RaceDecided { rationale,
winner }`. A comparison view shows one column per entrant (status, elapsed,
cost, diffstat, check), ⌘1 to ⌘9 to pick, and landing goes through idea 11.

**Size.** M.

**Verify.** Fixture with three fake entrants, one failing its check, and a fake
judge; assert the decision and that the loser's worktree is untouched. End to
end: claude-code against codex on a one-line bug in a scratch repo.

### 11. Integration lane

**Pitch.** Child branches land on the parent's branch one at a time, rebased and
checked, and conflicts go back to an agent instead of to you.

**Why us.** Effects are durable and serialized per thread, so a merge queue is
an effect type, not a service. Git runs next to the store, and the result is
events everyone can see.

**Build.** `Command::Land { thread }` queues `Effect::Land` on the parent's
lane. It rebases `mikage/<child>` onto the parent branch in a scratch worktree,
runs the project check, and fast-forwards. On conflict it queues a run on the
child with the conflicted paths. Events: `LandQueued`, `Landed { commit }`,
`LandFailed { reason }`. A `land` tool lets coordinators land their children.
The parent header shows "Landing 2 of 3".

**Size.** M.

**Verify.** Fixture repo with two children touching different files and then the
same file: assert order, the fast-forward, and the conflict wake.

### 12. Control room wall

**Pitch.** A grid that streams every working agent at once, live and at full
frame rate, with approvals answerable from the tile.

**Why us.** A GPU UI with a shared glyph atlas can stream sixteen transcripts
without layout thrash, and per-tile memory is small. A DOM app shows one thread
at a time for good reason.

**Build.** `Selection::Wall` and component/wall.rs. Tiles come from the Now
lanes (NeedsYou first, then Working); each has a header (title, harness mark,
elapsed, diffstat), the last dozen lines of the live tail in a compact
transcript mode, and approval buttons. Arrow keys move focus, Return opens,
⌘Return approves.

**Size.** M.

**Verify.** A "wall" scene with sixteen synthetic threads streaming on a timer;
`--frames 240 --trace` with an asserted p99 frame time, plus a snap.

### 13. Project memory

**Pitch.** Every agent can search everything every agent has done in this
project, prompts, answers, tool output and failures, before it repeats a dead
end.

**Why us.** The log is the complete record and it is already in one store; a
search index can be fed in the same write transaction as the append.

**Build.** An inverted index table in mikage-storage (term to thread, run, index, kind)
written by `Store::append` for prompts, messages, tool input and output, and
failures. `Command::Search { limit, project, query }` returns hits with snippets
and times. A direct `search_history` tool in mikage-tools, with one line in
`INSTRUCTIONS` telling agents to search before starting. The ⌘K palette searches
content too; Return jumps to the item, and with idea 2, to that moment.

**Size.** S to M.

**Verify.** Storage tests with exact hit lists. End to end: one thread fails on
a flaky test; a new thread asked to fix it calls `search_history` first, visible
in its transcript.

### 14. Rules with backtest

**Pitch.** Write approval policies and automations as rules over the event log,
and before turning one on, see exactly what it would have done over the last
month.

**Why us.** A rule is a pure function from a record and State to commands, and
the history is a local log, so a backtest is a fold: deterministic, offline and
fast. Approvals carry tool detail, so rules can match commands and paths.

**Build.** `[[rule]]` tables in `.mikage.toml` with `on` (an event type), `when`
(tool kind, input regex, path glob, harness, changes) and `then` (select an
option, decline, send a prompt, message a thread). A `RuleReactor` in
mikage-orchestration next to the task reactor, with `Origin::Rule { name }` on
what it queues and a per-thread rate limit against loops. `mikage rules test`
replays the store and prints each match with what the rule would have done and
what actually happened.

**Size.** M to L.

**Verify.** Matching unit tests, a golden `mikage rules test` output over a
fixture log, and pi in manual mode with a rule that answers its confirm dialogs.

### 15. Cost ledger with budgets

**Pitch.** Every run, thread and delegation tree shows tokens, money and wall
time, and a coordinator can be given a budget its whole subtree has to fit
inside.

**Why us.** Task lineage is in State, so tree totals are a fold, and the
orchestrator owns admission between `RunQueued` and `StartTurn`, so it can stop
a run before it starts.

**Build.** `ProviderEvent::Usage` from ACP usage updates where a harness sends
them and pi's session stats; `Event::RunUsage { run, usage }`;
`State::usage(thread, scope)` for the thread or its tree. `Command::Budget {
limit, thread }` and a `budget` argument on `delegate_task`. Past the limit the
orchestrator appends `BudgetExceeded` and holds the run behind a "Continue past
$5?" card. A meter in the composer footer and per-tile cost on the wall and in
tournaments.

**Size.** M.

**Verify.** A property that a tree's total equals the sum of its runs; a fixture
where a child's queued run is held at the limit; pi end to end, since it reports
cost.

### 16. Instant cold start, budgeted

**Pitch.** The app is interactive in under 100 ms with ten thousand threads, and
CI fails when that slips.

**Why us.** A native binary with no JS runtime, a serializable State, `Subscribe
{ after }` already in the protocol, and headless frame timing in Rune.

**Build.** mikage-ui saves the protocol State and its last sequence to a cache
in the data directory on exit, paints from it at launch, and subscribes after
that sequence. The server keeps State keyframes in a snapshot table so a cold
subscribe does not replay everything, and transcripts load per thread. `mikage
bench` generates synthetic logs (100,000 events, 10,000 threads) and measures
time to first frame and time to live.

**Size.** M.

**Verify.** `just bench` in CI with thresholds, and a test that cache plus tail
equals a full replay.

### 17. Offline first, exactly once

**Pitch.** Queue prompts, approvals and review comments while the laptop sleeps
or the link drops; they apply exactly once when it comes back, and any client
can keep a full read-only replica of the log.

**Why us.** Commands already carry a `CommandId` with server receipts, and the
log is append-only with dense sequences, so replication is "subscribe after my
last sequence" and retries are free of duplicates.

**Build.** A persistent outbox in mikage-client (redb in the client's data
directory) of ids and commands, retried with the same id on reconnect, shown as
"Queued offline" chips. `Store::open_replica` accepts only contiguous records;
`mikage mirror <server>` keeps one current, and the UI opens a replica read-only
when its server is unreachable.

**Size.** M.

**Verify.** A Hegel machine over a lossy link (the earlier netem harness):
commands sent through drops apply once, and a replica equals its source after
random disconnects.

### 18. Single-binary remotes

**Pitch.** Point mikage at any SSH host; it copies one static binary over and
that machine's agents appear in the same sidebar as your local ones.

**Why us.** One Rust binary with an embedded store and nothing to install, and a
JSON protocol that runs over any byte stream. The reference installs a runtime
on each host.

**Build.** `mikage remote add <host>` reads `uname -sm`, copies the matching
release binary, and runs `mikage serve --stdio` (a framed transport in
mikage-server) over ssh. mikage-client holds one connection per server; the UI
keys State by server and groups the sidebar by machine. Moving a thread between
machines is a bundle (idea 19) plus a push of its branch.

**Size.** L.

**Verify.** An sshd container in CI: `mikage remote add`, a fake-agent run on
the remote, and its events in the local client.

### 19. Session bundles

**Pitch.** Export a thread as one file, its log slice, the raw harness traffic
and a git bundle of its branch, that anyone can open, replay, or turn into a
regression test.

**Why us.** A log slice is self-contained, the drivers own the JSON-RPC streams
and can tee them, and the conformance suite already runs scripted fake
harnesses, so a recording is a fake.

**Build.** mikage-provider-acp and mikage-provider-pi tee every frame to
`wire/<session>.jsonl` with direction and time. `mikage thread export T` writes
a tarball (events, wire, `git bundle` of `mikage/<thread>`); `mikage thread
import` loads it. A `ReplayDriver` in mikage-provider answers a session from a
recording, so a user's bug becomes a conformance test. The UI opens a bundle
read-only through the reel backend (idea 8).

**Size.** M.

**Verify.** An export and import round trip where the imported State equals the
original restricted to that thread, and a ReplayDriver test that reproduces the
original transcript.
