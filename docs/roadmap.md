Roadmap
=======

The order in which mikage closes the gaps in [parity.md](parity.md). Core
features come before common ones and common before niche. Harness parity comes
first, because every other surface sits on a run that can be queued, steered,
stopped and signed in to. Safety comes before all of it: nothing below should
start while a dead connection looks alive or a settle can throw away work. One
server per data directory already holds: the store locks `DIR/mikage.redb`
(f241d3b).

Each milestone has a goal, the features it closes (linked to their section of
parity.md), the flows it adds or changes in [flows.md](flows.md), the stored
types and migrations it needs, its tests, what can run in parallel, and a size.
Sizes follow parity.md: S is under a day, M is one to three days, L is more.
A milestone is done when its parity lines say `done` and its flows cite
passing tests.

Written on 2026-12-20 from the gap analyses behind parity.md, merged across
areas. The code and parity.md win over this page; reorder it when they say so.

Milestones
----------

1. [Safety](#1-safety)
2. [Run control](#2-run-control)
3. [Harness health and sign-in](#3-harness-health-and-sign-in)
4. [Settings and defaults](#4-settings-and-defaults)
5. [Harnesses in the app](#5-harnesses-in-the-app)
6. [Turn review](#6-turn-review)
7. [Titles, forks and fresh sessions](#7-titles-forks-and-fresh-sessions)
8. [Reading the transcript](#8-reading-the-transcript)
9. [Triage](#9-triage)
10. [Git actions](#10-git-actions)
11. [Review comments](#11-review-comments)
12. [Composer input](#12-composer-input)
13. [Keyboard](#13-keyboard)
14. [Right panel and files](#14-right-panel-and-files)
15. [Terminals and project actions](#15-terminals-and-project-actions)
16. [Workspaces and branches](#16-workspaces-and-branches)
17. [Projects and first run](#17-projects-and-first-run)
18. [GitHub](#18-github)
19. [Usage and limits](#19-usage-and-limits)
20. [Access and pairing](#20-access-and-pairing)
21. [Install and update](#21-install-and-update)
22. [Scheduled tasks and webhooks](#22-scheduled-tasks-and-webhooks)
23. [Common polish](#23-common-polish)
24. [Several machines](#24-several-machines)

Then: [deliberately last](#deliberately-last), [out of scope](#out-of-scope)
and [coverage debt](#coverage-debt).

How the areas merge
-------------------

Every area's own order was kept; where two areas needed the same piece, it
moved to the earliest milestone that needs it. The dependencies that shaped
the sequence:

- Capability flags on `Session` come before steering, runtime modes and plan
  mode (2 before 4).
- Settings storage comes before every remembered default, the providers pane's
  editing and the worktree rules (4 before 5, 16 and 22).
- Per-turn checkpoints and turn diffs come before fork, review comments and the
  "Open diff" links in work rows (6 before 7, 8 and 11).
- Generated text (titles) comes before generated commit messages and PR
  bodies (7 before 10 and 18).
- Reopening a settled thread comes before undo, auto-settle and archive (9).
- `git-status` (ahead, behind, upstream) comes before push, pull and the
  quick action (10).
- The surface model of the right panel comes before files, the terminal
  surface and any later panel (14 before 15).
- Server-owned terminals come before local server discovery (15).
- Sessions and scopes come before pairing, environments and the mobile app
  (20 before 24).
- Release artifacts come before the background service and every updater
  (21).

## 1. Safety

Goal: a connection that knows when it is dead, agents that cannot widen their
own permissions, and no work lost on settle or send.

Features:

- [Server lifecycle stream and heartbeat](parity.md#server-process): done. A WebSocket ping
  every 15 s; a connection silent for 30 s drops; a `hello` message carries
  the build and version, so a build mismatch shows a notice naming which side
  to update instead of a silent refusal.
- [Tool access by mode](parity.md#mcp-tools-exposed-to-agents): a child delegated over MCP runs with at
  most its parent session's permission mode (done, 1616b10), and so do
  automations an agent creates (done, b24eb26); pi's never-asking mode is
  `full-access`, ranked with `bypassPermissions`.
- [Keep worktrees with local changes](parity.md#worktrees-and-workspace-modes): settling (`thread.close`) checks
  `git status` first and keeps a dirty worktree instead of
  `git worktree remove --force`. This is the first rule of
  [Worktree cleanup rules](parity.md#worktrees-and-cleanup) and the safe half of
  [Deleting a thread that owns a worktree](parity.md#worktrees-and-workspace-modes).
- [Send keeps draft until accepted](parity.md#drafts-and-persistence): a rejected `send` or
  `create-thread` puts the prompt and attachments back with
  "Message not sent: REASON".
- [Message length limit](parity.md#prompt-editor): a validated prompt length with an exact
  error at the protocol boundary.

Flows: change `task.delegate` and `mcp.delegate_task` (the mode ceiling),
`thread.close` and `worktree.remove` (a dirty worktree is kept),
`app.composer.submit` (the unsent prompt comes back) and `run.send` (the
length error).

Stored: a kept worktree needs a worktree state the log can show, a new
`WorktreeState` variant (`Additive` migration, a sample in `crates/mikage-orchestration/src/formats.rs`).
Nothing else is stored.

Tests: `mikage-tools` unit test, a plan-mode parent's child gets plan
mode; `Fixture`, closing a thread with an uncommitted file keeps the
worktree and the file; UI unit test, a rejected send restores the draft.

Parallel: all five are independent. The version notice touches the server,
client and UI; the mode ceiling touches tools and orchestration; the dirty check
touches orchestration; the last two are UI and protocol.

Size: M (four S items and one M).

## 2. Run control

Goal: talk to a running agent the way the reference app does: queue behind it,
steer it, stop it and resume it.

Features:

- [Capability matrix](parity.md#harness-catalog) first: each adapter declares what it can do
  (native steer, queue, mode switch, rollback) on `Session`, and clients
  choose by it. Done for native steer, configure and resume: recorded on
  `session-started` (`harness.session`). Left: rollback, fork, compaction,
  plan toggle and runtime modes, and the app reading them.
- [Queue while running](parity.md#turn-lifecycle), [Follow-up behavior: steer vs queue](parity.md#send-stop-steer-and-queue)
  (the queue half), [Queued messages panel](parity.md#send-stop-steer-and-queue) and
  [Send button](parity.md#send-stop-steer-and-queue) states. The server already queues runs
  (`run.queue`); the composer stops refusing to send while a run is running.
- [Steer while running](parity.md#turn-lifecycle) and the steer half of the follow-up
  behaviour: interrupt and send for ACP, native steer for Pi, chosen by the
  capability. Done (`run.steer`), and a steer runs ahead of queued prompts.
  Left: the steer badges and send icon.
- [Stop and resume](parity.md#turn-lifecycle), then [Force stop](parity.md#turn-lifecycle): a user stop
  pauses the thread's queue until Resume; Stop that is ignored for 10 s offers
  `end-session`. Done (`run.resume`, `app.stop`).
- [Pending approvals and questions in the composer](parity.md#send-stop-steer-and-queue): sending while
  an approval waits declines it and queues the text. Done
  (`app.composer.submit`).
- [Interrupted run](parity.md#errors-retries-and-stopping): Retry on stopped runs. Done (`app.retry`).
- [Paused queue and resume](parity.md#send-stop-steer-and-queue) done; [Edit a queued message](parity.md#send-stop-steer-and-queue)
  is left.

Flows: change `run.queue`, `run.cancel`, `app.stop`, `app.composer.submit`
and `app.approval`; add `run.steer` and `run.resume` (done but for
`RunEdited`).

Stored: `Session.capabilities` and `Run.steer` (done: one `Events` migration
adds `capabilities` to `session-started` and `steer` to `run-queued`, fixture
`v8`); `QueuePaused` and `QueueResumed` events (done: `Additive`, fixture
`v9`) and `RunEdited` (`Additive`, with samples). Invariant 5's recovery
keeps a paused queue paused after a restart (done).

Tests: `State` tests for the paused queue (done) and edited runs; `Fixture`
tests for steer (interrupt and send) and resume against the fake agent (done);
the provider `conformance` test checks each adapter's declared capabilities; a
fake-agent scenario that ignores cancel drives Force stop (done: `stuck`).

Parallel: the capability matrix blocks steer only. Queue UI, stop and resume,
and Force stop can start at once.

Size: M to L.

## 3. Harness health and sign-in

Goal: see every harness's state, and fix a missing or signed-out one without
leaving mikage.

Features:

- [Status line copy](parity.md#settings-providers-page): richer probe states (`checking`,
  `disabled`, `warning`, not installed) and the account. Done (`harness.probe`).
  Left: "Sign-in not checked", update available.
- [Built-in drivers](parity.md#harness-catalog): display labels and an `enabled` key, so
  disabled harnesses are not probed. Done (`server.harness-config`); every
  built-in stays enabled until the app can toggle them (milestone 5).
- [Provider list](parity.md#settings-providers-page) with refresh, and
  [Advanced provider settings](parity.md#settings-providers-page) (periodic reprobe): a read-only
  Providers pane over `State::harnesses()`. Done (`app.settings.providers`,
  `probe` every five minutes recording only changes). The interval is a
  setting (milestone 4).
- [Banner for a missing or signed-out provider](parity.md#authentication) and
  [System banners above the composer](parity.md#links-banners-and-settings) for it. Done
  (`app.composer.strip`, with Sign in, Refresh and Open provider setup). Left:
  "No models are available", the host name.
- [Version compatibility gating](parity.md#harness-catalog): a version policy per harness and
  a verdict in the probe. Done (`versions` in `harnesses.toml`); the verdict
  warns and does not block sends.
- [In-app browser sign-in](parity.md#authentication) (ACP `authenticate`),
  [Device code sign-in (Codex)](parity.md#authentication),
  [Terminal sign-in fallback](parity.md#authentication) and [API key sign-in](parity.md#authentication).
  Done: `sign-in {harness, method}` over ACP `authenticate` with a reprobe,
  and terminal methods carrying their command (`harness.sign-in`). Left:
  device code and paste-back (ACP has neither), opening the terminal drawer
  with the command and reprobing when it exits, API key entry, sign-out.

Flows: change `harness.probe`, `harness.unauthenticated` and
`harness.list`; add `harness.sign-in` and `app.settings.providers`.

Stored: `ProbeStatus` gains states, an account and a version verdict
(`Events` migration of the probe event).

Tests: adapter unit tests for spawn failure as not installed; `Fixture` test
of sign-in through the fake agent's `auth` harness, followed by a reprobe; a
UI scene for the Providers pane.

Parallel: the pane and banner (UI) beside the probe states (protocol); each
sign-in method is separate once `sign-in {harness, method}` exists.

Size: L.

## 4. Settings and defaults

Goal: settings that live in the log with per-project overrides, the panes new
features land in, and choices that survive a restart.

Features:

- [Settings storage](parity.md#settings-shell): one registry of settings for people, the
  CLI and agents, designed in [configuration](configuration.md) as milestones C1
  to C10. Done: C1, the registry in `mikage-protocol` (typed keys, a
  definition per key, validation in `State::apply`, resolution with its
  source) holding the default harness, per-harness option defaults and the
  re-check interval (`settings.configure`); C2, `mikage config`
  (`cli.config`). Left: C3, appearance, send key, diff options and the
  editor (device scope) move from the app's `settings.json` to the log; C4,
  the MCP `settings` and `configure` tools with an actor on every change;
  C5, approvals for `Ask` keys, `agents.max-mode` among them; C6, panes
  generated from the schema with a scope switcher, Reset and search; C8,
  history and undo.
- [Settings dialog](parity.md#settings-shell): nav groups and empty panes for Threads, Chat,
  Worktrees, Projects, Keybindings and Providers. Threads, Providers and a
  read-only Keybindings are done; left: nav groups and the other panes.
- [Default model and fallback](parity.md#threads), [Default models](parity.md#models),
  [Default and fallback model for new threads](parity.md#defaults),
  [Remembered defaults](parity.md#model-provider-and-traits) and the default marker in
  [Reasoning effort](parity.md#composer-model-picker). Done: defaults in Settings → Threads
  with project overrides and `Set as default` in the picker, used by the hero,
  CLI, automations and delegated tasks; left: a fallback model and the
  default marker.
- [Permissions (runtime mode) menu](parity.md#composer-model-picker), [Permissions (runtime mode)](parity.md#permissions-workspace-and-host)
  and [Default permissions](parity.md#threads): four runtime modes mapped per harness,
  read from the capability matrix.
- [Plan (interaction) mode](parity.md#composer-model-picker) after the runtime modes.
- [Send shortcut](parity.md#chat), [Send shortcut](parity.md#prompt-editor) and
  [Follow-up behavior](parity.md#chat). The Enter or ⌘Enter setting is done, in
  General until a Chat pane exists, with the alternate key following it, and so is
  the Steer / Queue setting; left: "⌘Enter for multiline prompts".
- [Per-thread and per-project drafts](parity.md#drafts-and-persistence) with their model, options and
  base, then [Draft persistence](parity.md#drafts-and-persistence) across quits. Persistence is
  done: text and attachments per thread and for the hero, in `drafts.json`
  beside `settings.json`; left: the model, options and base in each draft.
- [Thread notifications](parity.md#general) and [Thread notification mode](parity.md#notifications-and-badges).

Flows: add `settings.configure` and `cli.config` (done), `mcp.settings`,
`mcp.configure`, `approval.configure` and `settings.undo`; change
`app.settings`, `app.picker`, `harness.config`, `task.delegate`,
`app.composer.draft` and `app.notify`.

Stored: `setting-changed` replaced `settings-configured` (migration 14).
New keys need no migration. C4 adds an actor to `setting-changed` and C5 an
approval kind to `approval-requested` (`Events` migrations); a
`RuntimeMode` type (`Additive`). Device settings live in the log under a
device scope; layout state and drafts stay in the app's config directory.

Tests: per milestone in [configuration](configuration.md#milestones);
`Fixture` test that a new thread takes the saved default; UI unit tests for
draft persistence and the send-key setting.

Parallel: C1 first; then C2, C3, C4, runtime modes and drafts in parallel; C5
after C4; C6 after C3. Drafts and the send shortcut need nothing from the
server.

Size: L.

## 5. Harnesses in the app

Goal: add, edit and remove harnesses from the app, and set up agents on first
run.

Features:

- [Instance card](parity.md#settings-providers-page), [Per-instance environment variables](parity.md#settings-providers-page)
  and the core driver fields ([Driver fields: Codex](parity.md#settings-providers-page),
  [Driver fields: Claude](parity.md#settings-providers-page)): harness configuration under server
  control, reloaded without a restart.
- [Add provider dialog](parity.md#add-provider-wizard), [Identity step](parity.md#add-provider-wizard) and
  [Config step](parity.md#add-provider-wizard).
- [Models section in the instance card](parity.md#models) and
  [Model picker](parity.md#composer-model-picker) favourites; [Model catalogs](parity.md#models).
- [Providers](parity.md#agents-panes-brief): the pane, with in-app editing on settings storage.
- [Welcome agent setup](parity.md#onboarding), built on milestone 3.

Flows: change `server.harness-config` and `harness.list`; add
`harness.configure`.

Stored: harness configuration moves into the log as `harness.NAME.*` keys
(configuration C7): no new stored shape, since keys are strings. Secret
environment values go to `DATA/secrets.json` (0600). `serve` refuses to
start while `DATA/harnesses.toml` exists and names
`mikage config import harnesses.toml`.

Tests: `Fixture` test that adding a harness makes it probe and list without a
restart; e2e test that `harnesses.toml` and in-app edits agree.

Done: the instance card, variables and secrets, the add dialog, the enable
switch, the models section, `mikage config import` and the agent tools
(`server.harness-config`, `app.settings.providers`,
`mcp.configure_settings`). Left: the welcome setup, per-driver fields, and
approvals for `Ask` keys (configuration C5).

Parallel: the add dialog and the instance card share one command; the
welcome setup is UI only. Needs configuration C1 and C5 (`harness.NAME.*`
keys are `Ask`).

Size: L.

## 6. Turn review

Goal: review what each turn changed, from the diff panel and from the work row
that made the change.

Features:

- [Per-turn checkpoints (capture)](parity.md#checkpoints-rewind-and-fork): a second checkpoint when a run
  ends, beside the one taken when it starts. Done (`run.checkpoint`); left:
  checkpoint status and a capture time budget.
- [Turn diffs](parity.md#diff-panel) and [Diff source (scope) picker](parity.md#diff-pane-diff-statistics-and-inline-review-comments): "Latest turn"
  and "Turn N"; [Per-thread scope persistence](parity.md#diff-panel). Done;
  "Commits ›" waits for git actions.
- [Open diff from a tool call](parity.md#work-rows-tool-calls), [Tool-call diff](parity.md#diff-pane-diff-statistics-and-inline-review-comments),
  [Tool-call diff](parity.md#diff-panel) and [File change rows](parity.md#work-rows-tool-calls).
  Done; left: "Edited/Created X" labels on file change rows.
- [Diff pane empty, loading and error states](parity.md#diff-pane-diff-statistics-and-inline-review-comments) and
  [Banners, empty and error states](parity.md#diff-panel). Done; left: the
  size-limit banner and raw-patch fallback.
- [File links in assistant messages open the turn diff](parity.md#diff-pane-diff-statistics-and-inline-review-comments). Done.

Flows: change `run.checkpoint`, `diff.files`, `app.inspector` and
`app.transcript` (done; turn diffs live in `diff.files` rather than a new
`diff.turn`).

Stored: the end checkpoint and the turn's file totals on the run, as a
`RunDiffed` event (done: `Additive`, fixture `v12`).

Tests: `Fixture` test that a run's end checkpoint is the next run's start
and the turn diff is their difference (done: `orchestrator.rs::turn_diff`); UI
unit test for the scope menu (done: `view.rs::inspector`).

Parallel: capture first; the panel scope and the work-row links after.

Size: M.

## 7. Titles, forks and fresh sessions

Goal: threads get short titles, and any reply can start a new thread or a
fresh session.

Features:

- [Automatic title generation](parity.md#thread-titles) and
  [Text generation model](parity.md#defaults): an effect asks a harness for a title in
  a throwaway session and commits `thread-renamed` unless the user renamed
  it. [Regenerate title](parity.md#thread-titles) follows.
- [Fork from this response](parity.md#message-actions), [Fork](parity.md#session-lifecycle),
  [Fork from this response](parity.md#checkpoints-rewind-and-fork) and [/fork](parity.md#trigger-menus-mentions-pull-requests-commands-skills): a new thread whose
  worktree starts from the run's checkpoint and whose first session gets the
  kept turns as a handoff (`run.handoff`). Needs milestone 6. Done
  (`thread.fork`, `app.fork`, `mcp.fork_thread`) but for /fork, which waits
  for built-in slash commands.
- [Fork titles](parity.md#thread-titles) and the lineage rows in
  [Lifecycle rows](parity.md#layout-and-timeline-structure). Done.
- [Fresh session (/clear)](parity.md#session-lifecycle) and [/clear (fresh session)](parity.md#trigger-menus-mentions-pull-requests-commands-skills).
- Optional: thread option choices become thread-scope setting keys
  ([configuration](configuration.md#milestones) C9).

Flows: add `thread.title`, `thread.fork` and `run.clear`; change
`thread.rename` and `app.transcript`.

Stored: a title `Effect` variant; `ForkThread` and a thread created with
lineage (`ThreadCreated` gains its fork source; `Events` migration).

Tests: `Fixture` tests: the title arrives after the first run and a manual
rename wins; a fork's worktree matches the checkpoint and its first prompt
carries the handoff.

Parallel: titles and fork are independent; /clear is S on its own.

Size: L.

## 8. Reading the transcript

Goal: a transcript that shows commands, approvals and questions in full and
stays fast on long threads.

Features:

- [Streaming command output panel](parity.md#work-rows-tool-calls) and
  [Expanded tool list](parity.md#work-rows-tool-calls), then [Command rows](parity.md#work-rows-tool-calls),
  [Failed command](parity.md#work-rows-tool-calls), and the read, search, web and MCP rows.
  Done for what `ToolDetail` already carries (`app.transcript`, `--scene
  tools`): every row with detail expands to its command and output, target
  and result, or input, also with Enter and Space; a failed command shows
  `exit N`. Left: status verbs, a resize handle, result links and highlights.
- [Code blocks](parity.md#assistant-messages-and-markdown), [Turn fold ("Worked for")](parity.md#layout-and-timeline-structure)
  (text between tool calls now folds; done but for the kept edit and failure rows),
  [User message bubble](parity.md#user-messages) as Markdown with
  [Long message fold](parity.md#user-messages). Done (`--scene reading`):
  code blocks show their language and Copy code on hover, prompts render as
  Markdown and fold past 22rem. Left: a wrap toggle and "Run in terminal".
- [Inline approval card](parity.md#approvals) with the command, paths or diff being
  approved; [Resolved approval rows](parity.md#approvals) and
  [Answered question row](parity.md#questions-user-input-requests). Done but for
  diffs, the cwd and resolved approval rows (`--scene approval`, `--scene
  question-answered`): the card sits in the transcript with the command or paths
  ACP sends, and answered questions collapse to one row.
- [Question panel](parity.md#questions-user-input-requests) options and [Question keyboard paths](parity.md#questions-user-input-requests).
  Done (`--scene question`): radio rows with ⌥N docked above the composer.
- [Virtualized timeline](parity.md#layout-and-timeline-structure), [Paged history](parity.md#layout-and-timeline-structure) and
  [Keyboard scrolling from the composer](parity.md#scrolling-and-navigation).
  Keyboard scrolling is done (`view.rs::scroll`); windowing and paging are left.
- [Find in thread](parity.md#scrolling-and-navigation) and [Stick to bottom](parity.md#scrolling-and-navigation).
  Find is done (`app.find`, `--scene find`): ⌘F, highlights across prompts,
  answers, thoughts and tool detail, Enter and ⌘G to move, folds open on the way.
  Stick to bottom is done: a `Scroll to end` button, and sending scrolls down.
- Polish: [To-do checklist row](parity.md#plans-and-to-do-lists), [Assistant message](parity.md#assistant-messages-and-markdown),
  [Markdown rendering](parity.md#assistant-messages-and-markdown), [File links](parity.md#assistant-messages-and-markdown),
  [External links](parity.md#assistant-messages-and-markdown), [Tables](parity.md#assistant-messages-and-markdown).
  Done but for a "Copy table" action, file-type icons and fetched favicons:
  plans are a "Tasks d/t" row, tables span the column, file links and web
  links have right-click menus, web links a globe or GitHub mark.

Flows: change `app.transcript`, `app.approval`, `approval.request` and
`approval.question`; add `app.find`.

Stored: `ToolDetail` keeps exit codes; `approval-requested` gains the tool
detail and question options (`Events` migrations, new samples).

Tests: adapter unit tests that ACP `request_permission` and Pi dialogs keep
their detail; UI unit tests for windowing and find; a scene for the approval
card.

Parallel: the reading surface (UI only) and the approval and question detail
(adapters, protocol) are separate tracks.

Size: L.

## 9. Triage

Goal: settle, snooze and archive threads reversibly, and find any thread fast.

Settle today removes the worktree, so every reversible verb starts with
reopening a settled thread from its kept `mikage/THREAD` branch.

Features:

- [Settle](parity.md#triage-pin-settle-snooze-archive-delete): reopen, and go to the next thread after settling.
- [Toasts region](parity.md#notifications-and-badges), then [Undo for triage](parity.md#triage-pin-settle-snooze-archive-delete).
- [Snooze menu](parity.md#triage-pin-settle-snooze-archive-delete), [Snoozed state and wake](parity.md#triage-pin-settle-snooze-archive-delete),
  [Custom snooze](parity.md#triage-pin-settle-snooze-archive-delete) and [Snooze options setting](parity.md#triage-pin-settle-snooze-archive-delete).
- [Archive](parity.md#triage-pin-settle-snooze-archive-delete), [Archive page](parity.md#triage-pin-settle-snooze-archive-delete) and
  [Archived threads](parity.md#archive).
- [Inbox sections](parity.md#thread-list-sidebar-inbox) and [Sort order](parity.md#thread-list-sidebar-inbox): a thread that
  starts needing you rises; the shelf sorts by settle time.
- [Row context menu](parity.md#triage-pin-settle-snooze-archive-delete) and [Thread header menu](parity.md#triage-pin-settle-snooze-archive-delete) as the
  verbs land.
- [Project scope filter](parity.md#search-and-filters), [Sidebar thread search](parity.md#search-and-filters) and
  [Unified search](parity.md#command-palette).
- [Auto-settle](parity.md#threads) after reopen and settings storage.

Flows: change `thread.close`, `app.sidebar`, `app.sidebar.settle`,
`app.thread-menu` and `app.palette`; add `thread.reopen`,
`thread.snooze`, `thread.archive` and `app.undo`.

Stored: `ReopenThread`/`ThreadReopened`, `ThreadSnoozed`/`ThreadWoken`,
`ThreadArchived`/`ThreadUnarchived` (`Additive`, samples for each).

Tests: `State` tests for snooze and wake (a pending approval wakes);
`Fixture` test that reopen restores the worktree from the branch; UI unit
tests for undo and search.

Parallel: reopen first. Toasts, search and the scope filter are UI only and
can start at once; snooze and archive after reopen.

Size: L.

## 10. Git actions

Goal: commit, push and pull from thread details, with status-driven actions and
generated messages.

Features:

- [Behind/ahead counts and upstream tracking](parity.md#git-actions-commit-push-pull-publish-and-pr-creation): a `git-status` response
  every git action reads.
- [Push](parity.md#git-actions-commit-push-pull-publish-and-pr-creation), [Pull (fast-forward only)](parity.md#git-actions-commit-push-pull-publish-and-pr-creation),
  [Quick action resolution (primary button)](parity.md#git-actions-commit-push-pull-publish-and-pr-creation),
  [Git action options menu](parity.md#git-actions-commit-push-pull-publish-and-pr-creation), [Success and error feedback](parity.md#git-actions-commit-push-pull-publish-and-pr-creation) and
  [Git actions row (split button in thread details)](parity.md#git-actions-commit-push-pull-publish-and-pr-creation).
- [Commit dialog](parity.md#git-actions-commit-push-pull-publish-and-pr-creation) with a file list, [AI-generated commit message](parity.md#git-actions-commit-push-pull-publish-and-pr-creation)
  (the writer from milestone 7) and [Progress display and Cancel](parity.md#git-actions-commit-push-pull-publish-and-pr-creation).
- [Default-branch confirmation dialog](parity.md#git-actions-commit-push-pull-publish-and-pr-creation) and
  ["Git actions" visibility preference](parity.md#git-actions-commit-push-pull-publish-and-pr-creation).

Flows: change `worktree.commit` and `app.details`; add `worktree.push`,
`worktree.pull` and `worktree.status`.

Stored: `Push` with `WorktreePushed`; `Commit.paths` and the paths on
`WorktreeCommitting` (`Events` migration).

Tests: `Fixture` tests against a bare remote in a temporary directory: push,
fast-forward pull, ahead and behind counts, a partial commit.

Parallel: status first; push and pull beside the commit dialog.

Size: L.

## 11. Review comments

Goal: comment on lines of a diff and send the comments to the agent.

Features:

- [Inline review comments: create](parity.md#diff-pane-diff-statistics-and-inline-review-comments) and [Line review comments](parity.md#diff-panel).
- [Inline review comments: queued in composer](parity.md#diff-pane-diff-statistics-and-inline-review-comments) and
  [Review comment payload](parity.md#diff-panel).
- [Review comment card in sent messages](parity.md#diff-pane-diff-statistics-and-inline-review-comments).

Flows: add `app.review-comment`; change `app.composer.submit` and
`app.transcript`.

Stored: a review comment attachment on the run, if it is stored rather than
rendered into the prompt (`Events` migration of `RunQueued`).

Tests: UI unit tests from comment to composer chip to sent prompt; a scene for
the card.

Parallel: one track. Needs milestone 6 for turn scopes.

Size: M.

## 12. Composer input

Goal: the composer's menus, mentions and attachments match the reference.

Features:

- [Trigger detection](parity.md#trigger-menus-mentions-pull-requests-commands-skills), then [/ command menu](parity.md#trigger-menus-mentions-pull-requests-commands-skills) with
  [/model](parity.md#trigger-menus-mentions-pull-requests-commands-skills), and [@ file and folder search](parity.md#trigger-menus-mentions-pull-requests-commands-skills) with chips.
- [@ thread mentions](parity.md#trigger-menus-mentions-pull-requests-commands-skills) and [@ project mentions](parity.md#trigger-menus-mentions-pull-requests-commands-skills).
- [Attach button](parity.md#attachments-and-context), [Attachment limits](parity.md#attachments-and-context),
  [Image shelf](parity.md#attachments-and-context), [File chips](parity.md#attachments-and-context), [Drop overlay](parity.md#attachments-and-context)
  and [Large paste to file](parity.md#attachments-and-context), gated on Rune clipboard and drop
  support.
- [Model button](parity.md#model-provider-and-traits), [Effort / reasoning](parity.md#model-provider-and-traits),
  [Speed (fast mode)](parity.md#model-provider-and-traits) and [Composer keybindings](parity.md#links-banners-and-settings).
- [Editor and placeholder](parity.md#prompt-editor), [Type and paste to focus](parity.md#prompt-editor),
  [Prompt history recall](parity.md#recall-suggestions-and-stash) and [Responsive footer](parity.md#prompt-editor).
- [Reply to a response](parity.md#prompt-editor) with a reply reference on the run.

Flows: change `app.composer.slash`, `app.composer.attach` and
`app.composer.submit`; add `app.composer.mention`.

Stored: `Run.reply_to` (`Events` migration of `RunQueued`). Attachments
stay server-side paths.

Tests: a `case` table for trigger detection; UI unit tests for chips and
paste.

Parallel: trigger detection first; menus, attachments and pickers after, in
parallel.

Size: L.

## 13. Keyboard

Goal: one keymap with command ids, rebindable, shown everywhere a shortcut is.

Features:

- [Default shortcut table](parity.md#keyboard-shortcuts-and-keybinding-config), then [keybindings.json](parity.md#keyboard-shortcuts-and-keybinding-config),
  then [Keybindings settings page](parity.md#keyboard-shortcuts-and-keybinding-config) and
  [Keybindings editor](parity.md#keybindings). Done: a read-only Keybindings
  page listing every palette action's shortcut.
- [Panel keybindings (defaults)](parity.md#keybindings-and-usage) and [Focus areas (F6)](parity.md#keybindings-and-usage).
- [History navigation](parity.md#window-chrome-and-layout), [Window title](parity.md#window-chrome-and-layout),
  [Status pill (header and title)](parity.md#thread-list-sidebar-inbox) and
  [Application menu](parity.md#desktop-shell).

Flows: add `app.keybindings`; change `app.palette` and every flow whose
shortcut moves.

Stored: none; `keybindings.json` sits beside `settings.json` on the
device.

Tests: a `case` table for key parsing and when-clauses; UI unit test that a
rebinding takes effect.

Parallel: the table first; the file and the page after.

Size: L.

## 14. Right panel and files

Goal: a right panel of tabs that holds the diff, files and later surfaces, and
a file browser with a viewer and editor.

Features:

- [Right panel and surfaces](parity.md#right-panel-framework), [Tab strip](parity.md#right-panel-framework),
  ["Open a surface" launcher](parity.md#right-panel-framework), [Add surface "+" menu](parity.md#right-panel-framework),
  [Close active tab (Mod+W)](parity.md#right-panel-framework) and [Toggle right panel](parity.md#right-panel-framework).
  Started (`--scene launcher`): the Diff tab closes to the launcher, and "+"
  and the launcher list Terminal T and Diff D. Left: the surface model, Files,
  a terminal surface in the panel, ⌘T and ⌘W.
- [Go to file picker](parity.md#file-browser-and-file-viewereditor) (⌘P).
- [Filesystem RPCs](parity.md#file-browser-and-file-viewereditor), [Files surface](parity.md#file-browser-and-file-viewereditor), [File tree](parity.md#file-browser-and-file-viewereditor),
  [Markdown preview](parity.md#file-browser-and-file-viewereditor), [Open at line](parity.md#file-browser-and-file-viewereditor) and
  [Inline editing with autosave](parity.md#file-browser-and-file-viewereditor).
- [Lazy per-file loading for large diffs](parity.md#diff-panel) and
  [Context expansion](parity.md#diff-panel).
- [Thread details card](parity.md#thread-details-card): [Popover placement](parity.md#thread-details-card),
  [Item visibility (16 items)](parity.md#thread-details-card), ["Show in thread details" menu](parity.md#thread-details-card).
- [Open-in-editor split button](parity.md#open-in-editor), [Preferred editor and Mod+O](parity.md#open-in-editor)
  and [Open at a line and file context menus](parity.md#open-in-editor).

Flows: change `app.inspector`, `app.details` and `project.files`; add
`app.files` and `files.read`.

Stored: none in the log; file reads are responses, and panel state is a device
setting.

Tests: `Fixture` tests that file reads stay inside the worktree; UI unit
tests for tabs and the picker.

Parallel: the surface model first; the file stack and the diff loading in
parallel after it.

Size: L.

## 15. Terminals and project actions

Goal: terminals that live in the server and survive the app, and project
scripts and dev servers one click away.

Features:

- [Session persistence (server)](parity.md#terminal) and [Server terminal RPCs](parity.md#terminal).
- [Scrollback](parity.md#terminal), [Copy, paste and selection](parity.md#terminal),
  [Clickable URLs](parity.md#terminal), [Clickable file paths](parity.md#terminal),
  [Close terminal with confirmation](parity.md#terminal) and
  [Add terminal selection to chat](parity.md#terminal). Done in the app's
  drawer (`app.terminal`): wheel scrollback with Jump to bottom, drag, word
  and line selection with ⌘C and a Copy/Paste/Clear menu, URLs and existing
  paths opened on click, and a confirmation before closing a busy shell. Left:
  opening paths at their line, OSC 8 and wrapped links, a scrollbar, the close
  setting, and Add to chat.
- [Project actions control](parity.md#project-scripts-actions-and-dev-servers), [Add/Edit Action dialog](parity.md#project-scripts-actions-and-dev-servers),
  [Running a script](parity.md#project-scripts-actions-and-dev-servers) and [Project actions (scripts)](parity.md#projects-and-project-settings), read
  from `.mikage.toml`.
- [Local server discovery](parity.md#project-scripts-actions-and-dev-servers) and [Servers list](parity.md#project-scripts-actions-and-dev-servers).

Flows: change `app.terminal` and `worktree.setup`; add `terminal.open`
and `project.actions`.

Stored: none in the log; terminal output is a stream with a ring buffer and
log files. Process groups die with `serve` (invariant 5).

Tests: `Fixture` test that a terminal survives a client reconnect; e2e
test that `serve` exit kills terminal children.

Parallel: server terminals first; actions can start on the current drawer.

Size: L.

## 16. Workspaces and branches

Goal: choose where a thread works, switch branches safely, and clean up
worktrees by rule.

Features:

- [Workspace mode selector (composer context strip)](parity.md#worktrees-and-workspace-modes),
  [Workspace mode](parity.md#permissions-workspace-and-host) and [Default workspace](parity.md#threads): Current
  checkout threads skip `git worktree add`. This needs a decision first,
  since mikage is built around a worktree per thread.
- [Shared-checkout busy guard](parity.md#branches-and-checkout), [Deleting a thread that owns a worktree](parity.md#worktrees-and-workspace-modes)
  and [Archiving a thread with a worktree](parity.md#worktrees-and-workspace-modes).
- [BranchPicker search, list and pagination](parity.md#branches-and-checkout),
  [Branch selector in the composer toolbar](parity.md#branches-and-checkout),
  [Create branch from picker](parity.md#branches-and-checkout), [Checkout (local, remote, other worktree)](parity.md#branches-and-checkout)
  and [Base branch for a new worktree (branch picker in worktree mode)](parity.md#worktrees-and-workspace-modes).
- [Worktree cleanup rules](parity.md#worktrees-and-cleanup) (the rest), [Worktree location](parity.md#worktrees-and-cleanup)
  and [Worktree creation and location](parity.md#worktrees-and-workspace-modes).
- [Worktree setup card (progress UI)](parity.md#worktrees-and-workspace-modes),
  [Setup scripts on worktree creation (runOnWorktreeCreate, async)](parity.md#worktrees-and-workspace-modes),
  [Missing worktree recreation and "Workspace folder missing"](parity.md#worktrees-and-workspace-modes) and
  [Temporary branch names, rename, and collisions](parity.md#worktrees-and-workspace-modes).

Flows: change `thread.create`, `worktree.add`, `worktree.setup`,
`worktree.remove`, `project.branches` and `app.composer.branch`; add
`thread.delete` and `worktree.checkout`.

Stored: `CreateThread` gains a workspace (`ThreadCreated` migration);
`SwitchBranch`/`ThreadBranchChanged`; `DeleteThread`/`ThreadDeleted`.

Tests: `Fixture` tests: a current-checkout thread never removes the
checkout; checkout refuses a dirty tree; cleanup rules run under paused time.

Parallel: branch picking and workspace mode are separate tracks once the
decision is made.

Size: L.

## 17. Projects and first run

Goal: manage projects in the app, and get a new user from install to a first
thread.

Features:

- [Project page](parity.md#projects-and-project-settings), [Project settings page](parity.md#projects),
  [Remove project](parity.md#projects-and-project-settings), [Remove project](parity.md#projects) and
  [Projects list](parity.md#projects-and-project-settings).
- [Add project: sources](parity.md#projects), [Add project](parity.md#projects-and-project-settings),
  [New project (git init, README, first commit)](parity.md#projects-from-git-clone-new-project-and-publish) and
  [Add project from the hero](parity.md#new-thread-hero-and-project-chooser).
- [<cli>.json project file](parity.md#projects-and-project-settings) and the rest of `.mikage.toml`.
- [Welcome page](parity.md#empty-states-and-onboarding) and [First-run gate](parity.md#empty-states-and-onboarding).
- [New thread entry](parity.md#new-thread-hero-and-project-chooser) (the Projects picker),
  [Three-column layout](parity.md#window-chrome-and-layout) (the project switcher) and
  [Hero project combobox](parity.md#new-thread-hero-and-project-chooser) search.

Flows: change `project.open` and `app.project.open`; add `project.remove`,
`project.configure` and `app.welcome`.

Stored: `RenameProject`, `ProjectConfigured`, `ProjectRemoved`
(cascading to threads, refused while a run is active).

Tests: `Fixture` test that removing a project ends sessions, removes
worktrees and revokes tokens; UI script for the welcome page.

Parallel: project settings and the welcome page are separate.

Size: L.

## 18. GitHub

Goal: pull requests from a thread, and pull requests as threads, through
`gh`.

Features:

- [Rescan / server discovery](parity.md#git-hosts-accounts-and-source-control-settings) and [GitHub host](parity.md#git-hosts-accounts-and-source-control-settings).
- [Create PR / Commit, push & create PR](parity.md#git-actions-commit-push-pull-publish-and-pr-creation),
  [Thread details PR rows](parity.md#pull-requests-checkout-linking-watching-stacks-and-merge-settings), [Linked items panel (ThreadPullRequestsPanel)](parity.md#pull-requests-checkout-linking-watching-stacks-and-merge-settings)
  and [Agent PR MCP tools](parity.md#pull-requests-checkout-linking-watching-stacks-and-merge-settings).
- [Watching PRs (babysit) — UI](parity.md#pull-requests-checkout-linking-watching-stacks-and-merge-settings) and
  [Watching PRs — server wake and stop rules](parity.md#pull-requests-checkout-linking-watching-stacks-and-merge-settings), on the `task.wake`
  pattern.
- [Publish Repository](parity.md#projects-from-git-clone-new-project-and-publish) and the clone steps in
  [Add Project: host picker](parity.md#projects-from-git-clone-new-project-and-publish).
- Then the [Pull requests page (route and layout)](parity.md#pull-requests-list-detail-and-review), its list, detail and
  [Review composer and review form](parity.md#pull-requests-list-detail-and-review).

Flows: add `pr.create`, `pr.link`, `pr.watch` and `mcp.pull_request`;
change `app.details`.

Stored: `PullRequestLinked { thread, number, url, state }` and its updates;
the PR list itself is a response, not stored.

Tests: e2e against a fake `gh` on `PATH`, as the fake agent stands in for
harnesses.

Parallel: links and creation first; watching and the page after.

Size: L, the page alone L.

## 19. Usage and limits

Goal: know how close a harness is to its limits, and recover when it hits
them.

Features:

- [Context window meter](parity.md#compaction) and [Context window block](parity.md#thread-details-card).
- [Retry a failed run](parity.md#turn-lifecycle) with failure classes.
- [Usage-limit recovery](parity.md#usage-and-rate-limits), [Usage access consent](parity.md#usage-and-rate-limits) and
  [Limits view](parity.md#usage-and-rate-limits), partly blocked on what ACP agents expose.
- [Auto-resume and snooze settings](parity.md#usage-and-rate-limits).

Flows: change `run.complete` and `app.retry`; add `harness.usage`.

Stored: a failure class and `reset_at` on failed runs; a `HarnessUsage`
event.

Tests: adapter unit tests that limit errors classify; `Fixture` test with
paused time that a run re-queues at reset.

Parallel: meter and failure classes first, in parallel.

Size: L.

## 20. Access and pairing

Goal: a second device can connect with its own revocable credential and only
the rights it was given.

Features:

- [Sessions](parity.md#auth-pairing-and-access-control), [Authorization scopes](parity.md#auth-pairing-and-access-control) and
  [Pairing tokens](parity.md#auth-pairing-and-access-control) with `mikage pair`.
- [HTTP routes](parity.md#transport-websocket-rpc-and-http) and [Environment descriptor](parity.md#transport-websocket-rpc-and-http).
- [Pairing page](parity.md#auth-pairing-and-access-control) and [LAN pairing](parity.md#remote-access).
- [Sharing & access page](parity.md#auth-pairing-and-access-control), [Authorized clients list](parity.md#auth-pairing-and-access-control),
  [Create pairing link dialog](parity.md#auth-pairing-and-access-control) and [Sharing & access](parity.md#connections).
- [Tailscale HTTPS](parity.md#remote-access).

Flows: change `server.auth` and `server.shutdown` (scoped); add
`server.pair` and `cli.pair`.

Stored: `sessions` and `pairings` tables (`Sql` migration), with hashed
tokens and codes that are never logged.

Tests: e2e: a paired client connects, a revoked one is refused, a read-only
client cannot send.

Parallel: sessions first; pairing and scopes after; the UI pages last.

Size: L.

## 21. Install and update

Goal: install mikage in one step, keep agents running without the app open,
and update everything from one button.

Features:

- [CLI install scripts and npx](parity.md#packaging-install-updates-and-background-service) and [Desktop installers](parity.md#packaging-install-updates-and-background-service).
- [Background service](parity.md#packaging-install-updates-and-background-service) and [`<cli> up` setup](parity.md#remote-access).
- [Self-update](parity.md#packaging-install-updates-and-background-service), [Desktop auto-update](parity.md#desktop-shell) and
  [Update everything button](parity.md#desktop-shell); [Update everything](parity.md#about-and-updates).
- [About page](parity.md#packaging-install-updates-and-background-service), [Deep links (`<scheme>://`)](parity.md#desktop-shell) and
  [Bundled CLI install](parity.md#desktop-shell).
- [Provider updates](parity.md#settings-providers-page) and [Provider CLI updates](parity.md#packaging-install-updates-and-background-service).

Flows: add `cli.up`, `cli.update` and `app.update`.

Stored: none.

Tests: shellcheck on the install scripts; e2e that `up` installs and starts
a service against a temporary home.

Parallel: release artifacts first; the service and the About page beside
them.

Size: L.

## 22. Scheduled tasks and webhooks

Goal: start agent work on a schedule or from a webhook.

Features:

- [Task form](parity.md#scheduled-tasks), [Schedule types](parity.md#scheduled-tasks), [Run behaviour](parity.md#scheduled-tasks),
  [Destination](parity.md#scheduled-tasks), [Workspace](parity.md#scheduled-tasks), [Row actions](parity.md#scheduled-tasks)
  and [Scheduled tasks list and empty state](parity.md#scheduled-tasks). Done: automations
  (`automation.create`, `automation.fire`, `automation.manage`), the list, empty state and
  templates, created and changed through agents with harness options, in a project or none
  (`app.automations`, `mikage automation edit`). Left: Gate script, a Workspace choice, Base
  branch and a date picker for once.
- [Webhook trigger](parity.md#webhooks), then [Webhook signature](parity.md#webhooks),
  [Webhook filters](parity.md#webhooks) and [Deliveries log](parity.md#webhooks).

Flows: add `schedule.create`, `schedule.run` and `webhook.deliver`.

Stored: a `Schedule` type with create, update and delete events; a webhook
token per task.

Tests: `Fixture` tests with paused time for each schedule type; e2e for a
signed webhook.

Parallel: schedules first; webhooks after the run behaviour.

Size: L.

## 23. Common polish

Goal: the common features no milestone above needed, roughly by value per
cost.

- Navigation: [Row hover card](parity.md#thread-list-sidebar-inbox), [Unread state](parity.md#thread-list-sidebar-inbox),
  [In-app notifications](parity.md#notifications-and-badges), [Actions-only filter](parity.md#command-palette),
  [Recent searches](parity.md#search-and-filters), [Multi-select and bulk actions](parity.md#thread-list-sidebar-inbox),
  [Drag and drop in the list](parity.md#thread-list-sidebar-inbox),
  [Copy thread reference](parity.md#triage-pin-settle-snooze-archive-delete), [Drop folders to add projects](parity.md#projects).
- Composer: [Unsent draft in sidebar](parity.md#drafts-and-persistence), [Prompt stash](parity.md#recall-suggestions-and-stash),
  [Send variants](parity.md#send-stop-steer-and-queue), [Multi-model draft (fan-out)](parity.md#new-thread-hero-and-project-chooser),
  [@ model mentions](parity.md#trigger-menus-mentions-pull-requests-commands-skills), [$ skills](parity.md#trigger-menus-mentions-pull-requests-commands-skills),
  [Cite assistant text](parity.md#prompt-editor), [Prompt links](parity.md#links-banners-and-settings).
- Transcript: [Images and media in replies](parity.md#assistant-messages-and-markdown),
  [Expanded image viewer](parity.md#assistant-messages-and-markdown), [Context compaction row](parity.md#layout-and-timeline-structure),
  [Provider retries](parity.md#errors-retries-and-stopping), [Timeline minimap](parity.md#scrolling-and-navigation),
  [Proposed plan card](parity.md#plans-and-to-do-lists), [Decline with feedback](parity.md#approvals),
  [Tool call visibility setting](parity.md#work-rows-tool-calls).
- Providers: [Subagents](parity.md#background-tasks-and-subagents), [Manual and automatic compaction](parity.md#compaction),
  [Idle compaction (Claude)](parity.md#compaction), [Custom models](parity.md#models),
  [Provider slash commands and skills](parity.md#turn-lifecycle).
- Git and panels: [Commits submenu](parity.md#diff-pane-diff-statistics-and-inline-review-comments), [File tree](parity.md#diff-pane-diff-statistics-and-inline-review-comments),
  [Hide test files](parity.md#diff-pane-diff-statistics-and-inline-review-comments), [Find in diff](parity.md#diff-pane-diff-statistics-and-inline-review-comments), [Live refresh](parity.md#diff-pane-diff-statistics-and-inline-review-comments),
  [Diff display defaults](parity.md#diffs--pull-requests), [Copy file path](parity.md#diff-panel),
  [File header context menu](parity.md#diff-panel).
- Settings: [Time format](parity.md#general), [Confirmations](parity.md#general),
  [Layout widths](parity.md#appearance-and-themes), [Restore device defaults](parity.md#settings-shell),
  [Settings search](parity.md#settings-shell), [Keep awake while agents work](parity.md#maintenance-and-diagnostics),
  [Diagnostics](parity.md#maintenance-and-diagnostics), [Tools (MCP servers)](parity.md#agents-panes-brief).
- Themes ([configuration](configuration.md#milestones) C10): [Theme gallery](parity.md#appearance-and-themes) and
  [Theme editor](parity.md#appearance-and-themes) as `theme.*` setting keys, with the ink palette as the default.
- Platform: [Thread scripting exit codes](parity.md#cli),
  [Server trace file and `trace summary`](parity.md#telemetry-privacy-and-diagnostics),
  [`<cli> doctor` repair](parity.md#persistence-and-migrations), [Reclaim database space](parity.md#persistence-and-migrations),
  [User MCP servers for agents](parity.md#mcp-tools-exposed-to-agents), [Outside agents over OAuth MCP](parity.md#auth-pairing-and-access-control).

Each item names its own flows, storage and tests in its parity line; most are
UI only. Any two can run in parallel.

Size: several L.

## 24. Several machines

Goal: one app that holds several servers, then threads that move between them.

Features:

- [Environments page (map and list)](parity.md#multiple-environments-and-machines), [Add Environment (remote link)](parity.md#multiple-environments-and-machines),
  [Saved environment rows](parity.md#multiple-environments-and-machines) and [Environments](parity.md#connections).
- [Multiple routes with failover](parity.md#multiple-environments-and-machines).
- [Desktop-managed SSH environments](parity.md#remote-access) ([ideas.md](ideas.md),
  "Single-binary remotes").
- [Mobile app](parity.md#mobile-brief) ([ideas.md](ideas.md), "One UI on every surface"),
  after pairing, scopes and [Attachment and asset URLs](parity.md#transport-websocket-rpc-and-http).
- [Linked environments](parity.md#multiple-environments-and-machines), [Agent delegation to linked machines](parity.md#multiple-environments-and-machines)
  and [Continue on another machine (thread handoff)](parity.md#multiple-environments-and-machines): these add a
  dependency edge between servers and need a Layers decision first.

Flows: add `app.environments` and `cli.environment`.

Stored: client-side environment records; linking adds server-to-server
credentials (`Sql` migration).

Tests: e2e with two servers on port 0 and two data directories.

Parallel: the environments page and SSH are separate.

Size: XL.

Deliberately last
-----------------

- **Delete.** [Delete](parity.md#triage-pin-settle-snooze-archive-delete) clears history, which the append-only log
  (invariant 1) forbids. It needs a redaction design (rewriting or tombstoning
  a thread's events) before any code. Archive covers the daily need.
- **Browser preview.** [Browser surface](parity.md#browser-preview) and everything under it are
  core in the reference app, but Rune has no webview. It needs a server-side
  headless browser streamed to a canvas, or a webview in Rune, plus the MCP
  preview tools. Revisit when Rune can host one.
- **Run reconciliation and provider switch.** [Run reconciliation](parity.md#recovery-after-restart)
  and [Provider switch with portable handoff](parity.md#session-lifecycle) are deliberate
  differences (invariants 5 and 7). They are built only if those invariants
  change; the handoff text already exists.
- **Issues and hosts beyond GitHub.** [Issues page: list](parity.md#issue-trackers-and-the-issues-page), Linear and
  Jira, and [GitLab host](parity.md#git-hosts-accounts-and-source-control-settings) and the rest come after milestone 18 proves the
  GitHub path.
- **Stacked pull requests** ([Stacks (stack popover and stack menu)](parity.md#pull-requests-checkout-linking-watching-stacks-and-merge-settings)).
- **Voice.** [Dictation button](parity.md#voice-input), [Voice setup and model download](parity.md#voice-input)
  and [Transcription](parity.md#voice).
- **Niche items** in every area, on demand.

Out of scope
------------

These stay out unless the [vision](vision.md) changes. Most were set aside by
the first gap analysis on 2026-12-17, and each reason still holds.

- **A hosted relay, account or connect service**, and what depends on it:
  [Connect (hosted relay)](parity.md#remote-access), [Guest links](parity.md#auth-pairing-and-access-control),
  [Push notifications and Live Activities](parity.md#mobile-brief) and
  [Product usage telemetry](parity.md#telemetry-privacy-and-diagnostics). mikage is not a service
  ([vision](vision.md#what-mikage-is-not)).
- **Community themes**: [Add theme: community search and file import](parity.md#appearance-and-themes)
  needs a hosted catalogue. Palettes and colour overrides are settings
  (milestone 23).
- **Device simulators** ([Device surface](parity.md#right-panel-framework)): platform SDKs and a
  screen stream for a job that is not directing agents.
- **Office, PDF and EPUB viewers** ([PDF viewer](parity.md#file-browser-and-file-viewereditor),
  [Office, notebooks, EPUB, Mermaid, archives, SQLite](parity.md#file-browser-and-file-viewereditor)): the file
  viewer covers text, Markdown and images; documents open in their own apps.
- **HTML renders and MCP apps** ([HTML renders](parity.md#assistant-messages-and-markdown),
  [MCP apps](parity.md#assistant-messages-and-markdown)): they need a web runtime inside the transcript.
- **Labs and vendor integrations**: [Workflows](parity.md#workflows-labs), [SnapShots](parity.md#agents-panes-brief) and
  1Password ([Secrets](parity.md#connections)).
- **Managed policy** ([Machine-wide managed policy](parity.md#managed-policy)): a
  single-user tool on machines its user owns has no fleet to manage.
- **UI languages** ([Desktop UI languages](parity.md#desktop-shell)): the copy is one voice,
  in English ([design §3](design/README.md#3-voice)).
- **Home Screen widgets** ([Home Screen widgets](parity.md#mobile-brief)): they would
  follow the mobile app, which is itself last.
- **Load balancing** ([Load balancing](parity.md#multiple-environments-and-machines)): one server per machine;
  delegation to linked machines spreads work.
- **The in-app browser's plumbing**: [`BROWSER` shim](parity.md#cli),
  [Default browser (macOS)](parity.md#desktop-shell) and
  [Preview tunnel and port forwarding](parity.md#remote-access), for as long as browser
  preview is deferred.

Coverage debt
-------------

Flows whose riskiest path has no test, moved here from flows.md. The layer in
brackets is the cheapest one that can cover it. Items tied to a milestone land
with it; the rest can be cleared at any time, most dangerous first.

1. `app.connect` [UI script]: starting a server when none runs and replacing
   a server of a different build. The data directory lock now stops two servers
   sharing a log, but the UI tests only attach to a server of the same build. With
   milestone 1.
2. `server.subscribe` [unit, e2e]: a subscriber that falls 1024 events
   behind is disconnected and nothing resubscribes; the fake agent's
   `flood N` prompt produces the load, but no test drives it. With
   milestone 1.
3. `worktree.add`, `worktree.setup` [e2e]: a failed worktree or setup
   command should fail the next send with
   ``worktree for thread `ID` failed: MESSAGE``; `.mikage.toml` setup has
   no e2e test. With milestone 16.
4. `task.delegate`, `task.wake`, `task.message`, `task.cancel` [e2e]:
   these tools are tested against the orchestrator, not through an agent
   calling `mcp.listener`; `tests/mcp.rs::mcp` shows the fake agent's
   `mcp TOOL` prompt can. `mcp-bridge` has no e2e test. With milestone 1,
   beside the mode ceiling.
5. `cli.run` [e2e]: the approval prompt on stdin and Ctrl-C.
6. `cli.thread-watch` [e2e]: its streamed text and `--json` lines are
   asserted only across a restart.
7. `app.composer.submit`, `app.composer.branch`, `project.branches`
   [unit, UI script]: creating a thread from the hero, with a base branch and
   picker choices, and `Repository::branches` ordering and filtering. With
   milestones 2 and 16.
8. `approval.question` [e2e]: ACP permission requests carry no text input,
   so the fake agent cannot ask a question; only Pi and UI unit tests do. With
   milestone 8.
9. `app.unread` [unit]: the app sends `view-thread` once per run, only while
   focused and connected.
10. `app.details` [UI script]: the details card, editor chooser, branch copy,
    commit options and changes toggle. With milestone 10.
11. `cli.thread-new`, `cli.thread-send`, `cli.thread-show` [e2e]:
    `--base`, `--json` and the error messages.
12. `server.serve` [e2e]: default addresses and `failed to bind`. With
    milestone 1.
13. `harness.pi` [unit]: manual mode, and the `select` and `input`
    dialogs.
14. `app.notify` [unit]: the dock badge count and notification clicks. With
    milestone 4.
15. `cli.mcp-bridge` [e2e]: the missing-variable errors.
