# the reference app feature map: product as documented

Scope: README.md, docs/ (user/, internals/ & operations/ only by title), apps/docs, apps/marketing, AGENTS.md, skills/, evals/.
Paths are relative to the reference app's `apps/web/src/` unless they start with `packages/`.
Centrality: [core] = headline/most used, [common] = regular workflow, [niche] = power-user/labs/admin.

## 0. Positioning (README.md, AGENTS.md, apps/marketing/src/i18n/en.ts, docs/user/faq.md)
- Tagline: "The open-source control plane for coding agents." Not a harness: drives installed agent CLIs/SDKs (Claude Code, Codex, OpenCode, Grok Build, Antigravity, Kiro, Pi, Muse Code, fx, any ACP agent).
- Pillars (AGENTS.md "What makes the reference app special"): 1) open at the core (MIT, fork-friendly, trademark carve-out), 2) performance without compromise (dropped frame = bug), 3) remote ready (LAN/Tailscale/cloud sign-in), 4) multi-surface (desktop Electron bundling server, web local + the hosted web app, React Native iOS/Android).
- "Bring your own sub": no token resale, no quota caps; switch models mid-thread; let Claude hand work to Codex.
- Free; cloud sign-in free for 3 hosts (a sibling chat app Pro 10, Premier 100). Code never goes via reference servers. Claims ~500k users.
- Explicit competitors named: Codex desktop app, Conductor, Claude Desktop, Cursor Glass.
- Marketing site: hero + downloads per-OS (stable/nightly), "Bring your own sub", "One button to commit, push, and make a PR", "If you don't like something, fork it", endorsements (tweets), retro '95 page, llms.txt, the per-repo config file JSON schema at /schema/the per-repo config file, 12 locales. Files: apps/marketing/src/pages/[...locale]/index.astro, download.astro, 95.astro, llms.txt.ts, schema/the per-repo config file.ts, src/lib/{releases,stats,tweets,seo}.ts.
- Docs site: apps/docs (Blume) publishes docs/user at its docs site; sidebar derived from the "Documentation index" in docs/user/README.md (apps/docs/blume.config.ts, Sidebar.astro collapses groups >7 links).

## 1. Install, onboarding, distribution
- Desktop app [core]: macOS/Windows/Linux, brew/winget/scoop/AUR/Nix/.deb/AppImage; stable + nightly tracks. docs/user/install.md
- The CLI [core]: curl/irm installer or `npx <cli>@latest`; the CLI starts server + opens web app. docs/user/install.md, docs/user/cli.md
- Mobile apps [core]: iOS/Android remote controls; QR in Settings -> About. docs/user/install.md
- Welcome page [core]: first-run; optional cloud sign-in sign-in; per-agent Install -> Sign in -> paste code steps, "Set up all", Add to PATH; import existing Claude/Codex/Pi projects + conversations. docs/user/welcome-page.md
- V1->V2 thread migration [niche]: copies state.sqlite -> statev2.sqlite; continues via portable handoff. docs/user/thread-migration.md
- Updating [common]: one sidebar Update button updates providers, servers, desktop; Stable/Nightly switch; auto-continue threads after restart/crash. docs/user/updating.md

## 2. Providers (agents)
- Multi-provider instances [core]: Settings -> Providers per environment; multiple instances/accounts per provider (e.g. CLAUDE_CONFIG_DIR, Codex shadow home); per-project enable/disable; custom models; usage access gating. docs/user/install.md#providers
- Claude Code [core]: installer + claude.ai sign-in, multi-account, idle compaction, skills, MCP OAuth, Claude in Chrome, OpenRouter/local routers. docs/user/providers-claude.md
- Codex [core]: ChatGPT/device-code/API-key sign-in, multi-account, image generation, async questions, OpenAI Chrome extension. docs/user/providers-codex.md
- Grok Build (via Cursor SDK), Antigravity (managed runtime, Google/Vertex sign-in, quotas), OpenCode 1.x/2.x (managed or external server), Kiro (custom agents), Pi (extensions, thinking/speed tiers), Muse Code, fx (multi-backend) [common/niche]. docs/user/providers-*.md
- ACP providers [niche]: add any agent from the ACP Registry or a local ACP command; v2 preview with v1 fallback. docs/user/providers-acp.md

## 3. Threads & sidebar (docs/user/thread-sidebar.md)
- Threads per task [core]: local checkout or New worktree (isolated branch/dir); defaults inherit last model/mode.
- Scratch threads [common]: "No project" (mod+alt+n) in ~/.<cli>/scratch; "Turn into project".
- Background start / send-and-next / multi-model fan-out [common]: mod+Enter; shift-click several models -> one thread+worktree each.
- Move thread to another project / missing-folder recovery [niche].
- Sidebar sections Pinned/Active/Working/Snoozed/Settled [core]; drag reorder synced across devices; undo toast; regenerate titles.
- Settle / snooze / archive [core]: auto-settle after 7 days or PR merge/close; per-thread Never; drag-to-settle ranges; offline queueing; snooze presets/custom/indefinite; runOnSettle cleanup.
- Thread groups (Labs) [niche]: cross-project/cross-machine groups, agents can organize; "Boring sidebar" group-by-project (Labs).
- PR auto-linking to threads [common].
- Command palette search (Cmd+K) across environments; copy reference/thread link/ID [core].
- Usage-limit handling [common]: Limited state, Resume / Resume at reset / Snooze until reset.
- Running dev servers list in thread details (open in browser / stop) [common].
- Right panel tabs (Browser, Terminal, Files, Diff, PR, Linked items, Device, Side chat) [core].
- Pop-out thread windows (Labs, desktop) [niche].
- Side chats [common]: /side or /btw, "Ask in side chat" on selection, Add to chat back to parent.

## 4. Composer & messages (docs/user/composer.md)
- Live-Markdown rich composer; 120k char limit; big pastes -> file attachment [core].
- Attachments [core]: up to 100 files, images (HEIC convert), videos by path, desktop folder-by-path, mobile share sheet; file previews incl. password-protected PDF/ZIP/Office.
- Queue vs steer follow-ups [core]: per-client default; opposite action shortcut; send/edit queued; queued pause/resume; offline queue on mobile.
- Remembered model defaults, custom models, rename models server-side [common].
- Cite/quote assistant text with comments [common]; ArrowUp prompt recall; Edit from here (rewind conversation, optionally revert files) [common].
- Suggested next prompt (tab-complete) [common]; evaluated by evals/prompt-suggestions.
- Prompt stash (Cmd+S, 100 prompts) [niche].
- Read aloud (TTS: system, ElevenLabs, Grok, OpenRouter, local Kokoro/Qwen3) with word highlighting [niche].
- Slash commands, $ skills, :skill text expander, /compact, /clear, Restart agent session [core].
- /goal persistent goals (Codex, Claude, OpenCode 2.2.5+) [common].
- Context chips [core]: # PRs, @ threads (reference, read on demand), @ projects (paths), @ models (delegate hints), drag threads onto composer.
- Files in question answers [niche]. docs/user/question-attachments.md

## 5. Agent control & observability
- Permission modes [core]: Supervised / Auto-accept edits / Auto / Full access per thread (default Full access); "Always allow in project" for the reference app tools; push-hook prompts below Full access. docs/user/permission-modes.md
- Activity log [core]: expandable tool-call summaries, live streaming output; Show all / Hide successful / Hide all / Zen; screen reader announcements + window title. docs/user/activity-log.md
- Subagents & delegation [core]: the reference app delegate_task (other provider/model, worktree, linked machine, interactive) vs provider-native read-only; approvals bubble to parent. docs/user/subagents.md
- Portable handoffs [common]: budgeted history transfer on provider switch/fork/restart; the reference app_CONTEXT_HANDOFF_TOKEN_CAP. docs/user/portable-handoffs.md

## 6. Git, diffs, source control
- Diff pane [core]: Turn changes / Uncommitted / Changes vs base / Commits; find in diff; unified/split, colorblind palette. docs/user/diffs.md
- Workspace file viewer/editor [common]; inline review comments from diffs/files -> composer chips [common].
- Git actions [core]: commit, push, Commit & push, open PR with AI-generated commit/PR text (repo conventions or custom instructions), cancel push; hidden by default. docs/user/source-control.md
- Hosts [core]: GitHub (gh/token), GitLab, Forgejo/Gitea, Bitbucket, Azure DevOps, GitCafe, Cursor Origin, TanStack Source.
- New project / clone (background, SSH<->HTTPS fallback, ghq layout) / publish repo [common].
- PR review UI [core]: diffs, comments, checks, reviewers, saved views, mark viewed, auto-merge, revert PRs; mobile "Work on PR".
- Review guides (beta) [niche]: agent-written ordered tour of a PR.
- PR sharing across environments [niche].
- Linked PRs + watch/babysit [common]: polls every 2 min, wakes agent on CI/comments/conflicts/merge.
- GitHub stacks: merge stack, rebase stack [niche].
- Issues [common]: GitHub/GitLab/Azure/Forgejo/Linear/Jira browse, filter, comment, transition, link to threads.
- Auto-pull default branch [niche].

## 7. Projects, config, automation
- Settings scopes [common]: device vs server settings; All environments bulk edit; project overrides; inheritance chain inspector. docs/user/project-settings.md
- Pin/archive projects, project icons [common].
- Worktree settings [common]: branch naming (static/semantic/custom), submodules, sparse checkout, location, APFS fast checkout (Labs), storage cleanup rules.
- the per-repo config file [common]: checked-in project actions (setup/dev/clean scripts with runOnWorktreeCreate, previewUrl, stopOnSettle, runOnSettle), defaults, schema. docs/user/<cli>-json.md
- Multi-repo projects [niche]: auto-discovered repos, external folders, submodules, per-repo diffs/PRs/worktrees. docs/user/multi-repo-projects.md
- Scheduled tasks [common]: cron/once, destination modes, queue vs steer delivery, quiet runs. docs/user/project-settings.md
- Webhook automations [niche]: cloud sign-in public URL, placeholders, HMAC, filters, dedupe/coalesce, hold offline.
- Workflows (Labs) [niche]: durable Effect-TS scripts in ~/.<cli>/workflows with steps, agents, ask approvals, schedules, webhooks, issue/PR triggers, pools, store/signals, `<cli> workflow` CLI. docs/user/workflows.md, skills/<cli>-workflows/SKILL.md, evals/workflow-authoring
- Text generators [common]: cheap API models (OpenAI/Anthropic/OpenRouter/OpenAI-compatible) for titles, branches, commits, PR text, voice cleanup. docs/user/text-generation.md
- MCP servers & skills [common]: settings.json mcpServers with ${ENV} refs, import from agents' configs, hide skills, per project. docs/user/tools.md

## 8. Workspace tools & media
- Integrated terminal [core]: host PTYs, 5k-line scrollback, custom shell. docs/user/terminal.md
- Built-in browser [core]: local native/remote streamed tabs, profiles, viewports, element picker/annotations, recordings, agent preview_* tools, take control, floating preview. docs/user/browser.md
- Import browser sessions (cookies from Chrome/Safari/Firefox/Zen/Helium) [niche]; the reference app as default macOS browser [niche].
- Devices [niche]: live iOS Simulators/Android emulators/physical Android, tools drawer, agent device_* tools, SSH device hosts, Simlock pools. docs/user/devices.md, evals/mcp-tool-use (device-manager)
- Visual replies (HTML renders) + MCP Apps inline [common]. docs/user/html-renders.md
- SnapShots [niche]: capture any desktop window + accessibility text into draft (double-Shift). docs/user/snap-shot.md
- Voice input [common]: dictation (on-device, environment, Apple Speech, cloud OpenAI/Grok/OpenRouter/ElevenLabs), cleanup, raw audio messages. docs/user/voice-input.md, evals/voice-cleanup
- Prompt links [niche]: the hosted web app/new?prompt=&repo=&pr=&provider=&model= prefilled drafts; thread links. docs/user/prompt-links.md

## 9. Remote, mobile, sharing
- cloud sign-in tunnel [core]: `<cli> up`/Settings -> Sharing & access; all account environments auto-added; add a machine via email approval; device approval codes; rename environments. docs/user/remote-access.md, docs/user/<cli>-connect-troubleshooting.md
- LAN / Tailscale pairing, multi-route failover, Pair directly [common]; load balancing new threads across machines [niche].
- Desktop-managed SSH environments [common]: auto-installs runtime, port forwarding.
- Remote browser streaming + port forwarding/preview tunnel [common].
- Linked environments [niche]: one-way links, cross-machine delegation, read linked threads, Continue thread on another machine (moves code + conversation).
- Scoped tokens / session revocation [niche].
- Mobile notifications, Live Activities, Android Live Updates, widgets [common]. docs/user/mobile-notifications.md
- Home Screen widgets built by agents (preview) [niche]. docs/user/home-screen-widgets.md
- Guest links (Labs) [niche]: share one thread live; guest messages need approval. docs/user/guest-links.md
- Outside agents over MCP [common]: Claude Code/Codex/ChatGPT connect via OAuth to /mcp; thread_* tools, MCP events; `<cli> thread` host scripting. docs/user/outside-agents.md, evals/mcp-tool-use
- Secrets [niche]: 1Password refs (op://), request_secret private cards, API-key paste chips. docs/user/secrets*.md

## 10. Customization
- Themes [common]: built-ins, theme editor, import VS Code themes, custom CSS, environment-published themes (`<cli> theme`), background images, LaTeX math, panel animations. docs/user/appearance.md
- Keybindings [common]: keybindings.json with when-conditions; reference shortcuts. docs/user/keybindings.md
- Keyboard focus navigation (F6 areas) [niche]. docs/user/keyboard-focus.md
- Custom frontends on desktop [niche]: View -> Use Custom Frontend (Vite URL or build folder) for forks/live agent edits. docs/user/custom-frontends.md

## 11. Operations & admin
- Background service [core for remote]: `<cli> service install/status/restart`, service.env, LAN, Linux OOM protection, DB reclaim. docs/user/background-service.md
- Usage & limits [common]: token/cost dashboard (mod+u), custom prices, pooled subscription quotas, reset credits, /usage-limits, CLIProxyAPI hub, HTTP quota sources, mobile widget. docs/user/usage.md
- Maintenance/diagnostics [niche]: background activity profiles, keep awake, Diagnostics view (logs, spans, processes, OTLP), `<cli> trace`. docs/user/diagnostics.md
- Telemetry + opt-outs, agent feedback, OTLP export [niche]. docs/user/telemetry.md
- Triage an issue (agent investigates the reference app bug, drafts issue; `npx <cli> triage`) [niche]. docs/user/triage.md
- Managed policy (enterprise JSON/MDM/GPO: max permission mode, clients, providers, telemetry) [niche]. docs/user/managed-policy.md
- CLI reference [common]: serve/up/connect/pair/status/service/update/thread/workflow/theme/policy/mcp/trace. docs/user/cli.md
- Open-source licenses viewer [niche].

## 12. Evals (evals/README.md): quality harness for model-facing features
- mcp-tool-use (tool routing: devices, threads vs tasks, secrets, browser routing, file links, PR tools vs CLIs, side chats, themes, widgets, scheduled responses...), thread-titles, pr-content (prompt-injection resistance), prompt-suggestions, voice-cleanup, test-signal, workflow-authoring. Signals which agent-facing features the team considers central.
