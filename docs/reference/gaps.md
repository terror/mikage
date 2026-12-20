# mikage gap analysis against the reference app

Date: 2026-12-17. Inputs: the eight reference feature maps in docs/reference/, the mikage source at 3f3cc1a (crates/*/src, src/), and docs/design/README.md.

## 0. What mikage has today (ground truth)

- **Protocol** (mikage-protocol): Commands are OpenProject, CreateThread, CloseThread, StartSession, EndSession, Prompt, Cancel and Resolve. Events are ProjectCreated, ThreadCreated, ThreadClosed, SessionStarted, SessionEnded, RunStarted, RunCompleted/RunFailed (each carrying the whole transcript), ApprovalRequested and ApprovalResolved. A \`Record\` is a sequence number plus an event, with no timestamp. Live \`Update\`s (message chunk, thought chunk, tool call id/status/title) are broadcast but never persisted. \`State\` is a pure projection of the event log.
- **Server** (mikage-server): an append-only SQLite log and a WebSocket RPC with a bearer token stored in <data>/token, on 127.0.0.1:7271. Each thread gets a worktree on branch \`mikage/<id>\`, cut from the project checkout's HEAD. One supervisor task runs per ACP session. Approvals pass the native options through unchanged. Cancel sends session/cancel and declines pending approvals. On startup, recovery marks running runs failed, declines pending approvals and ends sessions. Each session's agent stderr goes to a log file.
- **Harnesses**: claude-code, codex and pi, through \`npx\` ACP adapters, hardcoded in \`Harness::builtins()\`. Agent capabilities are read during \`initialize\` and then dropped: the daemon never uses them and never sends them to clients. Client capabilities say no fs and no terminal. mikage-provider-pi is an empty crate.
- **CLI**: \`mikage serve [--address]\` and \`mikage run [--harness] [--repository] PROMPT\`. \`run\` is one-shot: it creates a thread, streams the reply, asks for approvals on stdin and cancels on Ctrl-C.
- **UI** (mikage-ui, Rune): a sidebar of projects sorted by name with their threads under them (closed threads are shown too), plus a text field to open a project by path. It has a harness picker (new-thread screen only), a single-line composer, and a transcript of plain text: thoughts as grey text, tool calls as "title · status word". It also has approval cards with native option buttons and Decline, a Stop button, and one error row. If no server is running, the UI starts one **in-process**.

Bugs and sharp edges found while reading. Each is folded into the plan below.
1. When the UI starts the server in-process, quitting the app kills every running agent. This breaks the principle that agents keep running without a connected client.
2. Live transcripts exist only in the supervisor's memory until the run ends. After a crash or kill, recovery writes an **empty** transcript, because \`State\` only learns the transcript at RunCompleted. A client that connects mid-run never sees the chunks sent before it connected.
3. A prompt sent while a run is busy is queued only implicitly, in the supervisor's mpsc channel. RunStarted is appended at once, so two runs show "Running". The UI clears the session's live stream on every RunStarted, which wipes the stream of the run that is actually executing. Cancel on a queued run returns Ok but does nothing, and the run executes later.
4. Sessions are never resumed. After a restart, or after a session ends, a follow-up starts a **fresh ACP session with no context**. The UI also lets the user pick a different harness for an existing thread, which silently drops the context too.
5. Subscribe always replays the whole log, full transcripts included, so client startup grows with history.

## 1. Feature map

Status: **done** / **partial** / **missing**. "Ref" is the reference app's centrality (core / common / niche).

### 1.1 Providers, sessions, runs

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Multiple harnesses behind one abstraction | core | partial | claude-code, codex and pi over ACP. Hardcoded list, no user-defined ACP command |
| Capability negotiation | core | partial | Read at \`initialize\`, then dropped. Clients never see it |
| Provider instances / multi-account | common | missing | |
| Provider health / install / auth probe | core | missing | ACP \`authenticate\` is not handled. Auth errors only show up as RunFailed text |
| Model catalog and model picker | core | missing | ACP session config options and \`set_model\` are not used |
| Reasoning effort / traits | core | missing | Some adapters expose these as config options |
| Permission (runtime) mode | core | missing | ACP session modes (default/acceptEdits/plan/bypass on claude-code) are ignored |
| Plan / interaction mode | common | missing | An ACP mode on claude-code |
| Send prompt | core | done | Prompt{session,text} returns RunStarted |
| Lazy session open, idle release, resume | core | partial | The client must StartSession itself. Sessions are never resumed (bug 4) |
| Queue follow-ups | core | partial | Implicit and buggy (bug 3) |
| Steer the active turn | core | missing | ACP has no mid-turn injection. Could be emulated as cancel then resend |
| Stop / interrupt | core | done | No force-stop escalation and no "Stopping…" state |
| Approvals with native options | core | partial | Title only: no tool kind, command, path or diff. Declined on restart |
| Remember approval (project scope) | common | missing | Native AllowAlways options pass through |
| Agent questions / elicitation | common | missing | |
| Streaming text and thoughts | core | done | Not persisted until the run ends (bug 2) |
| Tool calls: kind, input, output, diff, locations | core | partial | Only id, status and title |
| Plans / to-do lists | common | missing | ACP \`plan\` updates are dropped in normalize |
| Slash command discovery | common | missing | ACP \`available_commands_update\` is dropped |
| Native subagents | common | missing | |
| Delegated tasks (agent starts threads via MCP) | common | missing | Plan phase 7 |
| Restart recovery / continuation | common | partial | Fails running runs. No continuation |
| Usage-limit detection and auto-resume | common | missing | |
| Thread titles (generated) | common | missing | Title is the first prompt, whole |
| Fork thread | common | missing | ACP \`session/fork\` is unstable |
| Provider switch with context handoff | common | missing | Switching drops context (bug 4) |
| Compaction (/compact, auto) | common | missing | Typed "/compact" may pass through as text |
| Per-turn git checkpoints | core | missing | |
| Rollback / rewind | common | missing | |
| Background agent tasks roster | common | missing | |
| Keep machine awake while running | common | missing | |
| Image and file attachments | core | missing | ImagePrompts is detected only |
| Document text extraction | common | missing | |
| Token usage / context window meter | common | missing | |
| Usage-limit windows | common | missing | |
| Import existing agent sessions | common | missing | ListSessions is detected only |
| Event-sourced core with cursors | infra | done | No outbox/effect worker, no timestamps, no snapshots or paging (bug 5) |
| Raw protocol logs | niche | partial | Per-session stderr log |
| Prompt suggestions | niche | missing | |
| Structured run output | niche | missing | |

### 1.2 Composer

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Multiline editor (rich Markdown in ref) | core | partial | Single-line TextEdit. The design calls for an auto-grow TextArea |
| Send key config / Shift+Enter newline | core | missing | |
| Per-thread persistent drafts | core | missing | One composer buffer shared by all threads |
| Stop button in place of send | core | done | A separate button, not the morphing send button |
| Harness picker | core | partial | New-thread screen only. Not locked once a thread has a session |
| Model picker / effort / permission mode | core | missing | |
| Workspace choice (worktree vs local, base branch) | common | partial | Always a new worktree from HEAD |
| @file mentions | core | missing | |
| / commands (built-in and provider) | core | missing | |
| Skills ($) | common | missing | |
| @thread / @model / @project mentions | common | missing | |
| #PR mentions | common | missing | |
| Image and file attach, paste, drop | core | missing | |
| Large paste folds into a file | common | missing | |
| Queued messages panel | common | missing | |
| Prompt history (Up arrow) | common | missing | |
| Prompt stash | niche | missing | |
| Multi-model fan-out send | common | missing | |
| Approvals and questions in the composer | core | partial | Approval cards above the composer. No keys, no typing guard |
| Banner stack (offline, provider status, limits) | common | partial | One error row |
| Dictation / voice | common | missing | |
| Context chips (terminal, review comments, cite) | common | missing | |

### 1.3 Transcript

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Timeline of runs | core | partial | Every run rendered in one scroll, not virtualized |
| Auto-follow while streaming | core | done | stick_bottom. No scroll-to-end button |
| Mid-run reconnect shows earlier output | core | missing | Bug 2 |
| User bubble | core | partial | A card |
| Markdown rendering, code blocks, copy | core | missing | Plain text |
| File link chips | core | missing | |
| Tool call grouping and inspector | core | partial | One flat row per call |
| Thinking rows (collapsed preview) | core | partial | Raw text, never collapsed |
| Turn fold ("Worked for 3m") | core | missing | Needs timestamps |
| Live elapsed timers | core | missing | No timestamps |
| Run status / stop reason | core | done | Shown as a Debug string |
| Copy message / response | core | missing | |
| Edit from here (rewind) | core | missing | |
| Per-tool-call diff | common | missing | |
| Plan card / task list | common | missing | |
| Question panel | common | missing | |
| Error, usage-limit and provider banners | common | partial | |
| Context window and token usage | common | missing | |
| Compaction divider | common | missing | |
| Subagent rows | common | missing | |
| Fork / reply / cite actions | common | missing | |
| Find in thread, turn navigation, minimap | common | missing | |
| Timestamps on messages | core | missing | |
| Read aloud, HTML renders, MCP apps | niche | missing | |

### 1.4 Navigation and app

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Sidebar of threads | core | partial | Grouped by project and sorted by name. Closed threads are listed as if open |
| Status pills (needs you / working / failed) | core | missing | |
| Unread state | common | missing | |
| Rename thread | core | missing | |
| Close / archive / reopen / delete | core | partial | CloseThread exists (removes the worktree). No UI, no reopen |
| Pin / settle / snooze / auto-settle | core | missing | |
| Thread search (title and content) | core | missing | |
| Keyboard nav, ⌘1–9, next/prev | common | missing | |
| New thread | core | partial | Select a project, then type |
| Add project (browse / clone / new repo) | core | partial | Path text field with ~ expansion |
| Project settings and defaults | common | missing | |
| Project scripts / actions | common | missing | |
| Command palette | core | missing | Specified in design 9.20 |
| Keybindings (and editor) | core | missing | Specified in design 12 |
| Settings UI | core | missing | |
| Themes | core | partial | System light/dark tokens. The design specifies one palette |
| System notifications, sound, dock badge | common | missing | |
| Now view (design 9.19) | n/a | missing | mikage's own take on the Working shelf |
| Onboarding / welcome / empty states | core | partial | One empty-state line |
| i18n | common | missing | |

### 1.5 Panels and tools

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Right panel framework (tabs) | core | missing | The design plans an inspector SplitView |
| Diff panel (turn, uncommitted, branch, commits) | core | missing | |
| Inline review comments sent to the agent | common | missing | |
| Terminal drawer / tabs | core | missing | |
| Browser preview, annotate, record | core | missing | |
| File explorer, viewer, editor | core | missing | |
| Open in editor / reveal / copy path | common | missing | |
| Thread details card | common | missing | |
| Subagents panel / side chat | common | missing | |
| PR detail / list, issues | common | missing | |
| Device simulators | niche | missing | |
| Workflows, scheduled tasks | niche | missing | |
| Usage page | common | missing | |
| Diagnostics | niche | partial | Session logs on disk |

### 1.6 Git and source control

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Worktree per thread | core | done | data/worktrees/<id>, branch mikage/<id> |
| Worktree removal on close | common | done | The branch is kept |
| Base ref choice / start from remote | core | missing | |
| Local-checkout mode | core | missing | Always a worktree. Arguably fine |
| Worktree setup script (deps, .env) | common | missing | |
| Live git status / diffstat | core | missing | |
| Branch picker / create / rename | core | missing | |
| Commit / push / PR in one action | core | missing | |
| AI commit messages and PR text | core | missing | |
| Auto-link created PR to thread | core | missing | |
| PR review UI, checks, CI logs, merge | core | missing | |
| Checkout a PR into a thread | common | missing | |
| Issues and trackers (GitHub, Linear, Jira) | common | missing | |
| Many git hosts | common | missing | |
| Secrets (1Password refs) | niche | missing | |

### 1.7 Platform

| Feature | Ref | mikage | Notes |
|---|---|---|---|
| Headless server | core | done | \`mikage serve\` |
| Desktop app with a server that outlives it | core | partial | The server is in-process (bug 1) |
| Multi-client live sync | core | done | Every client follows the same log |
| Background service (launchd/systemd) | core | missing | |
| CLI host scripting (thread list/send/show) | common | partial | Only one-shot \`run\` |
| LAN / Tailscale access | common | partial | \`--address\` can bind any interface. The token must be copied by hand. No TLS |
| Pairing / QR / scoped tokens | core | missing | |
| Cloud relay | core | missing | Out of scope |
| SSH remote environments | common | missing | |
| Mobile app, push, widgets | core | missing | Plan phase 8 |
| Auto-update / packaging | core | missing | |
| Outside agents over MCP | common | missing | |
| Guest links, deep links, prompt links | niche | missing | |

## 2. Prioritized list

Scoring: how often a developer running 3–6 agents at once hits it every day, and how well it fits the architecture (event log, headless server with native clients, harness-agnostic ACP). Sizes: S is under a day, M is 1–3 days, L is more.

### P0: the core daily-driver loop
See section 4 for the implementation sketches.

1. **Server outlives the app** (S)
2. **Durable live transcripts and timestamps** (M)
3. **Thread-owned sessions that resume** (M)
4. **Explicit queue** (S)
5. **Rich tool calls, approval detail, plans** (M)
6. **Mode and model pickers** (M)
7. **Markdown answers, turn folds, copy** (M)
8. **Worktree diff review** (M/L)
9. **Attention: status sidebar and notifications** (M)
10. **Thread lifecycle basics** (S)
11. **Open the worktree elsewhere** (S)
12. **Composer basics** (S)

### P1: important

1. Harness config and availability probe (S)
2. CLI host scripting (M)
3. Command palette and keymap (M)
4. Now view (S)
5. Base branch and setup script (S/M)
6. Slash commands (S)
7. Attachments and @file mentions (M)
8. Per-run checkpoints and run diff (M)
9. Commit, push, PR (M)
10. Background service and keep-awake (S)
11. Retry and failure blocks (S)
12. Log snapshots and lazy transcripts (M)
13. Usage and context meter (S, verify)

### P2: nice to have

An integrated terminal panel (PTY on the server, streamed over WebSocket). A file viewer and quick-open. PR review with checks, CI logs and merge. Watch a linked PR and wake the agent. Fork (ACP session/fork) and rewind/rollback on top of the checkpoints. Provider switch with a portable handoff. Multi-model fan-out send (N threads from one prompt). Subagents and MCP delegation (phase 7). Agent questions and elicitation. Pin, snooze and settle shelves. Thread content search. Find in thread. Prompt history. Generated titles. Usage-limit auto-resume. Import sessions through ACP list/load. Remote pairing (LAN/Tailscale, scoped tokens, TLS). A settings UI. Inline review comments on diffs sent to the composer. Thread details card.

### P3: skip, or not aligned

Browser preview with annotation and recording. Device simulators. A cloud relay or hosted connect service. A mobile app (phase 8, after remote pairing). Voice dictation and read aloud. Office, PDF and EPUB viewers. Issue trackers (Linear, Jira). Many git hosts beyond GitHub via gh. Stacked PRs. A workflows engine and scheduled tasks. Guest links. i18n. A theme editor or gallery (the design fixes one ink palette). SnapShots. Managed policy and MDM. 1Password secrets. HTML renders and MCP apps. Prompt stash. Home widgets. Rich prompt Markdown with RTL. Load balancing across machines.

## 3. Build order

Each step is one or two commits and is verified end to end: \`mikage serve\` plus \`mikage run\` against a real agent in a scratch repo, and a headless Rune script with a snapshot.

**P0**
1. Server outlives the app. Verify: start a run from the UI, quit, relaunch, and see it completed.
2. Record timestamps and the explicit queue. Verify: send three prompts, cancel the middle one, check order and elapsed times.
3. Live snapshot on subscribe and RunItem persistence. Verify: \`kill -9\` the server mid-run and see the partial transcript after restart. Connect the UI mid-run and see the earlier text.
4. Thread-owned harness, Send{thread}, session resume. Verify: restart, then ask "what did I ask before?" on claude-code and codex. The pi fallback handoff answers too.
5. Composer basics, rename, close/reopen, closed shelf, open in editor and terminal. Verify with a UI script.
6. Rich tool calls, approval wells, plan items. Verify: claude-code in default mode shows the edit diff in the approval card.
7. Mode and model pickers. Verify: with acceptEdits set, an edit runs with no approval. Switch the model and see it in the run detail.
8. Markdown, turn folds, copy. Verify with a snapshot of a code-heavy answer.
9. Diffstat event, header chip, diff inspector. Verify: an agent edits two files, the chip shows +N −M, and the inspector lists both.
10. Status sidebar, ThreadViewed, notifications and badge. Verify: two threads, one waiting for approval, sorted first and notified while the window is unfocused.

**P1**
11. harnesses.toml, the probe, Retry.
12. \`mikage thread\` CLI.
13. Command palette and keymap, then the Now view.
14. Base branch and setup script.
15. Slash commands, then image paste, then @file mentions.
16. Per-run checkpoints and the run diff scope.
17. Commit, push, PR, and the PR chip.
18. Service install and keep-awake.
19. Log snapshots and lazy transcripts.
20. Usage and context meter.

Why this order: steps 1–4 make the data trustworthy (nothing lost, context kept). Every later UI feature reads that data, and doing them late would mean migrating events twice. Steps 6–9 then give the operator what they need to supervise agents without opening a terminal. Step 10 makes running several agents at once bearable. P1 widens the loop: input richness, git shipping, scripting.

## 4. Implementation sketches

### P0

1. **Server outlives the app** (S). mikage-ui/backend.rs: when connecting fails, spawn the \`mikage serve\` binary detached (setsid, with the data dir passed through), poll the port, then connect. Drop the in-process Daemon and Server. The UI shows "starting server…". Fixes bug 1.
2. **Durable live transcripts and timestamps** (M). mikage-server/store.rs: add an \`at\` column (unix ms) and return \`Record { at, event, sequence }\`. A schema bump fills old rows with null. Add \`Event::RunItem { run, item }\`, appended when an item completes (message or thought boundary, tool call reaching a terminal status) and on a 2s timer for long text. RunCompleted stops carrying the transcript, and State builds Run.transcript from RunItems. Subscribe responds with \`Response::Subscribed { live: BTreeMap<RunId, Transcript> }\`, the in-flight tails, so a client that joins mid-run can render it. Fixes bug 2. The UI keys streams by RunId.
3. **Thread-owned sessions that resume** (M). The harness moves onto \`ThreadCreated { harness, base, branch }\`. SessionStarted stores \`acp_session: String\` and the capabilities. Add \`Command::Send { thread, text }\`: the daemon reuses the live session. Otherwise it reattaches with \`session/load\` when LoadSession is supported (replayed updates are suppressed), or \`session/resume\` when unstable resume is supported. Otherwise it opens a new session and prepends a budgeted handoff (prior prompts and final answers rendered as text, capped at about 16k tokens). Recovery appends \`SessionDetached\` instead of ending the session. StartSession, EndSession and Prompt stay as low-level commands. The UI just calls Send. Fixes bug 4.
4. **Explicit queue** (S). Add \`Event::RunQueued\`. RunStarted is appended only when the supervisor dequeues. Add \`RunState::Queued\`, and Cancel on a queued run appends \`RunCancelled\`, which the supervisor skips. UI: a queued list above the composer, each row with remove. Steer is left out (no ACP support). Fixes bug 3.
5. **Rich tool calls, approval detail, plans** (M). Protocol: \`Item::ToolCall\` gains \`kind\` (read, edit, delete, move, search, execute, think, fetch, other), \`raw_input: Option<Value>\`, \`content: Vec<ToolContent>\` (\`Text\`, \`Diff { path, old, new }\`, \`Terminal\`) and \`locations\`. Add \`Item::Plan { entries }\`. ApprovalRequested carries the tool call snapshot. mikage-provider-acp/normalize.rs maps the ACP fields. UI: work rows with an icon per kind; consecutive calls grouped as "Read 5 files · ran 2 commands"; click to expand into the input, output or diff; approval card command well (design 9.11).
6. **Mode and model pickers** (M). Read \`modes\` and config options (models) from the NewSession or LoadSession response into \`Event::SessionConfigured { session, modes, mode, models, model }\`. Handle \`current_mode_update\`. Add \`Command::SetMode { thread, mode }\` and \`SetModel { thread, model }\`, sent to ACP set_mode / set_config_option. If no session is live, store them as \`ThreadConfigured\` and apply them on session start. UI: mode and model chips in the composer footer next to the locked harness chip. Never emulate a mode a harness lacks.
7. **Markdown answers, turn folds, copy** (M). mikage-ui: pulldown-cmark turned into Rune elements (paragraphs, lists, headings, inline code, fenced code in mono with copy, links). Completed runs fold their work rows into "Worked for 1m 04s · 12 steps". Edits and failures stay visible. Copy on hover for prompts and answers.
8. **Worktree diff review** (M/L). Record the base commit in ThreadCreated. Add \`Command::Diff { thread, scope: Uncommitted | Branch }\` returning \`Response::Diff { files: Vec<FileDiff> }\`, built from \`git diff --merge-base <base>\` plus untracked files. After each run the daemon appends \`WorktreeChanged { thread, files, additions, deletions }\` (numstat), so chips update without polling. UI: a +N −M chip in the thread header and an inspector SplitView (FileTree plus a unified DiffView, design 9.21).
9. **Attention: status sidebar and notifications** (M). Add \`State::thread_status(thread)\` returning NeedsYou, Working, Failed, Unread or Idle. Unread comes from \`Event::ThreadViewed { thread, sequence }\`, kept on the server so it syncs across clients. Sidebar: status glyphs, sorted by attention, live elapsed, closed shelf (design 9.2). Send a system notification and set the dock badge on ApprovalRequested, RunCompleted or RunFailed while the window is unfocused (rune-notify, verify first).
10. **Thread lifecycle basics** (S). \`RenameThread\` / \`ThreadRenamed\`. Titles default to the first line, cut to 60 chars. A close button with an undo toast. \`ReopenThread\` re-adds the worktree from the kept branch and appends \`ThreadReopened\`. The closed shelf.
11. **Open the worktree elsewhere** (S). UI-only actions: open in the editor (\`$VISUAL\`, \`code\`, \`zed\`, configurable), open a terminal there, reveal in Finder, copy the path (⌘E / ⌘⇧C). This is the escape hatch that stands in for a terminal and file viewer.
12. **Composer basics** (S). An auto-grow TextArea, Shift+Enter for a newline, client-side drafts per thread (\`HashMap<ThreadId, TextEdit>\`), and the harness chip locked once the thread has a session.

### P1

1. **Harness config and availability probe** (S). Read \`<data>/harnesses.toml\` for extra ACP commands (args, env), so gemini, opencode or local builds plug in. On startup, run \`initialize\` against each harness and append \`HarnessProbed { name, version, auth_methods, error }\`. Clients list harnesses from State. Surface auth-required errors as "Sign in: run \`claude /login\`".
2. **CLI host scripting** (M). \`mikage thread list|new|send|show|watch|close [--json]\` over mikage-client. Agents and scripts can then drive mikage, which fits the supermalleable goal.
3. **Command palette and keymap** (M). ⌘K over threads, projects and actions (design 9.20). Keys: ⌘1–9, ⌘N, Esc to stop, ↩ / ⌘↩ / ⌘⌫ on approvals, ⌘⇧A for the next thing that needs you.
4. **Now view** (S). Needs you / Working / Recent across projects, with approvals answerable inline (design 9.19). Built on P0.9.
5. **Base branch and setup script** (S/M). \`CreateThread { base: Option<String> }\` with a branch picker built from \`git for-each-ref\`. A project file (\`.mikage.toml\`, e.g. setup = ["cp ../.env .", "npm ci"]) runs after the worktree is added. Its output streams as \`ThreadSetupProgress\` events, and the first Send waits for it to finish.
6. **Slash commands** (S). Store \`available_commands_update\` in \`SessionConfigured.commands\`. The composer shows a / popup and sends "/name args" as text (the ACP convention).
7. **Attachments and @file mentions** (M). Prompt becomes \`Vec<PromptPart>\` (Text, Image { hash, mime }, File { path }). Images go to \`data/attachments/<hash>\` and are sent as ACP Image blocks when ImagePrompts is supported, otherwise as a path. \`Command::SearchFiles { thread, query }\` does fuzzy matching over \`git ls-files\`. Picked files become ResourceLink blocks.
8. **Per-run checkpoints and run diff** (M). At run start and end, write a tree with a temp index (add -A, write-tree, commit-tree) to \`refs/mikage/runs/<run>/{before,after}\` and append \`RunCheckpointed\`. The Diff scope becomes \`Run(run)\`, so the inspector can show what a given run changed. This also lays the ground for rewind (P2).
9. **Commit, push, PR** (M). \`Command::Commit { thread, message: Option<String> }\`: with no message, a one-shot side session on the thread's harness writes it from the diff. Then \`Push\` and \`OpenPullRequest\` (gh), appending \`ThreadCommitted\`, \`ThreadPushed\` and \`PullRequestLinked { url, number }\`. A PR chip in the header. Check status is P2.
10. **Background service and keep-awake** (S). \`mikage service install|uninstall|status\` (a launchd plist or a systemd user unit). While any run is Running, hold \`caffeinate -i\` (macOS) or \`systemd-inhibit\`.
11. **Retry and failure blocks** (S). ⌘R resends a failed run's prompt. Failed-run blocks show one sentence and one action (design 9.8).
12. **Log snapshots and lazy transcripts** (M). Persist a State snapshot every N events. Subscribe returns snapshot plus tail. A \`LoadThread\` command fetches transcripts on demand. Fixes bug 5.
13. **Usage and context meter** (S, verify). Map ACP usage updates where a harness sends them into \`SessionUsage { used, size, cost }\`. A ring in the composer footer. Skip any harness that doesn't send them.
