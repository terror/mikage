# Settings

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/settings/

Conventions: `<cli>` is the CLI name, `<App>` is the product name in copy, `<machine>` is the environment's machine name. Copy in quotes is exact.

## Settings shell

- **Settings dialog** [core]: Settings opens as a large modal over the current view, not a separate page. The URL is `/settings/<pane>`. The header has a breadcrumb "Settings / <Pane>" and a close button (tooltip "Close (Esc)"). Esc closes the dialog. The desktop app opens it from the app menu "Settings..." (Cmd/Ctrl+,). The left nav has a "Search" box with a `/` hint, then grouped panes:
  - Preferences (group heading hidden): General, Appearance, Chat, Diffs & pull requests, Keybindings, Voice, SnapShots.
  - Agents: Providers, Tools, Threads, Browser, Devices, Scheduled tasks.
  - Code: Projects, Source control & issues, Worktrees.
  - Connections: Environments (`/settings/connections`), Sharing & access (`/settings/access`), Secrets.
  - More (group heading hidden): Maintenance, Labs, About, Archive.
  - Detail pages: Diagnostics (`/settings/diagnostics`, breadcrumb parent Maintenance) and Open source licenses (`/settings/open-source-licenses`, parent About).
  - Tools appears only when MCP servers exist or the Labs MCP gateway is on. Secrets appears only when an environment enables secret providers; `/settings/secrets` otherwise redirects to General.
  - Below 48rem wide the nav collapses to an icon rail.
  - Driven: yes (01-general.png, 02 to 25 for every pane).
  - Source: apps/web/src/components/settings/settingsLayout.tsx, apps/web/src/components/settings/SettingsSidebarNav.tsx, apps/desktop/src/window/DesktopApplicationMenu.ts.

- **Settings search** [common]: `/` or Cmd+F focuses the search box. Typing filters to matching settings and keybindings, shown as a result list in place of the nav. Each result has a title and its pane as subtitle; for example "theme" gives "Themes / Appearance", "Theme Editor: Toggle / Keybindings" and "Theme: Select / Keybindings". Up and Down move, Enter opens the pane and scrolls to the row, Esc clears. A query with no match shows "No settings found". A clear button (x) resets the box.
  - Driven: yes (61-settings-search.png).
  - Source: apps/web/src/components/settings/settingsSearch.ts, apps/web/src/components/settings/SettingsSidebarNav.tsx.

- **Scope sentence** [core]: Panes that hold server or project settings start with "Applying settings for [All projects v] across [All environments v]". Panes bound to one machine (Providers, Tools) read "Applying settings for [All projects v] on <machine>".
  - The project picker has "Search projects", "All projects", each project with a monogram badge, and "No project". Projects with the same name show their machine, address and path as a second line.
  - The environment picker has "All environments" and one row per environment. Offline ones are marked "Offline". "No matches found." when a search has no match.
  - Choosing a project turns every project-scoped row into an override for that project. Device-only rows then read "Saved on this device. Select All projects to change it." and are disabled. Environment-only rows read "Environment-wide setting. Select an environment to change it."
  - With several environments selected and values that differ, a row shows "Mixed" or "Mixed across selected environments".
  - Driven: yes (63-settings-project-scope.png, 64-settings-environment-scope.png).
  - Source: apps/web/src/components/settings/SettingsScopeSentence.tsx, apps/web/src/components/settings/settingsLayout.tsx.

- **Setting inheritance popover** [core]: A layers icon next to a row title opens "Show where this value comes from". It lists tiers top to bottom: Project, Environment (or `<cli>.json` when the checkout's file sets it), Default. Each tier shows its value; the effective tier has a check mark. Labels include "Built-in default", "Set on the environment", "Inherited from environment", "Inherited from the repository's <cli>.json", "Overridden for this project", "Same on all machines" and "Overridden by" with a count of projects. Buttons "Reset it", "Reset all" and "Reset override to default". Precedence: project override, then environment setting, then `<cli>.json`, then built-in default.
  - Driven: yes (41-setting-inheritance-popover.png).
  - Source: apps/web/src/components/settings/SettingInheritance.tsx, packages/contracts/src/settings.ts.

- **Per-row reset** [common]: A changed row shows a reset icon with an aria label "Reset <title> to default" (for example "Reset diff colors to default"). In a project scope it reads "Reset to inherited value".
  - Driven: no (seen in the accessibility tree only, not exercised).
  - Source: apps/web/src/components/settings/settingsLayout.tsx, apps/web/src/components/settings/SettingsPanels.tsx.

- **Restore device defaults** [common]: The General header has "Restore device defaults". It is disabled when nothing device-local differs from defaults. Clicking it opens "Restore default settings?" with "This will reset: <labels of changed settings>." and Cancel / Confirm (red). Only client (device) settings are reset. A theme reset failure toasts "Couldn't restore theme settings / Try again."
  - Driven: yes (60-restore-device-defaults.png; turned on In-app notifications, then restored).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Managed policy locks** [niche]: An administrator policy file can set defaults or lock settings. A locked row shows "Managed by <organization>." and is read-only; About shows "This environment is managed by <organization>. Some settings and features follow its policy." A connection without write permission shows "This connection lacks permission to change settings on <environments>." A disconnected environment shows "Reconnect the selected environment to change this setting."
  - Driven: no (no policy installed).
  - Source: apps/web/src/components/settings/settingsLayout.tsx, docs/user/managed-policy.md.

- **Settings storage** [core]: Device settings live in browser local storage (one versioned key) and sync between tabs. Server settings live per environment in `userdata/settings.json` under the `<cli>` home (default `~/.<cli>`). Project overrides are stored in server settings keyed by project id. Only these server keys can be project-scoped: worktree cleanup, default model, default permissions, default workspace, start-from-remote, submodules, automatic pull, default actions, agent browser access, agent device access, text generation model, thread title instructions, source control writer model and style, review guide model and instructions, agent credit removal, branch naming mode, prefix and instructions, merge method, auto-settle on merge, auto-settle days, keep threads with a PR, continue after restarts, response streaming, voice custom words, MCP servers, disabled skills and provider instances.
  - Driven: no (code).
  - Source: packages/contracts/src/settings.ts, apps/web/src/clientPersistenceStorage.ts.

## General

- **Thread notifications** [core]: Select, default "Off". Options "Off", "Notifications only", "Sound only", "Notifications with sound". Copy: "System alerts when a thread finishes, fails, or needs input or approval. Applies to this device while <App> is open." In a browser without HTTPS: "Notifications need a supported browser over HTTPS, or the desktop app. Sound only is still available." If denied: "Allow notifications in your browser or system settings, then choose this option again. Sound only is still available."
  - Driven: yes (59-general-notification-modes.png).
  - Source: apps/web/src/components/settings/NotificationSettings.tsx.

- **In-app notifications** [common]: Switch, default off. "Show a toast when another thread finishes, fails, or needs input or approval while this app has focus."
  - Driven: yes (60-restore-device-defaults.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Navigation entries** [common]: Dropdown button "3 of 3 on". "Choose which links appear in the sidebar. Settings always stays visible. Saved on this device." The entries are checkboxes: Pull requests, Issues, Usage. A "Show all navigation entries" action resets.
  - Driven: yes (popup opened; entries read).
  - Source: apps/web/src/components/settings/SidebarNavigationSettings.tsx.

- **Project grouping** [common]: Switch, default on. "Combine matching repositories across environments." Underlying modes: repository (default), repository path, separate. Projects can override with "Use global default / Group by repository / Group by repository path / Keep separate".
  - Driven: yes (01-general.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, packages/contracts/src/settings.ts.

- **Project order** [common]: Select, default "Last user message". Options "Last user message", "Created at", "Manual". "Order of projects in the sidebar project picker and command palette."
  - Driven: yes (options read from the open select).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Working section** [common]: Switch, default on. "Fold working and monitoring threads into a Working section. They return to the top of the inbox when they need you. The boring sidebar in Labs has no Working section."
  - Driven: yes (01-general.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Confirmations** [common]: Four switches. Unpin confirmation, default off ("Ask before unpinning a thread from the pinned section."). Archive confirmation, default off ("Require a second click on the inline archive action before a thread is archived."). Delete confirmation, default on ("Ask before deleting a thread and its chat history."). Terminal close confirmation, default on ("Ask before closing terminals and stopping their running processes."). The desktop app adds Quit shortcut with "Direct", "Hold" (default) and "Double press"; "Hold mode also quits on two quick presses."
  - Driven: yes (01-general.png); Quit shortcut no (desktop only).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, packages/contracts/src/settings.ts.

- **Show usage consumed** [niche]: Switch, default off. "Fill usage limit bars from 0% to 100% used instead of draining the remaining allowance."
  - Driven: yes (01-general.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Language** [common]: Select, default English. Options: System default, English, Deutsch, Español, Français, 日本語, 한국어, Polski, Português (Brasil), Русский, Svenska, 中文（简体）. "System default follows your browser or OS language."
  - Driven: yes (options read).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, apps/web/src/i18n/translations/en.json.

- **Time format** [common]: Select "Timestamp format", default "System default". Options "System default", "12-hour", "24-hour". "System default follows your browser or OS clock preference."
  - Driven: yes (options read).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

## Appearance and themes

- **Color scheme** [core]: Three cards: System, Light, Dark. Default System. Cmd+Option+Shift+A cycles System, Light, Dark. The command palette has "Change appearance" with System / Light / Dark.
  - Driven: yes (02-appearance.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx, packages/shared/src/keybindings.ts.

- **Theme gallery** [core]: Section "Themes" with "Create theme" and "Add theme" buttons. Built-in themes: the default theme (app-named), a chat-product theme, Grove, Ocean, Ember, Iris. Each card shows a preview and light/dark swatches; a theme can be picked separately for light mode and for dark mode. Card menu: Duplicate, Edit, Export theme file, Remove (custom themes only for Edit and Remove).
  - Driven: yes (49-appearance-colors-themes.png).
  - Source: apps/web/src/components/settings/ThemeSettings.tsx, docs/user/appearance.md.

- **Theme picker from the keyboard** [common]: Cmd+Option+A (when the terminal is not focused) opens the command palette at "Change theme", listing every theme with two swatches and "Current" on the active one. Footer: Up/Down Navigate, Enter Select, Backspace Back, Esc Back. Palette groups "For light mode" and "For dark mode" when they differ. Save failure toasts "Couldn't save theme selection / Try again."
  - Driven: yes (70-theme-picker-palette.png).
  - Source: apps/web/src/components/CommandPaletteThemeItems.tsx, packages/shared/src/keybindings.ts.

- **Theme editor** [common]: "Create theme" (or Edit, or Cmd+Option+Shift+T "Toggle theme editor") opens a floating, draggable panel over the app with Inspect, minimize and close. Fields: Theme name (placeholder "e.g. Rosewood"); Appearance Light / Dark (default Dark); Colors "Two colors, rest derived" with Background (#000000) and Accent (#346bf1). "Advanced" reveals "Filter colors" and every role grouped as Foundation (Surface #111111, Raised surface, Overlay, Text #f5f5f5 and more), Brand, Search, Context and Status. "Inspect app colors" lets you click the live app to find a role. A "Custom CSS" box follows. Buttons Cancel / Create theme. Edits preview live.
  - Driven: yes (50-theme-editor.png, 51-theme-editor-advanced.png).
  - Source: apps/web/src/components/settings/ThemeEditorPanel.tsx, docs/user/appearance.md.

- **Add theme: community search and file import** [common]: "Add theme" opens "Search community themes / Find open-source themes from Open VSX." Popular chips: Dracula, Catppuccin, Nord, Tokyo Night. Results say "<n> supported themes found." and each card shows downloads, a GitHub link and Install. Sort: Most downloaded, Best rated, Newest, Most relevant. Below "OR IMPORT A FILE": a drop zone for theme files or VS Code `.json` themes with "Choose files", and a "Theme JSON" textarea (placeholder `{version:1,name:"Rosewood",appearance:"light",colors}`). Buttons Cancel / Add theme. Importing a theme that exists asks "Already installed" with "Update existing" or "Keep both".
  - Driven: yes (52-theme-add-dialog.png, 53-theme-openvsx-search.png; searched "Nord", 6 results). Install not driven.
  - Source: apps/web/src/components/settings/ThemeImportDialog.tsx, apps/web/src/components/settings/ThemeSearchSection.tsx.

- **Custom CSS** [niche]: Themes can carry custom CSS. External resources (`url()` to remote hosts, `@import`) are blocked.
  - Driven: no (field seen, CSS not applied).
  - Source: docs/user/appearance.md, apps/web/src/components/settings/ThemeEditorPanel.tsx.

- **Environment themes** [niche]: An environment can carry a default theme and appearance, set only by CLI: `<cli> theme set <id>`, `<cli> theme clear`, `<cli> theme show`. Theme files live in `~/.<cli>/userdata/themes/<id>.json`. Minimal format: `{name, appearance, canvas, accent, colors}`. Agents running with Full access can write these files to restyle the app.
  - Driven: no (CLI only).
  - Source: docs/user/appearance.md, packages/contracts/src/settings.ts.

- **Background image** [niche]: A theme can use a background image, JPEG, PNG or WebP up to 16 MB, shown through the glass surfaces.
  - Driven: no.
  - Source: docs/user/appearance.md.

- **Contrast and glass opacity** [niche]: Sliders. Contrast default 100%, range 50 to 200%. Glass opacity default 80%, range 40 to 100%.
  - Driven: yes (45-appearance-interface.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx, packages/contracts/src/settings.ts.

- **Layout widths** [common]: "Shared panel width" switch, default off. "Chat width" select: Comfortable (default), Wide, Full. "HTML preview width": Match chat (default), Wide, Full.
  - Driven: yes (45-appearance-interface.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx.

- **Thread details items** [common]: Dropdown "11 of 16 on" choosing what the thread details panel shows: Environment, Local checkout or worktree, Open in editor, Project scripts, Branch and pull request, Git actions (off by default), Repositories, Changes, Servers, Automations, Lineage, Side chats, Agent tasks, Usage limits, Context window, Machine load. Items can be reordered. "Reset to default".
  - Driven: yes (47-appearance-thread-details-items.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx, packages/contracts/src/settings.ts.

- **Sidebar thread rows editor** [common]: "Customize" opens a dialog with a live Preview (toggles "One environment", "Multiple environments", "Randomize") and "Layout · drag items to move them". Lines: Top (Project icon, Project name, space, Time and status), Middle (Thread title, "One line"), Bottom (Environment "Icon and name", space, Running terminals, Running subagents, Pull request, Linked issues, Provider) and Hidden (Branch and worktree). Row height: "Fit each thread" or "Same height". Buttons Reset / Done. An environment can publish a default layout.
  - Driven: yes (48-appearance-sidebar-row-customize.png).
  - Source: apps/web/src/components/settings/SidebarRowLayoutRow.tsx, packages/contracts/src/settings.ts.

- **Effort display and math** [niche]: "Effort display": Word (default) or Bars. "Render math" switch, default off.
  - Driven: yes (45-appearance-interface.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx.

- **Panel animations** [niche]: Under Advanced. Duration slider, default 0 ms, range 0 to 400 ms, with a replay preview.
  - Driven: yes (45-appearance-interface.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx.

- **Environment identification** [niche]: Under Advanced. How the window marks which environment or channel it is: Artwork (default), Nightly artwork, Dev artwork, Pill, None. Showed "None" on this stable channel.
  - Driven: yes (45-appearance-interface.png).
  - Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/AppearanceSettingsPanel.tsx.

- **Composer context** [niche]: Under Advanced. Switch, default off; keeps the composer context strip visible.
  - Driven: yes (45-appearance-interface.png).
  - Source: apps/web/src/components/settings/AppearanceSettingsPanel.tsx.

- **Typography** [common]: "Interface font" (system font, size 16 px, range 12 to 20) and "Monospace font" (Menlo, 13 px, range 10 to 18) each with a live preview. Advanced: "Separate fonts" splits prompt (14 px, 12 to 20) and terminal (12 px, 8 to 20) from the others; "Font smoothing" (macOS desktop only, default on). Font family fields are free text up to 200 characters. "Word wrap" switch, default on.
  - Driven: yes (46-appearance-typography.png).
  - Source: apps/web/src/components/settings/TypographySettings.tsx, packages/contracts/src/settings.ts.

## Chat

- **Rich text composer** [common]: Switch, default on. "Show formatted Markdown as you type."
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Send shortcut** [core]: Select, default "Enter". Options "Enter", "<Mod> + Enter for multiline prompts", "<Mod> + Enter always". "Choose when Enter sends a prompt or inserts a new line".
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Resize image attachments** [niche]: Switch, default on. "Scale attached images to at most 2000px on the longest edge. Turn off to keep original dimensions up to 10 MB; some providers reject oversized images in long threads. Saved on this device."
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Show skills in slash menu** [niche]: Under Advanced. Switch, default on. "Also include skills in the / command menu. Skills always appear when you type $."
  - Driven: yes (expanded Advanced).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Follow-up behavior** [core]: Select "Steer" (default) or "Queue". "Queue follow-ups while the agent runs or steer the current run. Press <Mod> + Enter to do the opposite for one message." The modifier text adapts to the send shortcut (Mod+Shift+Enter when Mod+Enter sends).
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Open subagents and side chats in** [common]: "Side panel" (default) or "Main view". "Where a click opens a subagent, a side chat, or a thread on a linked environment. <Mod>-click or middle-click opens it in the main view instead."
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Open threads at your last message** [niche]: Switch, default off. "Show your last message at the top with the reply below it, instead of jumping to the end."
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Tool calls in chat** [common]: "Show all" (default), "Hide successful", "Hide all", "Zen". "Hide the commands, edits, and searches agents run. Hide successful keeps failures. Zen shows only final answers. Approvals, questions, and errors always show."
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Screen reader announcements** [niche]: "Status only" (default), "Status and messages", "Everything". "Screen reader window title" switch, default off: "Start the window title with the thread's status, like Needs approval, and its name, so screen readers read them first when you switch apps."
  - Driven: yes (03-chat.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

## Diffs & pull requests

- **Diff display defaults** [common]: "Diff layout" Stacked (default) or Split ("The toggle in the diff toolbar changes this too."). "Hide whitespace changes by default" switch, default on. "Default diff file state" Collapsed (default) or Expanded, also used by a pull request's Code tab. "Diff colors" "Red & green" (default) or "Blue & orange", applied to change counts too.
  - Driven: yes (04-diffs.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Open panels proactively** [niche]: Switch, default off. "Open active subagents and linked pull requests first. Otherwise, open Changes for edits to at least 3 files or 50 lines."
  - Driven: yes (04-diffs.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Open pull requests in <App>** [niche]: Switch, default on. Pull request links open the in-app pull request view instead of the host's web page.
  - Driven: yes (04-diffs.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, packages/contracts/src/settings.ts.

## Keybindings

- **Keybindings editor** [core]: A list grouped by area (Navigation, Threads and more). Each row shows the command name ("Command Palette: Toggle"), its "When" clause (for example `!terminalFocus`, `rightPanelOpen && !terminalFocus`, "Always") and the key chips. Unbound commands read "No keyboard shortcut assigned. Click Unassigned to set one." Clicking a chip records a new shortcut; "Add keybinding" adds a second binding for a command. Bindings are environment-wide and stored in the environment's keybindings file; an invalid file toasts "Invalid keybindings configuration". Defaults include Cmd+K palette, Cmd+P file picker, Cmd+B sidebar, Cmd+N new chat, Cmd+1 to Cmd+9 thread jump, Cmd+Option+A theme, Cmd+Option+Shift+A appearance, Cmd+Option+Shift+T theme editor.
  - Driven: yes (05-keybindings.png).
  - Source: apps/web/src/components/settings/KeybindingsSettings.tsx, packages/shared/src/keybindings.ts.

## Voice

- **Transcription** [common]: "Transcribe with" picks the environment that runs speech-to-text ("Your first dictation uses <machine>, so audio stays on this computer."). "Model" shows the local model, default "Parakeet Unified English 0.6B · 697 MB · Not downloaded" with Download. The model unloads after 15 minutes idle by default. "Language" Auto (fixed to English for that model). "Your dictionary": "Names and terms to spell your way, saved on this device." with Add; projects can add their own words. "Clean up transcripts": "Off by default. Sends the transcript and nearby draft text, never audio, to the cleanup model." "Raw audio": attach a recording instead of transcribing. Advanced holds silence filtering, streaming and filler-word removal (all on).
  - Driven: yes (06-voice.png). Download not driven.
  - Source: apps/web/src/components/settings/VoiceSettingsPanel.tsx, packages/contracts/src/settings.ts.

- **Read aloud** [niche]: "Speech provider", default Off. "Read completed replies with the play button beside Copy. Hosted providers receive the response text through the selected environment; a local model runs on it."
  - Driven: yes (06-voice.png).
  - Source: apps/web/src/components/settings/VoiceSettingsPanel.tsx.

## Threads

- **New project defaults** [common]: "Add project starts in", text field, shows "~/" ("Leave empty to use "~/" when the Add Project browser opens."). "Clone into host folders" switch, default off: "Clones go to github.com/owner/repo under the folder above, like ghq."
  - Driven: yes (62-threads.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Default model and fallback** [core]: "Model": model and effort pickers ("6.3 Astra", "Low · Standard" here). "Default model for new threads, selected automatically. Projects can override it." "Fallback model", default None: "Used for new threads when the default model's provider is out of usage." Mixed environments show "Automatic (mixed)".
  - Driven: yes (62-threads.png).
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx.

- **Default permissions** [core]: Select, default "Full access". Options with descriptions: "Supervised" (Ask before commands and file changes.), "Auto-accept edits" (Auto-approve edits, ask before other actions.), "Auto" (Supported providers approve routine actions; others still ask.), "Full access" (Allow commands and edits without prompts.). Projects can override.
  - Driven: yes (options read).
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx.

- **Default workspace** [core]: "Current checkout" (default) or "New worktree". "Where new threads start. Projects and their <cli>.json can override it."
  - Driven: yes (options read; 43-project-actions-cli-json-import.png shows a project inheriting New worktree from its file).
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx.

- **Snooze options** [common]: An editor for snooze menu presets. Each row is "In <n> <minutes|hours>" with a stepper, or "Today" / "Tomorrow" / a weekday "at <time>". Defaults: in 1 hour, in 3 hours, today 6:00 PM, tomorrow 9:00 AM, Monday 9:00 AM. Each row previews its label and time ("In 1 hour 1:24 AM", "This evening 6:00 PM"). Row warnings: "Passed for today", "Duplicate of an option above", "Same time as an option above". Footer "Menu now: In 1 hour · In 3 hours · This evening · Tomorrow · Indefinitely". "Add option"; at most 8 options; up to 30 days ahead. With no options, "Menus offer only Custom…".
  - Driven: yes (65-threads-snooze-usage-autosettle.png).
  - Source: apps/web/src/components/settings/SnoozePresetsSettings.tsx, packages/contracts/src/settings.ts.

- **Usage limits** [common]: "Resume after usage limits", default off: "Automatically resume threads when their usage limits reset. You can cancel auto-resume in each thread." "Snooze until limits reset", default off: "Snooze threads until their usage limits reset. Enable auto-resume to continue the agent after the reset."
  - Driven: yes (65-threads-snooze-usage-autosettle.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Auto-settle** [core]: "Auto-settle merged threads", default on: "Settle a thread when its pull request merges. Closed pull requests still settle automatically." "Auto-settle inactive threads", default on with 7 days (1 to 90): "Sidebar threads with no activity for this long settle automatically." and "Any new activity un-settles a thread automatically." "Keep threads with a PR", default off: "Inactivity does not settle threads with a pull request. Merge and close still do." All three are project-scoped.
  - Driven: yes (65-threads-snooze-usage-autosettle.png, 66-threads-text-generation.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Text generation model** [common]: Model picker ("6 Luna" here). "For thread titles and other generated text. Source control has its own setting. Text generators from Providers also appear here." Errors: "Text generation model not saved", "No text generation providers available."
  - Driven: yes (66-threads-text-generation.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Suggest next prompt** [niche]: Switch, default on. "Show a predicted next message in the empty composer after a turn, for providers that support it. Tab uses it on web and desktop, Space on mobile. Each is an extra cached request on your plan. Open threads may need a restart to pick up a change."
  - Driven: yes (66-threads-text-generation.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Thread title instructions and response streaming** [niche]: Under Advanced. "Thread title instructions" free text appended to the title prompt. "Response streaming": "Show finished paragraphs" (default; "Each paragraph or code block appears as soon as it is complete.") or "Wait for the full response" ("Text appears once the agent finishes its turn.").
  - Driven: yes (expanded Advanced).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Compact idle threads** [niche]: On Providers, Advanced. "When you return" (default), "Before the cache expires (beta)", "Never". "When to compact an idle Claude thread over 200,000 tokens: after you return, just before its prompt cache expires, or never. Each Claude provider can override this."
  - Driven: yes (08-providers.png text).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

## Agents panes (brief)

- **Providers** [core]: Status list with "Refresh provider status" and "Checked <time> ago". Each provider shows version and auth ("Authenticated · <plan>"). "Add provider" creates another instance. Instance page: Display name, Usage access, Environment, Runtime (install, "Installed."), Account (Change account, Sign out), Binary path, home path, shadow home path, Launch arguments, Environment variables ("Add variable"), Models ("Disable all", "Add custom model", per-model Fast mode). Usage providers ("Add hub", "Add HTTP source"). Text generators ("Add generator": "Add a model API to write thread titles, commit messages, and other short text without starting a coding agent."). Advanced: "Automatically update provider CLIs" (default off; "Install newer provider CLIs when no agent is working. Needs provider update checks; pinned or manually installed CLIs are left alone."), "Health check interval" (300 seconds; 0 disables).
  - Driven: yes (08-providers.png).
  - Source: apps/web/src/components/settings/ProviderSettingsPanel.tsx, packages/contracts/src/settings.ts.

- **Tools (MCP servers)** [common]: "MCP servers" with "Add server"; empty: "No MCP servers / Add one here, or from the servers your agents use below." "Found in your agents" lists servers from each agent's own config (Server, Address or command, From) with Add: "Adding one copies it to <App> without changing their files." Per-tool approvals and disabled skills are also stored here.
  - Driven: yes (09-tools.png).
  - Source: apps/web/src/components/settings/ToolsSettingsPanel.tsx, packages/contracts/src/settings.ts.

- **Browser** [common]: "Agent browser access" switch, default on ("Allow agents to use the shared browser. Projects can override it."). "Browser profiles" (Default; "Add profile", including cookie import from another browser on desktop). "Open links in": Your default browser (default) or the app; Cmd/Ctrl-click always opens the default browser. "Auto-show floating preview", default on. "Search engine": DuckDuckGo (default), Google, Bing, Brave, Kagi, Ecosia, Custom (URL with `%s`, max 2048 characters). Advanced, desktop only: recording frame rate 30 fps, show key presses, show mouse presses (both off).
  - Driven: yes (11-browser.png).
  - Source: apps/web/src/components/settings/IntegrationsSettings.tsx, docs/user/browser-import.md.

- **Devices** [niche]: "Use devices" (simulators and emulators in the Device panel) and "Agents can use devices", both off; "Device sources" with "Add source" and "Local simulators".
  - Driven: yes (12-devices.png).
  - Source: apps/web/src/components/settings/DeviceSourcesSettings.tsx.

- **SnapShots** [niche]: Desktop-only screen capture for prompts. The web shows "Only available in the desktop app." Keys: enabled (off), include accessibility tree (on), shortcut "both Shift keys", sound (on; soft pop or camera shutter), flash and animations (on).
  - Driven: yes (07-snap-shot.png shows the desktop-only notice).
  - Source: packages/contracts/src/settings.ts.

## Projects and project settings

- **Projects list** [core]: "Choose a project / Choose a project to manage its name, icon, checkouts and actions." "Add project" and "Import projects and their threads" (opens the welcome page import for the environment). "Your projects" lists each project with monogram and path. "Default actions": "Inherited by every project on this environment unless overridden." ("No actions configured.", "Add action").
  - Driven: yes (14-projects.png).
  - Source: apps/web/src/components/settings/ProjectsSettings.tsx.

- **Add project** [core]: Sources "New project", "Local folder", "Git URL", "GitHub repository". Local folder browses from the "Add project starts in" folder.
  - Driven: yes (37-projects-add-project.png; added a local folder).
  - Source: apps/web/src/components/settings/ProjectsSettings.tsx, docs/user/project-settings.md.

- **Project page** [core]: Selecting a project sets the scope to it. Banner: "Can't find a setting? Keep this project picked above and hop to any other settings page." Rows: Name (error "Project title cannot be empty", "Failed to rename project"); Project icon "Automatic" with "Choose icon" / "Choose file"; Pin; Archive. "New threads": Model ("Model for new threads in this project."), Workspace ("Where new threads in this project start."). Then Actions, Repositories ("Add folder"), Checkouts (grouping rule "Use global default / Group by repository / Group by repository path / Keep separate").
  - Driven: yes (38-project-settings-foo.png).
  - Source: apps/web/src/components/settings/ProjectSettingsPanel.tsx, apps/web/src/components/settings/ProjectDefaultsSettings.tsx.

- **Project icon picker** [common]: "Choose project icon / Choose an icon, emoji, or monogram." Tabs Icons, Emoji, Monogram. 18 colors (Gray to Rose). "Search all Lucide icons"; categories Work, Code, Files, Status, Objects, Places. "Save icon". An icon file can also be chosen, or set by `iconPath` in `<cli>.json`.
  - Driven: yes (42-project-icon-picker.png).
  - Source: apps/web/src/components/settings/ProjectSettingsPanel.tsx.

- **Remove project** [core]: Danger row "Remove project": "Deletes the project entry and its threads. Files on disk are not touched." Confirm dialog: 'Remove project "<name>"?', "Path: <path>", "Environment: <machine>", "Any archived threads are deleted from <App>. Provider sessions are kept.", "This removes only the project entries, not the files on disk.", "This action cannot be undone." Cancel / Confirm (red). A project on several machines offers "Remove this project everywhere".
  - Driven: yes (71-project-remove-confirm.png; confirmed).
  - Source: apps/web/src/components/settings/ProjectSettingsPanel.tsx.

- **Project actions (scripts)** [core]: "Add Action" dialog: "Actions are project-scoped commands you can run from the top bar or keybindings." Fields: icon (play, test, lint, configure, build, debug); Name (placeholder "Test"); Keybinding ("Press shortcut"; "Press a shortcut. Use Backspace to clear. Shortcuts are environment-wide. Projects using the same action share its shortcut."); Command (placeholder "bun test", max 4096 characters); Preview URL (optional, placeholder "http://localhost:5173", "Open this URL in the in-app preview when this action runs."). Switches: "Run automatically on worktree creation"; "Wait for it to finish before the agent starts" (enabled only after the first; maps to `async: false`); "Run in the thread's worktree when the thread settles"; "Stop this action when the thread settles"; "Open preview automatically when this action runs" (needs a URL). Cancel / Save action. At most 50 actions. Errors "Actions not saved", "Different actions across checkouts".
  - Driven: yes (39-project-action-editor.png, 40-project-actions-list.png).
  - Source: apps/web/src/components/settings/ProjectActionsSettings.tsx, apps/web/src/components/ProjectScriptsControl.tsx.

- **<cli>.json project file** [core]: A file at the repository root, read per checkout. Fields: `$schema`, `iconPath`, `defaultThreadEnvMode` (local or worktree), `worktreeSubmodules` (recursive, top-level, none), `worktreeSparsePatternsPath`, `ignoreRepositories`, `worktreeLayout` {create, remove} (commands; require approval before first run), `scripts` (max 50, same fields as actions: name, command, icon, runOnWorktreeCreate, async default true, stopOnSettle, runOnSettle, previewUrl, autoOpenPreview). Settings it sets show "Inherited from the repository's <cli>.json". An invalid file shows "<cli>.json is invalid" with the parse error.
  - Driven: yes (43-project-actions-cli-json-import.png; wrote a file with a default workspace and two scripts).
  - Source: docs/user/project-settings.md, packages/contracts/src/settings.ts.

- **Import actions from <cli>.json** [common]: The Actions menu has "Import from <cli>.json / Add actions declared by this checkout without editing them first." listing each script. An imported action shows a badge with its source name.
  - Driven: yes (44-project-import-scripts-menu.png; imported "Setup").
  - Source: apps/web/src/components/settings/ProjectActionsSettings.tsx, apps/web/src/components/settings/useProjectScriptSettings.ts.

## Source control & issues

- **Repository defaults** [common]: "Automatically pull", default off ("Keeps the default branch current when the checkout has no local changes or commits. Projects can override it."). "Remove agent credits when merging", default off ("Remove recognized agent credit lines from merge and squash messages on hosts that support it, keeping human co-authors. Includes auto-merge. Excludes merge queues, stack merges, and existing commits."). "Default merge method": "Last selected" (default) or a fixed method: merge, squash, rebase, fast-forward (offered per host) ("Last selected reuses whatever you chose most recently on this device.").
  - Driven: yes (15-source-control.png).
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx.

- **Version control and hosts** [common]: Lists detected tools with versions: Git ("Available"), Jujutsu ("Coming Soon"). Source control providers: GitHub (via gh, "Authenticated as <user>"), GitLab, Bitbucket (token), Azure DevOps, Forgejo / Gitea and others, each with an install or sign-in hint when unavailable. Issue trackers: Linear and Jira ("Not connected. Add your personal API key to list its issues.").
  - Driven: yes (15-source-control.png).
  - Source: apps/web/src/components/settings/SourceControlSettings.tsx.

- **Commit and pull request writing** [common]: "Repository conventions" (default; "Commit messages and pull request titles and descriptions match each project's history."), "Conventional Commits", "Custom instructions". Follows change request templates by default. Separate writer model. "Review guides (beta)", default off: "Add a Guide tab to pull requests. An agent explains the changes and points out decisions that need review."
  - Driven: yes (15-source-control.png).
  - Source: apps/web/src/components/settings/SourceControlSettings.tsx, packages/contracts/src/settings.ts.

## Worktrees and cleanup

- **Worktree location** [core]: Text field, default empty. "Folder where new worktrees are created, on any drive, such as D:\worktrees or ~/worktrees. Existing worktrees stay where they are. Leave empty to use the <App> home folder."
  - Driven: yes (16-worktrees.png).
  - Source: apps/web/src/components/settings/StorageSettings.tsx.

- **Start new worktrees from remote** [common]: Switch, default on. "Uses the latest commit of the base branch's tracked remote branch, even if its name differs. Otherwise uses the same-named branch on origin. Uses your local branch if that remote branch is missing."
  - Driven: yes (16-worktrees.png).
  - Source: apps/web/src/components/settings/WorktreesSettings.tsx.

- **Worktree submodules** [niche]: Under Advanced. Recursive (effective default), Top-level, None. "How new worktrees populate git submodules. Projects and their <cli>.json can override it."
  - Driven: yes (expanded Advanced).
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx.

- **Worktree branch naming** [common]: "Static prefix" (default), "Semantic prefix" ("The model chooses a prefix that describes the work, such as feat/add-search, fix/login-timeout, or refactor/auth."), "Custom instructions" ("Appended to the naming prompt. The model returns the complete branch name; no prefix or suffix is added."). "Branch prefix", default `<cli>`: "For example, <cli> or <cli>/ produces <cli>/add-search. Leave empty for no prefix." Names come from the first message.
  - Driven: yes (16-worktrees.png).
  - Source: apps/web/src/components/settings/BranchNamingSettings.tsx.

- **Worktree cleanup rules** [core]: "Delete worktrees with deleted threads" ("Remove unused worktrees when active or archived threads are deleted. Worktrees with local changes are kept."), "Delete merged worktrees" ("Remove worktrees whose pull request is merged and whose commits are included in the default branch."), "Delete inactive worktrees" (Off or N days, 1 to 3650: "Branches and thread history are kept."). Advanced: "Delete settled worktrees" (Off or 0 to 3650 days; "Set 0 days to remove them at the next cleanup."), "Delete unchanged worktrees" ("Remove worktrees with no commits beyond the default branch."), "Keep worktrees with local changes": "Uncommitted changes" (default; "Keeps edits and untracked files. Deletes ignored files, including .env."), "Edited tracked files" ("Deletes untracked and ignored files, including .env."), "Any local files" ("Includes ignored files, except node_modules."). All off by default. A project can choose "Inherit", "Off" or "Custom".
  - Driven: yes (16-worktrees.png and Advanced).
  - Source: apps/web/src/components/settings/StorageSettings.tsx, packages/contracts/src/settings.ts.

- **Fast worktree checkout** [niche]: Labs. "On a Mac, clone new worktrees from a checkout cached in the <App> home folder instead of writing every file. Uses Git's normal checkout when it can't. Turning it off deletes the cache."
  - Driven: yes (55-labs.png).
  - Source: apps/web/src/components/settings/LabsSettingsPanel.tsx.

## Scheduled tasks

- **Scheduled tasks list and empty state** [core]: Empty: "No scheduled tasks yet / A task runs a prompt on a schedule, in a project checkout or a new worktree, and shows up in the sidebar as a thread when it runs." "Start from an example" offers three templates with "Use template": "Daily at 02:00 / Nightly dependency check / Update outdated dependencies and open a PR if tests pass.", "Weekdays at 09:30 / Triage new issues / Label and summarize issues opened since yesterday.", "Every 6 hours / Watch flaky tests / Rerun the flaky suite and report tests that failed twice." "How a run works": "On schedule / The task starts at its time as long as the environment is running.", "In its workspace / A project checkout or a fresh worktree, with the model you chose.", "As a thread / It lands in the sidebar as a thread, like any other run." With tasks, rows are grouped under an environment heading. Each row: title, prompt, schedule label with status (for example "Weekdays at 9:00 AM ET · Paused", "On webhook · Listening", "Every 30 min", "Once, <time>"), next run ("in 5m", "in 3h", "in 2d", "in under a minute"), last result ("Never run", "Succeeded", failed) or "Not scheduled", an enable switch ("Enable <title>") and "Actions for <title>".
  - Driven: yes (13-scheduled-tasks.png, 28-scheduled-tasks-list.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, apps/web/src/components/settings/scheduledTasksSettings.logic.ts.

- **Task form** [core]: "New task" / "Edit task". "Run a prompt automatically on an interval, at a fixed time, once at a set date, or when a webhook is called." Fields: "Runs on" (environment); Name (placeholder "e.g. Check for Sentry issues"); Destination; Project; Workspace; Base branch (for new worktrees: "From master (remote)" or "master current"); Prompt (placeholder "What should the agent do each time this runs?"); Model and effort; Schedule; Gate script; Enabled ("Disabled tasks stay saved but do not run."). Buttons Cancel / Create task (or Save task).
  - Driven: yes (26-scheduled-task-new.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx.

- **Destination** [core]: "New thread each run" (default), "One thread, continuing the conversation", "One thread, fresh session each run". The one-thread modes add a thread picker ("Started by the first run", "Search threads", "No threads found.") and the note "Deleting the thread also deletes this task." Continuing mode adds Delivery: "Queue" (default; "Waits for the current turn to finish, then starts a new turn.") or "Steer or start" ("Steers the current turn when it can take new input. Otherwise works like Queue, which starts a new turn when the thread is idle.").
  - Driven: yes (34-scheduled-task-continue-destination.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, packages/contracts/src/scheduledTask.ts.

- **Workspace** [core]: "Create a new worktree", "Use the project checkout", "Use a specific checkout" (adds "Checkout path", placeholder "/path/to/checkout"; error "Checkout path is required").
  - Driven: yes (26-scheduled-task-new.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx.

- **Schedule types** [core]: "At a time": "Run at" time with the time zone abbreviation and "on" day toggles Mo to Su; default 9:00 AM on weekdays; "Every day" when all are on; label "Weekdays at 9:00 AM ET" or "Daily at 2:00 AM". "Once": "Run on" date and time (errors "Pick a date and time.", "That time does not exist in your time zone."). "Every interval": "Run every N minutes", minimum 1 minute ("Enter an interval of at least one minute."). "On webhook": see below. Times use the environment's time zone. A missed fixed-time run is skipped if more than 10 minutes late; intervals keep their cadence.
  - Driven: yes (33-scheduled-task-daily-menu.png, 26-scheduled-task-new.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, apps/server/src/scheduledTasks/Schedule.ts.

- **Gate script** [common]: Optional shell script. "Runs before each scheduled run. The agent starts only if it exits 0." Timeout 60 s. Not offered for webhook tasks.
  - Driven: yes (field seen; not run).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, packages/contracts/src/scheduledTask.ts.

- **Validation** [common]: Toasts on save: "Scheduled task is incomplete / Add a title, prompt, project, and model.", "Invalid interval", "Invalid run time", "Signing secret is required / Enter the signature header and secret.", "Invalid age limit / Enter whole minutes from 1 to 1440, or leave it blank.", "Duplicate request key must contain a valid request placeholder.", "Coalesce window must be whole seconds from 10 to 3600.", "Could not save scheduled task", "Reconnect this environment before saving.", "This scheduled task no longer exists."
  - Driven: yes (35-scheduled-task-validation.png, the incomplete toast).
  - Source: apps/web/src/components/settings/scheduledTasksSettings.logic.ts.

- **Row actions** [core]: Menu Edit / Run now / Delete; webhook tasks have Edit / Deliveries / Delete. Delete confirms 'Delete "<title>"?' / "This cannot be undone." Cancel / Confirm. The switch pauses and resumes. Run now starts a run immediately.
  - Driven: yes (29-scheduled-task-actions-menu.png, 36-scheduled-task-delete-confirm.png). Run now not driven, to avoid spending agent turns.
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx.

- **Run behaviour** [core]: Each run becomes a thread in the sidebar. A successful run with no reply settles the thread quietly, without an alert. A run is queued, never parallel, per task; at most 20 queued. Run status: never, queued, running, succeeded, failed. Failure reasons: "The run failed.", "The run was stopped.", "The run was cancelled.", "The run was rolled back.", "The filled-in prompt is too long." Outcomes are tracked for up to 24 hours. A managed policy can block tasks ("blocked by policy").
  - Driven: no (no run started).
  - Source: apps/server/src/scheduledTasks/ScheduledTaskService.ts, packages/contracts/src/scheduledTask.ts.

## Webhooks

- **Webhook trigger** [core]: Schedule "On webhook". Before saving: "The URL appears after you save." After: the URL under `/api/hooks/<token>` with Copy and Rotate. Rotate confirms "Rotate this webhook URL? The current URL stops working." Local-only copy: "Only this computer can call this address. Link the app's Connect relay for a public URL." Relay copy: "Held for up to 24 hours while this environment is offline." or "Forwarded live. Requests fail while this environment is offline." with "Change in Sharing & access". The prompt can use placeholders such as `{{body.action}}`, `{{headers.x}}`, `{{query.y}}`. GET, POST, PUT and PATCH are accepted (HEAD gets 405). Body up to 1 MiB (413 beyond). Rate limited to 60 per minute per task (429 with `retry-after: 60`). Recorded deliveries return 202 with a run or delivery id; the response header `x-<cli>-hook-outcome` names the outcome.
  - Driven: yes (27-scheduled-task-webhook-form.png; created a task and POSTed to it with curl, got 202 and outcome "filtered").
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, apps/server/src/scheduledTasks/webhookRoute.ts, docs/user/workflows.md.

- **Webhook filters** [common]: "Add filter" rows of path (placeholder "body.action"), operator ("equals", "does not equal", "is one of", "starts with", "exists") and value (placeholder "opened"), with a trash button. Paths start with body, headers or query; a `[]` segment matches any array item. All filters must match; at most 16.
  - Driven: yes (27-scheduled-task-webhook-form.png; a filter rejected a request).
  - Source: apps/server/src/scheduledTasks/webhookFilter.ts, packages/contracts/src/scheduledTask.ts.

- **Webhook age, dedupe and coalescing** [niche]: "Skip requests older than" minutes, 1 to 1440, blank means "Run every request". "Duplicate request key" (placeholder `{{headers.delivery-id}}`): "Requests with the same key run only once within 7 days." "Coalesce key" (placeholder `{{body.id}}`) and "Coalesce window" seconds, 10 to 3600, default 120: requests with the same key inside the window start one run when the window closes.
  - Driven: yes (fields seen in 27-scheduled-task-webhook-form.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, packages/contracts/src/scheduledTask.ts.

- **Webhook signature** [common]: "Require signature": "Reject requests without a valid HMAC-SHA256 signature of the body." Header (default "x-hub-signature-256"), Prefix ("sha256=", placeholder "None"), Encoding hex or base64, Secret (placeholder "Shared secret", or "Unchanged" when editing).
  - Driven: yes (fields seen).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, apps/server/src/scheduledTasks/webhookVerification.ts.

- **Deliveries log** [common]: "Deliveries · <title>" / "Recent requests to this task's webhook URL." Empty: "No requests yet." Refresh / Done. Rows: outcome badge, method, relative time, reason, e.g. "Filtered POST just now Filter 1 (body.action) did not match." Outcome labels: Accepted, Opened window, Coalesced, Duplicate, Filtered, Bad signature, Task paused, Rate limited, Too old, Run failed. Detail view: "Prompt sent to the agent" (or "No run was started for this request." / "Run scheduled when the window closes; no run started yet."), Headers, Query, Body or "Body (truncated)" (64 KiB kept), "(empty)", "Empty placeholders: …", "Signature verified". Back / Done. Kept: 50 deliveries, plus 20 dedupe and 20 filtered.
  - Driven: yes (30-scheduled-task-deliveries.png, 32-scheduled-task-delivery-detail.png).
  - Source: apps/web/src/components/settings/ScheduledTasksSettings.tsx, apps/server/src/scheduledTasks/ScheduledTaskService.ts, apps/server/src/scheduledTasks/webhookDedupe.ts.

## Workflows (Labs)

- **Workflows** [niche]: Off by default; Labs switch "Workflows": "Run multi-step workflows from files in the workflows folder of this server's <cli> home. Open them from the command palette. While off, nothing in that folder runs; runs wait until it is on again." With it off the Workflows page says "Workflows are off / Turn them on for this server in Settings → Labs." On: tabs "Needs you", "All runs", "Definitions". Empty runs: "No workflow runs yet / A workflow ties agents, code, schedules and questions to you into one run that survives restarts. Write one under Definitions, or ask an agent to. Read the guide". Definitions: "Every file in <home>/workflows defines workflows. A change to one is picked up without a restart." with "New file". Workflows are durable TypeScript files. Triggers: every N, daily (skipped if missed by over 10 minutes), webhooks (1 MiB, 60 per minute), issues and pull requests. Code steps retry after 5, 20 and 80 minutes. "Skipped runs kept" default 500 (0 to 10000). CLI: `<cli> workflow start | list | show | resume | cancel | questions | signal | withdraw | hooks | store`.
  - Driven: yes (56-workflows-page-disabled.png, 57-workflows-page-empty.png, 58-workflows-definitions.png). Runs not driven.
  - Source: apps/web/src/components/settings/LabsSettingsPanel.tsx, docs/user/workflows.md.

## Connections

- **Environments** [core]: `/settings/connections`. Views "Map" and "List", "Add environment", "Link several…". Shows "This app", "This device", "This browser" and each machine with state "In use", "Standby" or "Offline", "Link", and a summary such as "1 machine, no links". An environment has a name (default: machine name) and icon, renamed from its row. "Update server" appears when a server is behind.
  - Driven: yes (17-connections.png).
  - Source: apps/web/src/components/settings/LinkedEnvironmentsSettings.tsx, apps/web/src/components/settings/EnvironmentsMap.tsx.

- **Sharing & access** [core]: Per machine: Version ("0.1.17 · <url>", "Up to date"); Network access ("Only this machine can connect. Restart with a non-loopback host for remote pairing."); "MCP URL" ("Give this URL to an agent running on this machine: <url>/mcp", Copy); "Preview tunnel", default on ("Lets other devices open this machine's local servers: …"); Permissions; "Authorized clients" ("<n> clients · <n> pairing links", "Use in another app (MCP)", "Revoke others", "Create link"). The relay options (hold webhooks while offline, publish agent activity, device approval, default off) appear when signed in to the app's Connect relay.
  - Driven: yes (18-access.png). Pairing links not opened (secret).
  - Source: apps/web/src/components/settings/useAccessEnvironment.ts, apps/web/src/components/settings/LinkAccessPicker.tsx.

- **Secrets** [niche]: Secret providers per environment (dialog to add a provider, secret source inputs that reference a provider instead of a literal). Shown only when an environment enables secret providers.
  - Driven: no (pane redirected to General here; 19-secrets.png).
  - Source: apps/web/src/components/settings/SecretsSettings.tsx, apps/web/src/components/settings/SecretProviderDialog.tsx.

## Maintenance and diagnostics

- **Provider update checks** [common]: Switch "Check provider versions", default on. "Check installed provider CLIs for newer available versions and fetch model catalog updates. When off, new models may not appear."
  - Driven: yes (67-maintenance.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Continue threads after restarts** [common]: Switch, default on, project-scoped. "Automatically resume interrupted threads after an update, crash, or machine restart on the selected environments." Stops after 3 consecutive crash recoveries. "All selected connected environments must support restart continuation."
  - Driven: yes (67-maintenance.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, docs/user/updating.md.

- **Background activity** [niche]: "Background activity profile": "Balanced" (default; "Pauses probes for idle clients, locked hosts, or low power mode."), "Performance" ("Allows scoped background probes while any subscribed client remains connected."), "Battery saver" ("Also pauses background probes when the host or client is on battery."), "Advanced". Advanced, one environment at a time, opens "Background Activity / Tune the shared power policy and the background intervals that feed it.": shared policy switches "Pause when host is locked", "Pause on host low power", "Pause on client low power", "Pause on battery"; steppers "Git fetch interval" (30 s), "Provider health interval" (300 s), host power monitor active and idle intervals. "Reset all" / "Done". A custom setup reads "Uses custom intervals. Shared policy: <profile>."
  - Driven: yes (options read; 68-maintenance-background-policy-details.png).
  - Source: apps/web/src/components/settings/BackgroundActivitySettings.tsx.

- **Keep awake while agents work** [common]: Switch, default on. "Stop the computer from going to sleep while agents are working, and let it sleep once they finish. Closing a laptop lid still puts it to sleep."
  - Driven: yes (67-maintenance.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Artifacts and logs retention** [niche]: "Delete old browser artifacts", Off or N days ("Delete saved browser captures after this many days. Older capture links will no longer open."). "Delete old rotated logs", Off or N days ("Delete inactive rotated log files after this many days. Current logs are kept."). Range 1 to 3650.
  - Driven: yes (67-maintenance.png).
  - Source: apps/web/src/components/settings/StorageSettings.tsx.

- **Cleanup now** [niche]: "Delete now" runs every enabled cleanup rule; disabled with "Turn on a cleanup rule to use this." "Last run" shows "<n> removed, <n> kept[, <n> failed]" and opens a report by Worktrees, Rotated logs and Browser artifacts, with "Last run <when>. <bytes> recovered." or "Cleanup hasn't run yet." The CLI `<cli> doctor` recommends database compaction at 1 GiB or more reclaimable.
  - Driven: yes (67-maintenance.png; button disabled, report not opened).
  - Source: apps/web/src/components/settings/StorageSettings.tsx, docs/user/diagnostics.md.

- **Diagnostics** [common]: "View diagnostics" opens `/settings/diagnostics` for one environment: resource monitor (current CPU, resident memory, process count, read and write throughput, CPU speed limit, sampled every second), per-group footprints (backend and agents, desktop, monitor overhead), host and collection health, a resource timeline (5m, 15m, 30m, 1h), a process table (process, category, CPU time, peak CPU, peak memory, read, write, samples, PID) with controls to signal or stop children, live server logs, recent failures, trace spans and "OpenTelemetry export" (OTLP HTTP endpoints, Test; applied after restart).
  - Driven: yes (24-diagnostics.png).
  - Source: apps/web/src/components/settings/DiagnosticsSettings.tsx, apps/web/src/components/settings/TelemetryExportSettings.tsx, docs/user/diagnostics.md.

## Labs

- **Labs warning gate** [common]: The first visit shows "Labs features are not stable / Everything in Labs is still being built. Features here can change, break, or go away in any update, and some act on your threads and machines. Turn on only what you want to try. You can turn any of them off here later." with "Go back" and "I understand". Acceptance is stored on the device.
  - Driven: yes (54-labs-warning.png).
  - Source: apps/web/src/components/settings/LabsSettingsPanel.tsx.

- **Labs toggles** [niche]: Under "Beta", all off by default: "Boring sidebar (group by project)" (with "Two-line folder rows"); "Thread groups"; "Group color background"; "Broadcast mode" ("Hide detected emails, IP addresses and API keys on screen. …"); "Thread pop-out windows" (desktop); "Guest links" (needs the Connect relay); "Workflows" (with "Skipped runs kept"); "Background compaction"; "MCP gateway" ("Agents reach HTTP MCP servers through <App>, which signs them in and keeps the sign-in out of the agent's config. …"); "Simlock device hosts" (alpha); "Fast worktree checkout"; "Agent feedback": "Off" (default), "When I ask", "Automatic". A failed save shows "Couldn't save. Try again."
  - Driven: yes (55-labs.png; Workflows turned on and back off).
  - Source: apps/web/src/components/settings/LabsSettingsPanel.tsx, docs/user/telemetry.md.

## About and updates

- **About** [common]: "Version 0.1.17 / Current version of the application." "Mobile app" (iPhone and iPad, Android links). "Welcome page / See your agents, import projects, and set up your phone." Open. Legal: "Privacy policy" View policy; "Open source licenses / Notices for dependencies, assets, and optional tools used by <App>." View licenses, opening `/settings/open-source-licenses`.
  - Driven: yes (22-about.png, 25-open-source-licenses.png).
  - Source: apps/web/src/components/settings/SettingsPanels.tsx.

- **Update track** [common]: Desktop only, in About: "Update track / Switches the hosted app release channel." Stable or Nightly. Switching asks "Switch to <track>?" with "Switches this app and every connected machine whose database the target release supports." Errors include "Could not find the latest <track> release in this environment's npm registry." and "Nightly builds are not available." under a managed policy. Desktop also shows "Check for Updates", "Download", "Install", "Up to Date".
  - Driven: no (desktop only; not shown in the web app).
  - Source: apps/web/src/components/settings/UpdateTrackSwitchDialog.tsx, apps/web/src/components/settings/SettingsPanels.tsx.

- **Update everything** [core]: A sidebar "Update" pill when anything is behind. Its dialog lists "This app", "Server", "Desktop app", "Machine" and "Providers", then updates all together: "Checking for updates…", "Nothing to update", "Up to date", "Skipped". After download a capsule shows "restarts in <n>s" with "Later", "Retry", "Dismiss" and "Restart to update". Running threads continue after the restart when "Continue threads after restarts" is on. Release notes panel: "What's changed", "View release on GitHub". Server rows offer "Copy update command" for machines it cannot update itself. CLI: `<cli> update`.
  - Driven: no (the build was up to date; no pill appeared).
  - Source: apps/web/src/components/sidebar/UpdateEverythingDialog.tsx, apps/web/src/components/sidebar/SidebarUpdateCapsule.tsx, apps/web/src/components/ServerUpdateAction.tsx, docs/user/updating.md.

- **Provider CLI updates** [common]: Provider update checks find newer CLIs. A sidebar provider pill offers "Update all" ("Dismiss until provider status changes"). With "Automatically update provider CLIs" on, a release is installed once it is a day old and no agent is working; a failure retries a day later.
  - Driven: no (no provider update pending).
  - Source: apps/web/src/components/ProviderUpdatesAction.tsx, docs/user/updating.md.

## Archive

- **Archived threads** [common]: Empty: "No archived threads / Threads you archive stay here and can be restored at any time." with hints "Archive a thread / From its menu in the sidebar." and "Settled threads / Cleared from Settled." With threads: "Search archived threads" ("No matching archived threads / Try another title, project, or environment."), each row with Unarchive and Delete.
  - Driven: yes (23-archived.png, empty state).
  - Source: apps/web/src/components/settings/ArchivedThreadsPanel.tsx.

## Data import and export

- **Import projects and their threads** [common]: Projects pane row "Import projects and their threads / <machine>" with Open, which goes to the welcome page import for that environment. "Bring in your projects": "Find my projects" scans local agent history ("Looking for projects in your …"), then "Import threads and start" ("Importing…"). Results report imported and skipped counts; "Scan limit reached. Some projects or conversations may be missing.", "Some history was not imported", "Could not import thread history.", "This connection cannot import projects or thread history."
  - Driven: no (row seen in 14-projects.png; import not run, to keep the shared data stable).
  - Source: apps/web/src/components/settings/ProjectsSettings.tsx, apps/web/src/components/onboarding/WelcomePage.tsx.

- **Theme export and import** [niche]: Themes export as files from the card menu ("Export theme file") and import from files, VS Code JSON or pasted JSON (see Add theme).
  - Driven: partly (import dialog driven; export not).
  - Source: apps/web/src/components/settings/ThemeSettings.tsx, apps/web/src/components/settings/ThemeImportDialog.tsx.

- **Browser cookie import** [niche]: Settings → Browser → Browser profiles → Add profile → "Import from" a browser. A one-time copy of cookies; Safari on macOS needs temporary Full Disk Access; partitioned cookies are skipped; a policy can disable it.
  - Driven: no (desktop only).
  - Source: docs/user/browser-import.md, apps/web/src/components/settings/BrowserImportWizard.tsx.

- **No export of threads or settings** [niche]: There is no whole-thread or settings export. The documented backup is to stop the server and copy `~/.<cli>/userdata`. Older-version databases are copied and migrated on first launch of a new major version.
  - Driven: no (documented behaviour).
  - Source: docs/user/thread-migration.md.

## Not covered

- Desktop-only settings: Update track, SnapShots, Quit shortcut, font smoothing, thread pop-out windows, browser recordings, browsing, cookie import, network access toggle, WSL and Tailscale options, the update capsule and restart countdown.
- Mobile app settings (crash reports, connection traces, notifications).
- Connect relay features: sign-in, public webhook URLs, holding webhooks while offline, guest links, publish agent activity, device approval.
- Actual scheduled and webhook-accepted runs, gate script execution, run history in threads, and workflow runs (not driven to avoid spending agent turns).
- Environment themes via `<cli> theme`, theme install from Open VSX, theme export, custom CSS rendering, background images.
- Secret providers, managed policy behaviour, OpenTelemetry export testing, database compaction.
- Provider instance details beyond the overview (custom models, usage hubs, text generators), Source control host sign-in flows, Linear and Jira connection.
- Keybinding recording edge cases (conflicts, chords, when-clause editing).
- Environment linking, pairing links and client revocation (pairing URLs and tokens are secrets).

## Completeness check

Items that the [completeness check](README.md#completeness) found in the source and the sections above leave out.

- **Correction cue** [niche] — Voice row "Correction cue": "The phrase you say to fix a mistake, like “scratch that”." Text input, placeholder "sorry", max 50 chars (`speechCorrectionWord`). — apps/web/src/components/settings/VoiceSettingsPanel.tsx
- **Translate to English** [niche] — Voice switch "Translate to English": "Speak any language and get English text." (`speechTranslateToEnglish`, shown for models that support it). — apps/web/src/components/settings/VoiceSettingsPanel.tsx
- **Transcription hardware** [niche] — Search entry "Transcription hardware and model unloading": acceleration choice (`speechAcceleration`) next to the unload timeout (the timeout is covered). — packages/contracts/src/settings.ts, apps/web/src/components/settings/settingsSearch.ts
- **Speech model comparison and catalog filters** [niche] — "Test model" benchmarks transcription ("Speed: not benchmarked", "Speed: update server for this benchmark"); the model catalog filters by language ("Browse models by language", "All languages") and "Downloaded only". — apps/web/src/components/settings/SpeechModelComparison.tsx, ModelCatalogToolbar.tsx
- **Cloud voice configuration** [niche] — Cloud transcription setup: model search ("No transcription model matches."), "Retry loading models", provider no longer listing a model. composer.md names the cloud vendors only. — apps/web/src/components/settings/CloudVoiceConfiguration.tsx
- **Remembered Codex MCP tool approvals** [niche] — Tools pane lists per-project remembered approvals for Codex MCP tools alongside failures (`codexMcpToolApprovals`). Settings (Tools). — apps/web/src/components/settings/ToolsSettingsPanel.tsx, packages/contracts/src/settings.ts
- **1Password secret provider and secret check** [niche] — The only built-in secret provider is 1Password; secret inputs can reference it and "Check that the secret resolves" ("Checking the secret", "Could not reach the server", "You cannot check secrets on this environment"); stored values show "Stored secret, enter a new value to replace". settings.md describes the Secrets pane only generically. — packages/secret-provider-onepassword, packages/secret-provider-definitions/src/registry.ts, apps/server/src/secrets/, apps/web/src/components/settings/SecretSourceInput.tsx, SecretInput.tsx
- **Device host editors** [niche] — "Add source" opens editors for SSH device hosts ("SSH target", "SSH options", "Identity file", "Hosts on the same machine are skipped."), Expo EAS hosts ("Expo access token", "Check account", "Expo project", "From the thread's project") and Simlock gateways ("Gateway URL", `AGENT_DEVICE_DAEMON_BASE_URL`, `AGENT_DEVICE_DAEMON_AUTH_TOKEN`). Keys `deviceHosts`, `easDeviceHosts`, `simlockDeviceHosts`. Settings (Devices). — apps/web/src/components/settings/DeviceHostEditor.tsx, EasDeviceHostEditor.tsx, SimlockDeviceHostEditor.tsx, apps/server/src/device/
- **SnapShot setup and sounds** [niche] — Setup dialog with a permission checklist (Allow / Allowed / Continue), on Linux a GNOME Shell extension install ("Install the extension", "Extension installed", "Save your work, then sign out and back in."), shortcut recorder ("Press your shortcut. Esc cancels.", "Add a letter, number, or function key to your shortcut."), "Shortcut permissions", sound choices (e.g. "Whoosh (Default)"). Capture errors: "The captured window is too large to attach.", "Snapshot taken, but no project is available". — apps/web/src/components/settings/SnapShotSetupDialog.tsx, SnapShotSettings.tsx, useSnapShotShortcutRecorder.tsx, apps/web/src/components/permissions/PermissionChecklist.tsx, apps/web/src/components/desktop/SnapShotCoordinator.tsx
- **Font family picker** [niche] — "Search fonts…", "No fonts found.", and the guard "Code and terminal need a fixed-width font, so the current font was kept." Prompt/terminal font previews. — apps/web/src/components/settings/FontFamilyPicker.tsx, SettingsFontPreviews.tsx
- **Copy version (About)** [niche] — The About title copies the version ("Copy version", "Could not copy version"). — apps/web/src/components/settings/AboutVersionTitle.tsx
- **Environment icon/rename guards** [niche] — "Connect to this environment to change its icon.", "Update <App> on this environment to rename it.", "Your session on this environment cannot change its settings." — apps/web/src/components/settings/EnvironmentIconPicker.tsx, RenameEnvironmentDialog.tsx
- **Read-aloud key and model selection** [niche] — "Replies you play are sent to …", "Checking for an API key…", "Using your file at …", "Use model", "On an environment". settings.md covers only the provider select. — apps/web/src/components/settings/ReadAloudSettingsSection.tsx, ReadAloudKeyDialog.tsx

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Readable syntax colours** [niche] — Code syntax colours are adjusted to stay readable against the active theme. (from the 2026-12-17 map; apps/web/src/lib/readableSyntaxTheme.ts)

Checked: docs/reference/navigation.md, docs/reference/composer.md, docs/reference/transcript.md, docs/reference/panels.md
- **1Password reference details** [common] — Secret settings (provider API keys and env, cloud speech key) accept references like `op://vault/item/field`. They are read with `op read`, or batched with `op inject` for one unlock, cached for the server's life and refreshed on demand. "Check" reads one reference fresh, never returns the value, and rebuilds providers that use it. (from the 2026-12-17 map; packages/secret-provider-core/src/server/SecretResolver.ts, packages/secret-provider-onepassword/src/server/driver.ts, apps/server/src/secrets/SecretCheck.ts)
- **Read-aloud providers** [niche] — Read aloud can use the system voice, ElevenLabs, Grok, OpenRouter, or local Kokoro or Qwen3, with word highlighting while it reads. (from the 2026-12-17 map; docs/user/composer.md)
- **Published config schema** [niche] — The JSON schema for `<cli>.json` is published on the product site at `/schema/<cli>.json`. (from the 2026-12-17 map; apps/marketing schema route)
