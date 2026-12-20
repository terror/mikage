# Feature map: navigation and app management (apps/web/src)

Paths are relative to the reference app's `apps/web/src/` unless they start with `packages/`.
Centrality: **[core]** = used constantly by every user; **[common]** = regular use; **[niche]** = power-user, Labs, or platform-specific.

## Mental model

The sidebar is an **inbox of threads**, not a file tree. Each thread is in one section ("shelf"):
**Pinned** (top) → **Active/inbox** → **Working** (optional fold of running threads) → **Snoozed** → **Settled** (done; paged "older settled" shelf at the bottom).
Threads move between shelves by actions (pin, settle, snooze, wake) or by dragging. Archive and delete take a thread out of the sidebar entirely (archived live in Settings > Archived).
Projects act as a **scope filter** over this list (All projects / one project), not as folders, unless Labs "Boring sidebar" is on.

---

## 1. Sidebar shell and chrome

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Collapsible sidebar [core] | Toggle with mod+B or button | shadcn-style sidebar primitive; state persisted | components/ui/sidebar.tsx, components/ui/sidebarState.ts, components/AppSidebarLayout.tsx |
| Resizable width [common] | Drag the edge to resize | Width clamped by interface font size and min main content (40rem); stored in localStorage `chat_thread_sidebar_width` | components/threadSidebarWidth.ts |
| Header: back/forward, home logo [common] | Navigate history (mod+[ / mod+]), go home | Router history buttons in sidebar chrome | components/sidebar/SidebarChrome.tsx |
| Navigation entries [common] | Links to Pull requests, Issues, Usage; Settings always visible | Optional entries toggled per device in Settings > General > Sidebar | packages/client-runtime/src/navigationEntries.ts, components/settings/SidebarNavigationSettings.tsx |
| Footer: Settings, account sign-in, update pill [common] | Open settings, sign in to cloud ("cloud sign-in"), see/apply app + provider updates and release notes | Update capsule checks desktop update state, "Update everything" dialog updates app and provider CLIs | components/sidebar/SidebarUpdatePill.tsx, SidebarUpdateCapsule.tsx, SidebarProviderUpdatePill.tsx, UpdateEverythingDialog.tsx, updateEverything.logic.ts, components/clerk/ConnectSidebarSignIn.tsx |
| Host pressure warning [niche] | See CPU/memory pressure from agents, dismiss/snooze notice, force stop | Machine load telemetry shown in sidebar | components/sidebar/SidebarHostPressureWarning.tsx, SidebarThreadHostPressure.tsx |
| Dev/Nightly artwork [niche] | Sidebar header shows channel artwork | Appearance setting "Environment identification" | components/settings/AppearanceSettingsPanel.tsx, branding.ts |
| Keyboard tree navigation [common] | Arrow keys move between rows without opening (VS Code style) | Installs keydown handler on list; focus follows rows that move shelves | lib/sidebarTree.ts |
| Modal pages over last view [common] | Settings and Usage open as a modal over the current thread | Route-level "app modal" detection, return to last main-app location | components/sidebar/mainAppLocation.ts, components/AppRouteModal.tsx |

## 2. Threads in the sidebar

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Thread list with shelves [core] | See Pinned / Active / Working / Snoozed / Settled sections | List built as items + markers (`pinned-header`, `working-header`, `snoozed-header`, `settled-header`) | components/Sidebar.tsx, components/Sidebar.logic.ts, components/sidebar/SidebarListMarkers.tsx |
| Status pills [core] | See Pending Approval, Needs you/Awaiting Input, Guest Request, Connecting/Offline, Working (pulsing), Setting up, Error, Usage limit reached | `resolveThreadStatusPill` priority ladder | components/Sidebar.logic.ts, components/ThreadStatusIndicators.tsx, components/sidebar/SidebarThreadRow.tsx |
| Unread state + Mark unread [common] | Unread dot; mark a thread unread again | Server lastVisitedAt watermark, local fallback | components/Sidebar.logic.ts (resolveThreadLastVisitedAt), hooks/useThreadVisitedMigration.ts |
| Customizable row layout [common] | Choose what each row shows (time, status, branch, PR, env, diff stats…), icon vs name, row height, 1 or 2 lines | Drag-and-drop token layout editor with live preview | components/settings/SidebarRowLayoutRow.tsx, components/sidebar/sidebarRowLayout.ts |
| Inline rename [core] | Double-click title or "Rename…" in menu; edit inline; "Regenerate title" via LLM | Inline editor mounted while renaming; empty title rejected | components/sidebar/SidebarThreadRow.tsx, components/Sidebar.tsx |
| Pin / unpin [core] | Pin to top (hover button, menu, mod+shift+P, drag into Pinned); reorder pinned | Pinned order persisted server-side; optional unpin confirmation | components/Sidebar.tsx, components/threadActionMenu.logic.ts, packages/shared/src/pinOrderKey.ts |
| Settle / un-settle [core] | Mark a thread done (hover button, mod+shift+S, drag to Settled); settle-and-advance to next thread | Moves thread to Settled shelf; any new activity un-settles; auto-settle rules in Settings > Threads | settleAndAdvance.ts, advanceToNextThread.ts, components/sidebar/SidebarThreadRow.tsx |
| Auto-settle [common] | Threads settle after N days inactive, on PR merge; keep threads with a PR; per-thread opt-out | Server-side settlement; header menu "Auto-settle" enabled/disabled | components/settings/SettingsPanels.tsx (ThreadsSettingsPanel), components/threadActionMenu.logic.ts |
| Older settled shelf [common] | Expand Settled; "Show more" pages older settled threads | Pages loaded per environment, merged into list only when expanded | state/olderSettledShelf.ts |
| Snooze / wake [common] | Snooze until a preset time or Custom (date/time or duration); wake now; snooze until usage limits reset | Presets per environment; snoozed threads return to inbox with "Woke from snooze" marker; snoozed completions don't notify | components/Sidebar.snooze.ts, components/CustomSnoozeDialog.tsx, components/customSnoozeDialogStore.ts, components/settings/SnoozePresetsSettings.tsx |
| Working section [common] | Fold running/monitoring threads into a Working shelf; they jump back to inbox when they need you | Setting "Working section" (General > Sidebar) | components/Sidebar.tsx, components/settings/SettingsPanels.tsx |
| Thread groups [niche/Labs] | Create named groups (icon, color), add/move threads, collapse, pin/settle/snooze/wake a whole group, ungroup | Group headers are list items; dialog for create/edit; optional color tint (Labs) | components/sidebar/SidebarThreadGroup.tsx, components/ThreadGroupDialog.tsx |
| Drag and drop [common] | Reorder pinned/active; drag between shelves to pin/unpin/settle/unsettle/wake; drop files onto a thread to attach; drop folders onto sidebar to add projects | Drop verb resolved from source/target section; folder drop desktop-only | components/Sidebar.drag.ts, components/Sidebar.logic.ts (resolveSidebarDropVerb), components/sidebar/SidebarFolderDrop.tsx, sidebarPendingFileDropStore.ts |
| Multi-select + bulk actions [common] | Cmd/Ctrl-click toggle, Shift-click range; bulk Snooze, Settle, Mark unread, Delete, Unpin, Regenerate titles | Zustand selection store; bulk context menu | threadSelectionStore.ts, components/Sidebar.tsx, components/Sidebar.shiftGuard.ts |
| Undo notice [common] | "Settled, Undo" / Snoozed / Unpinned / Archived / Discarded toast; mod+Z undoes last thread action | Undo notice component + thread.undo command | components/sidebar/SidebarThreadUndoNotice.tsx |
| Thread context menu [core] | Copy (link, path, branch, thread ID), Rename, Regenerate title, Pin, Settle, Snooze, Mark unread, Organize (groups), Hand off (share with guest, move workspace, continue on another machine, turn into project), Pop out window, Project settings, Archive, Delete | One menu builder shared by sidebar rows and thread header | components/threadActionMenu.logic.ts, hooks/useThreadActions.ts |
| Archive [common] | Archive from menu (optional two-click confirm); restore or delete in Settings > Archived (searchable) | Archive disabled while running | components/settings/ArchivedThreadsPanel.tsx, lib/archivedThreadsState.ts |
| Delete [common] | Delete thread(s) with confirmation (permanently clears history) | Confirmation toggle in General; fallback navigation after delete | components/Sidebar.tsx (getFallbackThreadIdAfterDelete) |
| Unsent drafts [common] | Drafts appear as sidebar rows ("Unsent draft"); discard | Draft block above threads | components/sidebar/SidebarDraftBlock.tsx, composerDraftStore.ts |
| Thread search [core] | Type in sidebar search: title matches + server-side message content matches (You:/Agent: snippets); recent searches, clear history | Local title ranking merged with server `useThreadSearch`; history in localStorage | components/Sidebar.tsx, components/ThreadSearchMatch.tsx, searchQueryHistoryStore.ts, components/sidebar/SidebarThreadHeader.tsx |
| Thread jump hints [common] | Hold mod to see numbers; mod+1..9 jumps to that thread | Modifier-hold store shows hints | keybindings.ts (threadJumpCommandForIndex), components/Sidebar.logic.ts (useThreadJumpHintsVisible), shortcutModifierState.ts |
| Next/previous + recent switcher [common] | mod+shift+[ / ] next/prev in list; Ctrl+Tab MRU switcher (desktop) | Recent visits store, switcher overlay | components/recentThreads/RecentThreadSwitcher.tsx, recentThreadVisitsStore.ts |
| Prefetch on hover [internal] | Threads load fast on open | Intent prefetch | components/sidebar/useThreadIntentPrefetch.ts |
| Pop-out windows [niche/Labs] | Open a thread in its own window | Desktop window per thread | threadPopoutActions.ts, threadPopoutStore.ts |
| New thread buttons [core] | New thread (mod+N), new in current project (Shift+click / mod+shift+N), new without project (mod+alt+N), new thread in group/project | Header button + project folder header | components/sidebar/SidebarThreadHeader.tsx, components/sidebar/SidebarProjectFolderHeader.tsx |

## 3. Projects

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Project scope menu [core] | Filter sidebar to All projects or one project; search projects; jump to project settings; Add project | Scope picker at top of thread list | components/sidebar/SidebarProjectScopeMenu.tsx, sidebarProjectGrouping.ts |
| Add project [core] | Add local folder (browse with path autocomplete), create new Git repo (optionally publish private repo to GitHub etc.), clone from Git URL / host repo, open WSL folder; choose environment/machine | Command palette sub-flow | components/CommandPalette.tsx, components/CommandPaletteAddProject.tsx, hooks/useNewProject.ts, hooks/useAddProjectTargets.ts |
| No-project / scratch threads [common] | Start a thread without a project; later "Turn into project" | Scratch project | hooks/useScratchProject.ts |
| Project grouping across machines [niche] | Group same repo across environments (by repository, by path, or keep separate); per-checkout override | Logical projects map many checkouts | sidebarProjectGrouping.ts, hooks/useLogicalProjectEnvironments.ts |
| Project order [common] | Sort by updated, created, or manual | Setting in General | components/settings/SettingsPanels.tsx |
| Pin / archive project [common] | Pinned projects first in pickers; archive hides from pickers (threads kept) | Project settings panel + palette actions | components/ProjectPinButton.tsx, components/settings/ProjectSettingsPanel.tsx |
| Project settings page [common] | Rename, icon (Lucide icon, emoji, monogram + color, or favicon/image file), checkouts list, remove checkout/project, grouping rule | Settings > Projects with project picker | components/settings/ProjectsSettings.tsx, ProjectSettingsPanel.tsx, ProjectIconPickerDialog.tsx, ProjectFaviconPickerDialog.tsx, ProjectMonogram.tsx, ProjectFavicon.tsx |
| Project defaults [common] | Default model, fallback model, workspace mode, permissions, auto pull, merge method, worktree layout; inherited from env / the per-repo config file | Scoped settings with inheritance badges | components/settings/ProjectDefaultsSettings.tsx, SettingInheritance.tsx |
| Repositories / tracked folders [niche] | Add folders/repos to a project | | components/settings/ProjectRepositoriesSettings.tsx |
| Project actions (scripts) [common] | Define per-project run actions with shortcuts; import from the per-repo config file | Become `script.<id>.run` keybinding commands | components/settings/ProjectActionsSettings.tsx, projectScripts.ts, lib/projectScriptKeybindings.ts |
| Add project to another machine [niche] | Clone a project to another machine, copy git-ignored files | Dialog | components/AddProjectToMachineDialog.tsx |
| Project content search [common] | mod+shift+F search file contents (case, word, regex) | Overlay mode of palette | components/search/ProjectContentSearchDialog.tsx |
| Onboarding project import [common] | Scan for existing agent projects and import threads | | onboarding/projectImport.logic.ts, onboarding/useProjectScans.ts |

## 4. Command palette (mod+K)

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Root search [core] | Search commands, projects, threads; Actions + Recent Threads (12) groups | Fuzzy filter over groups; also searches thread content when server supports it | components/CommandPalette.tsx, CommandPalette.logic.ts, CommandPaletteResults.tsx |
| Modes [core] | command / files (mod+P "Go to file") / content (mod+shift+F) | `overlayModeForCommand`; Esc returns to command mode | commandPaletteStore.ts, shortcuts/commandPaletteCommands.ts |
| Submenus [common] | "New thread in…" project picker, add project browse (path input), theme picker, settings jump, port forwards | Nested views with Back | CommandPaletteContent.tsx, CommandPaletteProjectItems.tsx, CommandPaletteSettingsItems.tsx, CommandPaletteThemeItems.tsx, CommandPalettePortForwardItems.tsx |
| Thread actions [common] | Find in thread, copy prompt link, link PR, show linked items/subagents, share with guest, restart agent session, triage an issue | Built from current thread | CommandPaletteThreadActions.tsx, CommandPaletteThreadItems.tsx |
| App actions [common] | Open PRs/Issues/Workflows/Usage/Settings, toggle boring sidebar, focus workspace areas, MCP "use in another app", custom frontend | | CommandPalette.tsx |
| Theme/appearance from palette [common] | Change theme (per light/dark), change appearance, toggle theme editor | mod+alt+A, mod+alt+shift+A | CommandPaletteThemeItems.tsx |
| Port forwarding [niche] | Forward remote ports to localhost, open/copy/stop | | CommandPalettePortForwardItems.tsx |

## 5. Keybindings

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| ~85 default bindings [core] | See list in shared defaults (sidebar, panels, terminal, preview, composer, threads, usage) | VS Code–style `{key, command, when}` rules; when-expression AST (identifiers, !, &&, ||) with contexts like terminalFocus, composerFocus, isMac | packages/shared/src/keybindings.ts, packages/contracts/src/keybindings.ts, keybindings.ts |
| Central dispatcher [internal] | Shortcuts route to command handlers by scope | registerCommands with capture/when | shortcuts/dispatcher.ts, shortcuts/chatRouteCommands.ts, shortcuts/rightPanelShortcuts.ts |
| Keybindings editor [common] | Search by command/keys, record shortcut, edit when clause visually or as expression, conflict detection, reset to default, add keybinding, open keybindings.json | Writes server-side keybindings file | components/settings/KeybindingsSettings.tsx, KeybindingsSettings.logic.ts |
| Hot reload toast + invalid config warning [niche] | Toast when keybindings.json reloads or is invalid | Server config stream | components/KeybindingsUpdateToast.tsx, components/KeybindingsConfigWarning.tsx |
| Shortcut labels in UI [common] | Tooltips/menus show the bound keys | | components/ui/kbd.tsx, lib/surfaceShortcutKey.ts |
| Reopen closed view [common] | mod+shift+T reopens closed panel tab/browser | Closed-view stack | reopenClosedView.ts, closedViewStore.ts, components/ReopenClosedViewShortcut.tsx |

## 6. Settings (modal at /settings/*)

Shell [core]: left nav with groups (Preferences, Agents, Code, Connections, More), search box ("/" or mod+F) over ~180 indexed settings + every keybinding, deep-link highlight, **scope picker** (All / environment / project / checkout) with inheritance from environment and repo `the per-repo config file`, per-row reset, "Restore defaults", managed-policy notices. Files: routes/_chat.settings.tsx, components/settings/SettingsSidebarNav.tsx, settingsSearch.ts, settingsLayout.tsx, settingsScope.ts, SettingsScopeContext.tsx, SettingInheritance.tsx, useScopedSettings.ts.

| Section | Contents | Key files |
|---|---|---|
| General [core] | Notifications (thread notifications mode, in-app toasts); Sidebar (navigation entries, project grouping, project order, Working section); Confirmations (unpin, archive, delete, terminal close, quit shortcut: direct/hold/double); Display (usage bars show consumed, language, time format) | SettingsPanels.tsx (GeneralSettingsPanel), NotificationSettings.tsx |
| Appearance [core] | Color scheme + themes, contrast, glass opacity, chat width, HTML preview width, shared panel width, thread details, sidebar thread rows, effort display, math rendering, panel animation speed, env identification, fonts, composer context | AppearanceSettingsPanel.tsx, ThemeSettings.tsx, TypographySettings.tsx, SidebarRowLayoutRow.tsx |
| Chat [common] | Open at last message, tool-call visibility (incl. Zen), screen reader announcements + window title, skills in slash menu, rich-text composer, send shortcut, image resize, follow-up behavior, where subagents/side chats open | SettingsPanels.tsx (ChatSettingsPanel) |
| Diffs [common] | Diff colors, hide whitespace, default expanded/collapsed, stacked/split, open panels proactively, open PRs in app | SettingsPanels.tsx (DiffsSettingsPanel) |
| Keybindings [common] | See section 5 | KeybindingsSettings.tsx |
| Voice [niche] | Dictation provider, read aloud, mic order/test, language, dictionaries, cleanup model, filler removal, streaming | VoiceSettingsPanel.tsx |
| Snap Shot [niche] | Screen-capture shortcut, sound/flash/animations | SnapShotSettings.tsx |
| Providers [core] | Agent provider instances, usage providers, text generators, auto-update CLIs, health checks, compact idle threads | ProviderSettingsPanel.tsx, ProviderInstanceCard.tsx |
| Tools [niche] | MCP servers | ToolsSettingsPanel.tsx |
| Threads [common] | Default/fallback model, permissions, snooze options, snooze/resume on usage limits, auto-settle rules, response streaming, new-thread mode, add-project base dir, clone-into-host-folders, text-gen model, next-prompt suggestions, title instructions | SettingsPanels.tsx (ThreadsSettingsPanel), SnoozePresetsSettings.tsx, ThreadTitleInstructionsSettings.tsx |
| Browser [niche] | Agent browser access, profiles, viewport/zoom/appearance, recording options, open links in, search engine | (browser settings panel) |
| Devices [niche] | Device sources, simulators | DeviceSourcesSettings.tsx |
| Scheduled tasks [niche] | Cron-like agent tasks | ScheduledTasksSettings.tsx |
| Projects [common] | See section 3 | ProjectsSettings.tsx |
| Source control [common] | Auto pull, merge method, agent credits, issue trackers, host accounts/tokens, commit/PR writing, review guides | SourceControlSettings.tsx |
| Worktrees [common] | Cleanup, location, submodules, start from remote, branch naming | WorktreesSettings.tsx, BranchNamingSettings.tsx |
| Connections [niche] | Local environment, remote environments, load balancing, PR sharing | ConnectionsSettings.tsx |
| Access [niche] | Env icon, network access, Tailscale HTTPS, WSL, device approval, preview tunnel | AuthorizedClientsSettings.tsx |
| Secrets [niche] | Secret providers (only when supported) | SecretsSettings.tsx |
| Maintenance [niche] | Artifacts/logs cleanup, provider update checks, continue after restart, keep awake, background activity, git fetch interval, Diagnostics subpage (OpenTelemetry export) | SettingsPanels.tsx (MaintenanceSettingsPanel), DiagnosticsSettings.tsx |
| Labs [niche] | Opt-in with warning: Boring sidebar (group by project), Thread groups, group color background, two-line folder rows, pop-out windows, guest links, workflows, background compaction, MCP gateway, fast worktree checkout, agent feedback | LabsSettingsPanel.tsx |
| About [common] | Version, check/download/install updates, update track (stable/nightly), CLI command, mobile app, re-open Welcome page, licenses | SettingsPanels.tsx (AboutSettingsPanel), UpdateTrackSwitchDialog.tsx, OpenSourceLicenses.tsx |
| Archived [common] | Search, restore, delete archived threads | ArchivedThreadsPanel.tsx |

## 7. Appearance, themes, fonts

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Light/Dark/System [core] | Pick appearance mode; mod+alt+shift+A cycles | Stored in localStorage; follows OS media query | hooks/useTheme.ts, themePalette.ts |
| Built-in themes [core] | Standard + a sibling chat app, Grove, Ocean, Ember, Iris; choose separate theme for light and dark ("theme halves") | Theme cards with preview circles/wireframes | packages/shared/src/themePalettes.ts, components/settings/ThemeSettings.tsx, ThemePreviewCircles.tsx, ThemeWireframe.tsx |
| Theme editor [common] | Create/duplicate/edit theme: two colors (background, accent) with the rest derived, or advanced per-role colors; inspect/pick colors from the live app; custom CSS; light+dark palettes; floating panel (mod+alt+shift+T) | Live preview via CSS variables | components/settings/ThemeEditorPanel.tsx, ThemeEditorHost.tsx, themeEditorStore.ts, themeInspector.ts, ThemeColorPicker.tsx, ThemeCssEditor.tsx, themeCss.ts |
| Import/export themes [common] | Drop the reference app or VS Code theme JSON; export theme file | VS Code theme → palette conversion | components/settings/ThemeImportDialog.tsx, vscodeThemeImport.ts |
| Open VSX theme gallery [niche] | Search/install/update community VS Code themes | Downloads extension package and extracts themes | components/settings/ThemeSearchSection.tsx, openVsxThemes.ts |
| Environment themes [niche] | Remote environments publish themes | | themePalette.ts (environmentThemeDefinitionsAtom), hooks/useEnvironmentTheme.ts |
| Contrast + glass opacity [common] | Slider for border/color contrast; translucency of menus/dialogs/composer | | appearanceContrast.ts, themeBackground.ts |
| Fonts [common] | Interface, prompt, code, terminal font families and sizes (or one monospace font), font smoothing (macOS), word wrap default | System font picker with monospace validation; CSS vars on root | appearanceFonts.ts, components/settings/TypographySettings.tsx, FontFamilyPicker.tsx, SettingsFontPreviews.tsx |
| Layout widths + animations [common] | Chat width, HTML preview width, shared panel width, panel animation duration with preview | | components/settings/AppearanceSettingsPanel.tsx, PanelAnimationsPreview.tsx |
| Syntax theme readability [internal] | Code syntax colors adapted to theme | | lib/readableSyntaxTheme.ts, pierre-tree-theme.ts |

## 8. Notifications

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| System notifications [common] | Off / Notifications only / Sound only / Notifications with sound when a thread finishes, fails, or needs input/approval | Requests Notification permission; completion vs input sounds; suppressed for snoozed threads; 5s grace for background wakes | threadNotifications.ts, components/ThreadNotificationCoordinator.tsx, ThreadNotificationCoordinator.logic.ts, components/settings/NotificationSettings.tsx |
| In-app toasts [common] | Toast when another thread finishes/needs you while app focused | Setting toggle | components/ThreadNotificationCoordinator.tsx |
| Badge count [common] | Dock/taskbar badge or favicon badge with count | Canvas-drawn favicon on web/Windows | threadNotifications.ts (setNotificationBadge) |
| Window title status [niche] | Window title starts with thread status for screen readers | Chat setting | components/Sidebar.logic.ts (resolveWindowTitleThreadStatus) |
| Screen reader announcements [niche] | Live-region announcements of background threads | | components/BackgroundThreadAnnouncer.tsx, components/chat/ThreadActivityAnnouncer.tsx |

## 9. Onboarding and empty states

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| First-run gate [core] | Redirected to /welcome on first launch; retry/reload if settings fail | | components/onboarding/FirstRunGate.tsx, onboarding/firstRun.ts, onboarding/welcomeState.ts |
| Desktop sign-in step [common] | Sign in with GitHub/Google/email/passkey, or skip | | components/onboarding/DesktopSignInStep.tsx |
| Welcome page [core] | Set up agents (install CLI, sign in via browser/device code/terminal), browse ACP registry for more agents, import existing projects + threads, set up phone app via cloud sign-in, opt into usage stats, "Start without an agent" | Single page with steps; re-openable from About | components/onboarding/WelcomePage.tsx, WelcomeAgentSetup.tsx, onboarding/welcomePage.logic.ts, welcomeSetup.logic.ts, providerReadiness.logic.ts |
| No projects hero [core] | "What should we work on?" with Add project / Start without a project | | components/NoProjectsHero.tsx |
| Empty lists [common] | "No threads yet", "No active threads in X", "No archived threads", search empty states | | components/Sidebar.tsx, components/PageEmptyState.tsx, components/ui/empty.tsx |
| Hosted (web) no-computer state [niche] | "No computer connected / This computer is off", pairing link, download desktop | | components/HostedEmptyState.tsx |

## 10. i18n

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| UI language [common] | Choose System default or en, de, es, fr, ja, ko, pl, pt-BR, ru, sv, zh | gt-react (General Translation) with `gt`/`msg`/`<T>`/`plural`; JSON catalogs per locale; desktop uses OS locale list | i18n/locales.ts, i18n/runtime.ts, i18n/I18nProvider.tsx, i18n/initializeI18n.ts, i18n/messages.ts, apps/web/gt.config.json, i18n/translations/ |
| Time format [common] | System / 12-hour / 24-hour | Formatting locale separated from catalog locale | timestampFormat.ts |
| RTL-aware text [niche] | Mixed-direction message text | | textDirection.ts |
