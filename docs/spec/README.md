Spec
====

A dated snapshot of the reference app at v0.1.17, specified on 2026-12-20; the
code wins. It records what the reference app does, area by area, so that
[parity.md](../parity.md) can say where mikage stands and the
[roadmap](../roadmap.md) can order the work.

Each area was driven in a browser against a local server and read from the
app's source. Copy in quotes is exact. Screenshots were kept outside the
repository. The spec names the product `<app>` and its CLI `<cli>`; "mod" is
⌘ on macOS and Ctrl elsewhere.

Areas
-----

| Spec | Covers | Features | core | common | niche |
| --- | --- | --- | --- | --- | --- |
| [Navigation](navigation.md) | Window chrome, the sidebar inbox, triage, search, projects, the command palette, shortcuts, notifications and onboarding | 82 | 37 | 30 | 15 |
| [Composer](composer.md) | The new-thread hero, drafts, the prompt editor, trigger menus, attachments, model and permission pickers, send, steer and queue, voice | 82 | 29 | 37 | 16 |
| [Transcript](transcript.md) | The timeline, user and assistant messages, Markdown, work rows, plans, approvals, questions, errors, scrolling and titles | 82 | 32 | 31 | 19 |
| [Providers](providers.md) | The harness catalog, the Providers settings page, sign-in, models, defaults, sessions, turns, recovery, compaction and usage | 87 | 41 | 35 | 11 |
| [Git](git.md) | Worktrees, branches, git actions, checkpoints and rewind, the diff pane, pull requests, hosts, cloning and issues | 204 | 68 | 93 | 43 |
| [Panels](panels.md) | The right panel, thread details, the diff panel, terminal, files, browser preview, editors, project scripts and dev servers | 197 | 108 | 77 | 12 |
| [Settings](settings.md) | Every settings pane: general, appearance, chat, threads, projects, worktrees, scheduled tasks, webhooks, connections, updates | 119 | 34 | 51 | 34 |
| [Platform](platform.md) | The server, transport, CLI, storage, auth and pairing, remote access, environments, desktop shell, mobile, MCP tools and packaging | 106 | 40 | 42 | 24 |
| **Total** | | 959 | 389 | 396 | 174 |

Every area ends with what it did not cover. Most also end with two appendices:
the completeness check's findings for that area, and facts from the earlier
feature maps (written between 2026-12-17 and 2026-12-19) that the newer spec
does not repeat.

Centrality
----------

Every feature carries one tag:

- **core**: on the main path. Most people use it every day, and the app feels
  broken without it.
- **common**: part of a regular workflow, used often but not by everyone.
- **niche**: for power users, labs, administrators or one platform.

parity.md counts by these tags, and the roadmap builds core before common
before niche.

Completeness
------------

A last pass checked the specs against the source. Each category was enumerated mechanically from the v0.1.17 source, then every item was grepped (case-insensitive) against all eight area specs. An item counted as covered if its literal id, key or path appears, or if its UI label, copy or behaviour is described (checked by hand for every literal miss). Pure internals (test utils, build scripts, render plumbing with no copy) are skipped.

| Category | Checked | Literal misses | Missing after label/behaviour check |
| --- | --- | --- | --- |
| Web routes (`apps/web/src/routes`) | 48 | 9 | 2 |
| Settings schema keys (11 structs in `packages/contracts/src/settings.ts`) | 269 | 145 | 9 |
| Settings search registry entries (`settingsSearch.ts`) | 187 | 30 | 4 (overlap with keys) |
| Keybinding command ids (`packages/contracts/src/keybindings.ts`, defaults in `packages/shared/src/keybindings.ts`) | 99 | 49 | 2 |
| WS methods (`WS_METHODS` 258 + `ORCHESTRATION_V2_WS_METHODS` 23) | 281 | 0 | 0 |
| Orchestration command types | 65 | 22 | 0 |
| Orchestration domain event types | 50 | 36 | 0 (projection internals; every user action they record is described) |
| MCP tool names (all toolkits, incl. `send_to_user`, `html_render`, OpenCode `execute`) | 104 | 0 | 0 |
| `apps/web/src/components` top-level dirs | 25 | 10 | 4 subsystems partly missing (device, workflows, usage, cloud) |
| `apps/web/src/components` component files (131 top-level, 563 nested `.tsx`; uncited ones string-matched) | 694 | 346 | counted in the items |
| `apps/server/src` subdirs | 46 | 13 | 1 (`secrets`: the 1Password provider) |
| `packages/*` | 35 | 10 | 1 (`secret-provider-onepassword`) |
| `apps/*` | 7 | 3 | 1 (docs and marketing sites) |

Total distinct missing items: 39, now in the Completeness check section of each area (core 0, common 5, niche 34). The specs are close to exhaustive at the RPC, tool, command and route level. What is missing is mostly secondary UI: dialogs, editors and toasts inside subsystems the specs already name.

Checked and covered:

- All 281 WS methods, all 104 MCP tool names, all 65 orchestration command types and all 50 event types appear literally or as the user action they record.
- Keybindings: every command except the two above. `thread.jump.N` and `modelPicker.jump.N` appear as "mod+1..9"; preview zoom, usage keys (c, t, l, period keys) and queued-message keys appear in prose.
- Settings keys: the ~136 other literal misses are all described by UI label (fonts, sidebar, browser, speech, load balancing, labs, usage-limit sources, OTLP, cleanup rules, etc.).
- Routes: `_chat.$environmentId.$threadId` (layout child), `__root`, and the general/chat/threads/maintenance/snap-shot settings panes are described by pane name.

Where the earlier maps disagree
-------------------------------

The earlier maps describe older builds. Where they disagree with this spec, the
spec is newer, but these are worth checking against the app before building:

- List continuation key. Old: "Enter continues a list and renumbers ordered lists." Spec: "Shift+Enter in a list continues it".
- Code block exit. Old: "you leave them by typing a closing fence or a trailing blank line". Spec: "a closing fence plus Enter, or two blank lines, exits".
- Horizontal rule. Old: "`***` gives a horizontal rule". Spec lists `---` only.
- Effort shortcuts. Old: "Mod+] and Mod+[ shortcuts to step it (composer.increaseEffort and decreaseEffort)". Spec: "ctrl+shift+, and ctrl+shift+. step down and up".
- Model mention syntax. Old: "`@model:<instance>/<slug>` renders as a chip". Spec: "typed form `@opus:opencode`".
- Folder attach. Old: "it becomes a local path, a remote upload or a WSL path". Spec: "a folder adds its path as a mention, not its contents".
- Ctrl+Tab. Old: "Ctrl+Tab MRU switcher (desktop)". Spec: "Ctrl+Tab and Ctrl+Shift+Tab cycle threads in the same order" (sidebar order), and the recent switcher is "unbound by default".
- Bulk menu. Old: "bulk Snooze, Settle, Mark unread, Delete, Unpin, Regenerate titles". Spec: "Snooze (N)", "Settle (N)", "Mark unread (N)", "Delete (N)" (though the spec's "Titles kept" toast implies bulk regenerate exists).
- Older settled paging. Old: "\"Show more\" pages older settled threads". Spec: "loads 25 more per page from the server as you scroll".
- Project order options. Old: "Sort by updated, created, or manual". Spec: "Last user message" (default), "Created at", "Manual".
- Attempt fold. Old: "a retried run's earlier attempt collapses to \"Superseded attempt\"". Spec: "Work from an attempt that a steer cut short folds under \"Cut off by a steer\"".
- Muse Code protocol. Old harness map: "`muse` (its own app-server protocol)". Spec (providers): "Antigravity, Kiro, fx, Muse Code and ACP Registry agents: run over ACP on stdio."
- Background work and run state. Old providers map: "The run stays "working" until they finish". Spec (providers): "Turns can end while background work continues. A completion wakes the thread."
- Legacy grok kind. Old harness map: "An older cache also lists `grok` (Grok, one `grok-build` model); the current build has no launcher for it." Spec (providers): "A legacy kind grok is shown as "Grok Build (legacy ACP)"." Not a hard conflict, but the spec implies it is still listed.
- Auto-merge hosts. Old git map: Forgejo and TanStack Source support auto-merge (and TanStack revert). Spec git action hints: "Host support: auto-merge on GitHub, GitLab and Azure DevOps. Revert PRs and workflow approval on GitHub." The spec's own Forgejo and TanStack host bullets list enable/disable-auto-merge (and TanStack revert), matching the old map, so the spec's hint line is the odd one out.
