Parity
======

mikage is specced against the reference app, run locally and measured in a
browser. Each surface below records what the reference does, with measured
sizes at a 1280-wide window, and where mikage stands.

Status: **match**, **partial**, or **missing**.

Shell
-----

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Page | Black page, `#040404` sidebar, 1px border at 8% white | Same | match |
| Sidebar width | 256; drag its edge (16-wide rail, 2px line on hover) from 208 to the window less 640, double-click resets, dragging well below the minimum collapses it; saved | Same, with a 9-wide handle and a 2px ink line on hover | match |
| Header | 52 tall, 20 side padding; breadcrumb: 14px project badge, `project / title` at 14/500; right: 28px thread details, terminal drawer and right panel toggles, radius 8 | Same | match |
| Thread menu | The breadcrumb title is a button (14px chevron fades in on hover) opening find, pin (⇧⌘P), settle (⇧⌘S), snooze, rename, regenerate title, move, continue elsewhere, auto-settle, copy link, copy other, project settings, archive, delete; `Rename thread` turns the title into an inline field | Same button and chevron; the menu has pin, settle, rename and copy other, and rename edits the title in place | partial |
| Thread details | 280-wide card 12 from the top right (radius 16, `#111` at 84%, 10% ring, 32-tall 13/500 rows): environment, open in editor (split button with chooser), project scripts, then branch (opens a refs picker), commit (split; hidden by default behind `Git actions`: the button runs `Commit`, `Commit & push` or `Commit, push & PR`; the chevron offers `Commit` (a dialog with files and an optional message, blank auto-generates), `Push`, `Create PR`, or `Publish repository...` without a remote), `Changes Uncommitted +N −N`; the column centers in the space left of it; hidden when the right panel is open | Card with worktree (reveals in Finder), open in editor with chooser (Zed, Cursor, VS Code, Xcode, Finder), then branch (`mikage/ID`, click copies it), commit (split: `Commit`, or `Commit & push` with a remote; chevron offers `Commit…` and `Commit & push…`, which open an inline message field that falls back to the thread title), `Changes Uncommitted` or `Committed +N −N`; no project scripts, branch switching, file selection, pull requests or publish | partial |
| Terminal drawer | Bottom drawer (280 tall, 180 to 75% of the window) toggled by ⌘J; floating toolbar of 21px split, split vertically, new, close and hide actions; a 144-wide list of groups and terminals once there are two; ⌘D, ⇧⌘D, ⌘N and ⌘W while focused; up to 4 terminals per group | Same, a login shell on a pty in the thread's worktree, with VT parsing for colours, the cursor and the alternate screen; no scrollback view, mouse reporting or text selection yet | partial |

Sidebar
-------

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Top | App mark and name, collapse toggle; 28-tall `Search` row (16 icon, 14px) with open-folder and new-thread 28px buttons | Same; the folder button reveals the open-by-path field | match |
| Thread rows | Flat list by recency of 239x78 cards, radius 6, selected fill 11% white: project chip and relative time (12px gray), title (14/500), environment line with device icon and harness icon on the right; `Settle` replaces the time on hover | Same cards; the third line shows status (or harness when idle); live timers replace the time while working or waiting | match |
| Settled shelf | `Settled N >` above the footer | Same; expands the settled threads at the end of the list | match |
| Pinned | Pinned threads sit above the rest with a 12px pin (65% gray) after the project chip; hovering the pin shows pin-off and clicking unpins; a `Pinned` label appears only while dragging; pinned order is draggable | Same sort, pin and unpin button; no drag reordering | partial |
| Rename | Double-click (or F2) swaps the title for a field (radius 4, 4 padding, 1px ring) with the text selected; Enter or blur saves, Escape cancels, an empty title warns `Thread title cannot be empty` | Same, without F2 | match |
| Context menu | Secondary click: pin (⇧⌘P), snooze, settle (⇧⌘S); rename…, regenerate title, move to project…; continue on another machine…, copy link, copy other; archive, delete… | Pin, settle; rename…; copy other (`Thread ID`, `Path`) | partial |
| Archive | Archive takes a thread out of the sidebar (settle only moves it to the shelf); Settings > Archived restores or deletes it | None: settling is mikage's close, which keeps the thread on the `Settled` shelf, and there is no hidden archive | missing |
| Footer | 44-tall row (4 top, 8 sides and bottom) of 32px icon buttons, radius 8, 16px `#8b8b8b` icons, 4 apart: settings, pull requests, issues, usage; a host-pressure warning icon sits at the right | Settings button at the same size; no pull requests, issues or usage (mikage has none of those features); the right end is an honest connection indicator: a quiet dot when connected, a breathing dot with `Connecting…` or `Offline` otherwise | partial |
| Now | None | Attention inbox row under search | mikage only |

Thread
------

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Column | 644 transcript, 652 composer card (`#0e0e0e`, radius 16, 1px `#1a1a1a` edge) | Same | match |
| User message | Right-aligned bubble, radius 16, padding 12, fill `#1e1e1e`, 14px on 22.75; 4 below it, hover fades in the time (12/16 gray, full date in a tooltip), edit-from-here (reverts to the turn's checkpoint and puts the prompt back in the composer) and copy: 24px ghost buttons, radius 8, 12px icons; copy shows a check for 1s | Same; edit opens `Edit from here?` and rewinds the thread to the run's checkpoint. The agent's own history cannot be cut back over ACP or Pi, so the next prompt opens a fresh session that gets the kept turns as a handoff | partial |
| Edit from here dialog | 512-wide alert, radius 16, 8% white edge; 24 padding, `Edit from here?` at 20/600 over a 14/20 gray description; footer over a hairline on 2% white, 16 by 24 padding, gap 8, right-aligned 32-tall buttons (radius 8): `Cancel` (outline), `Revert files too` (red outline, disabled without a checkpoint) and `Revert and keep changes` (primary); black scrim at 64% with blur; refused while the turn runs | Same layout and copy with the house pill buttons (28 tall); `Revert files too` is hidden without a checkpoint; scrim without blur | partial |
| Assistant message | 6 below a turn's last message, hover fades in copy, fork, reply (a `Replying to OPENING` bar above the composer, sent as context) and the time | Copy, reply and the time; reply quotes the message into the composer as a Markdown blockquote; no fork | partial |
| Run fold | `Worked for 16s >` (14px gray) over a hairline; expands to thoughts and grouped tool rows; no run footer | Same | match |
| Tool groups | 24-tall 14px rows: `Ran 2 commands` with terminal icon; reads and edits group the same way | 24-tall 14px rows grouped per kind | match |
| Prose | 14px on 22.75 at 90% of `#f5f5f5`; inline code 11.9px on 10% white, radius 4; file names render as teal (`rgb(13,154,180)`) 14/500 links with a language icon | Same, without the language icon; file links open in the chosen editor | partial |

Composer
--------

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Card | Placeholder `Ask anything. @ files, $ skills, / commands`; 28px paperclip attach button bottom left (8 from the edges); model trigger, voice and send bottom right | Placeholder `Ask anything. @ files, / commands` (no skills; harnesses report none); attach button, branch chip, model trigger, send; no voice | partial |
| Editor | 14px on 22.75, 16 in from the card's sides and top, 8 above the toolbar; at least two lines, grows to 208 (about nine lines) then scrolls; Enter sends, Shift+Enter a newline (a setting can make it ⌘Enter); rich Markdown editing | Same sizes and keys, two to nine lines; plain text, no send-key setting | partial |
| Drafts | Each thread and new-thread draft keeps its prompt, attachments, model and modes, synced across tabs in storage | Each thread and project hero keeps its text and attachments while the app runs; lost on quit; the model choice stays global | partial |
| Attachments | Paste, drop, or the attach button (Files or Folder); images as 64px thumbnails, other files as 14px rows with icon, name, size and remove; uploaded in the background | The attach button's native picker (several files); every file a 28-tall row with icon, name, directory and remove; sent as paths the server reads at turn start (ACP images as `image` blocks when the agent allows, else `resource_link`; Pi `images`, else `@PATH`); chips above the sent message; no paste, drop, folders, thumbnails or sizes | partial |
| File mentions | `@` opens a `Files and folders` drawer (28 rows, file-type icon, 12/500 name, dim directory); `Searching workspace files...` while it lists, about 5s on first use | Same drawer, listed by `git ls-files` in the thread's worktree and cached until the next send | match |
| Model picker | 552x391 popover: 44 provider rail, 316 searchable model list, 192 reasoning column, 45 footer | Same layout | match |
| Slash menu | Drawer under the card's top edge, max 288 tall, `No matching command.` | Same | match |
| Permissions | Mode control under the card, right-aligned | Same | match |

Command palette
---------------

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Frame | 576 wide at y=100, radius 16; `Search commands, projects, and threads...` with search icon | Same | match |
| Rows | `Actions` first, then `Settings` (while searching: setting name with its page dimmed beside it), `Threads`; 32-tall rows, radius 8, 16 icons, keycaps; inline dim detail (`Copy thread` shows the title); thread rows two lines (project chip, env, `Current thread`) with `1d ago` | Same, plus `Projects` | match |
| Actions | ~25 actions: new thread in project (⇧⌘N), new thread in..., without a project (⌥⌘N), triage, find (⌘F), copy thread (⇧⌘C), link PR, linked items, subagents, restart session, pin (⇧⌘P), settle (⇧⌘S), snooze, regenerate title, mark unread, move, continue elsewhere, auto-settle, copy other, archive, delete, go to file (⌘P), search contents (⇧⌘F), new project, add project, change theme (⌥⌘A), change appearance (⌥⇧⌘A), theme editor (⌥⇧⌘T) | The ones mikage has a feature for, in the same order and with the same keycaps: new thread in project, copy thread, pin or unpin (⇧⌘P), settle, copy other, add project (⌘O), change appearance; plus go to what needs you, retry, open in editor, details, diff panel and sidebar toggles. Snooze, archive, find, go to file, search contents and themes have no feature yet | partial |
| Pages | `Copy other` (`Thread ID`, `Path`) and `Change appearance` (`System`, `Light`, `Dark`, `Current` marked) open in place: back arrow, `Search...`, footer `Backspace Back · Esc Back` | Same | match |
| Footer | `↑ ↓ Navigate · Enter Select · Esc Close` | Same | match |

Harnesses
---------

See `reference/harnesses.md` for the full inventory.

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Catalog | Claude, Codex, Grok Build (Cursor), OpenCode, Pi, Antigravity, Kiro, fx, Muse Code, any ACP registry agent | `antigravity` (`agy acp`), `claude-code`, `codex`, `cursor` (`cursor-agent acp`), `fx` (`fx acp`), `kiro` (`kiro-cli acp`), `opencode` (`opencode acp`), `pi` built in; any ACP agent through `harnesses.toml`; no Muse | partial |
| Models before first use | The status probe reports each provider's models, cached on disk | The probe opens a throwaway session (Pi: asks its RPC) and records the config options, so every ready harness lists its models at startup | match |
| Effort and options | Per-model descriptors: effort, fast mode, service tier, ultracode | The agent's ACP config options (`thought_level` in the reasoning column, the rest as settings); Pi `thinking` | match |
| Modes | Runtime mode (approval-required to full-access) and plan mode, mapped per driver | The agent's own `mode` option, or its ACP session modes when it reports no options | partial |
| Health and sign-in | Version with compatibility verdict, auth state with account and plan, one-click sign-in and install | `ready`, `unauthenticated` (from `auth_required` at `session/new`) or `error` with the agent's version and sign-in methods; `Sign in to NAME` strip; no install, update or account details | partial |
| Brand marks | Per-provider icons | Claude in its colour; Antigravity, Codex, Cursor, fx, Kiro, OpenCode and Pi marks in ink | match |

Settings
--------

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Frame | Dialog 40 in from the window edges, radius 16, black with an 8% ring; 240-wide nav (search, 32-tall 14/500 items, selected at 3% white) beside a 48-tall `Settings / PAGE` header with a close button | Same frame and header; the nav has no search | partial |
| Pages | ~20 pages: general, appearance, chat, diffs, keybindings, voice, providers, worktrees and more | General (`Open in` editor) and Appearance (`Color scheme` cards for System, Light and Dark), saved across launches with the panel and diff toggles; no themes | partial |

Diff
----

| Surface | Reference | mikage | Status |
| --- | --- | --- | --- |
| Panel | 540 wide, dragged from 360 to 70% of the window leaving 360 beside it (1px line on hover), saved; 52-tall bar with tabs (`Diff` chip 24 tall, radius 6, `+`), then 28px maximize (fills the space right of the sidebar; `Restore panel size`), terminal drawer and side toggles, 4 apart; the header hides its terminal and panel toggles while open | Same width, drag range and bar with the `Diff` chip, maximize, terminal drawer and side toggles; no `+` or other surfaces | partial |
| Toolbar | 28 tall: `Changes` scope menu (24 tall, radius 8, 12/500, `Changes`, `Uncommitted`, `Latest turn`, `Turn ›`, `Commits ›`), `vs Automatic` base menu (a searchable branch and remote ref picker, compared from the merge base; hidden for `Uncommitted`), 11px mono `+N -N` of the shown diff, 28px refresh and expand/collapse all, stacked/split segment (32×24, radius 6), wrap (on by default), whitespace (pilcrow; whitespace ignored by default), file tree | Same scope menu with `Changes` and `Uncommitted`, same base menu as a plain list of `Automatic` and up to 40 branches and remotes, diffstat, refresh, expand/collapse all, stacked/split, wrap and whitespace; no `Latest turn`, `Turn` or `Commits` (runs have no checkpoints), no ref search, no file tree | partial |
| Files | 32-tall rows collapsed by default: chevron, file-type icon, 12px path, 12px mono `+N -N`; 13/20 mono lines, one line-number column, green and red washes and 4px bars, `More unchanged context` folds | Same rows with a plain file icon, kept expanded by path across refreshes; two line-number columns in stacked view, tinted tokens for washes and 3px bars, `N unmodified lines` folds | partial |
