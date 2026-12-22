# Composer

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/composer/

Scope: the composer at the bottom of every thread, and the new-thread hero that wraps it on an unsent draft. Copy is quoted exactly as rendered in English. `mod` means Cmd on macOS and Ctrl elsewhere. `<app>` stands for the product name where the UI prints it. Paths are relative to the repository root. All "Driven" checks ran in a browser at 1280x577 against a local server on macOS, with Codex and Claude providers signed in.

## New-thread hero and project chooser

- **New thread entry** [core] — The sidebar pen button, `mod+n` and `mod+shift+o` (`chat.new`) start a thread. With more than one project, New thread first opens a command-palette project picker titled "Projects". Each row shows the project name and "Current · Local · <path>" for the current one. A final row "No project" carries the hint `⌥⌘N`. The footer reads "↑↓ Navigate", "Enter Select", "Backspace Back", "Esc Back". Shift-click on New thread skips the picker and uses the current project. `mod+shift+n` (`chat.newLocal`) starts in the current project with the local checkout. A new thread opens an unsent draft at `/draft/<uuid>`; it becomes a server thread only on first send. If the current route already holds a draft for that project, it is reused, not duplicated. New threads inherit the current composer's provider, model, options, runtime mode and interaction mode when the source thread has not started or its selection was explicit.
  Driven: yes (01-new-thread-hero.png, 02-new-thread-project-picker.png)
  Source: apps/web/src/hooks/useHandleNewThread.ts, apps/web/src/components/Sidebar.tsx, packages/shared/src/keybindings.ts, docs/user/thread-sidebar.md

- **Draft hero headline** [core] — An unsent draft centres the composer on an empty page with a headline above it. With a project: "What should we build in {project}?" where {project} is a button that opens the project combobox. Without a project name resolved: "What should we build?". On a no-project (scratch) draft: "What should we work on?". Below the headline, a muted link "or start without a project" (tooltip shows the `mod+alt+n` shortcut). When the draft belongs to a thread group: "In group {name}". When no project can be chosen yet the line reads "{picker} to start" or "Add a project to start". On send, the hero collapses and the composer slides to the bottom with easing cubic-bezier(0.4, 0, 0.2, 1); on phones (max-width 639 px) it uses a view transition, skipped under reduced motion.
  Driven: yes (03-draft-hero.png, 27-start-without-project.png)
  Source: apps/web/src/components/chat/DraftHeroHeadline.tsx, apps/web/src/components/chat/DraftHeroProjectHeading.tsx, apps/web/src/components/chat/draftHeroTransition.ts, apps/web/src/routes/_chat.draft.$draftId.tsx

- **Hero project combobox** [core] — Clicking the project name in the headline opens a searchable popover. Input placeholder "Search projects...". Rows show project favicon, name and a pin toggle; pinned projects sort first. Empty result: "No matching projects.". The last row "Add project" opens the Add project palette. Choosing another project moves the current draft (same draft id, text, attachments kept) to that project and resets workspace defaults to the new project's.
  Driven: yes (28-hero-project-combobox.png, 31-draft-in-new-project.png)
  Source: apps/web/src/components/chat/DraftHeroProjectHeading.tsx, apps/web/src/lib/moveDraftToProject.ts, apps/web/src/hooks/useHandleNewThread.ts

- **Add project from the hero** [common] — "Add project" opens a palette with sources: "New project — Start a new Git repository from a name", "Local folder — Browse a folder on disk", "Git URL — Clone from a remote URL", "GitHub repository — Clone GitHub owner/repo". The Local folder step is a path input prefilled with "~/" and directory completion. The action button reads "Add" with an Enter hint when the folder exists and "Create & Add" when it does not. After adding, the open draft moves into the new project.
  Driven: yes (29-add-project-palette.png, 30-add-local-folder.png, 31-draft-in-new-project.png)
  Source: apps/web/src/components/chat/DraftHeroProjectHeading.tsx, apps/web/src/components/CommandPalette.tsx

- **Start without a project** [common] — "or start without a project", the "No project" palette row and `mod+alt+n` (`chat.newWithoutProject`) open a scratch draft. The headline becomes "What should we work on?", the breadcrumb reads "No project / New thread", the project chip reads "No project", and the workspace and branch controls disappear. Existing draft text carries over. On first send the server creates a scratch folder under the data directory (`scratch/<date>-<slug>-<id>`) and the thread can later be turned into a project. Failure toast: "Could not start without a project" with "An error occurred.".
  Driven: yes (27-start-without-project.png)
  Source: apps/web/src/hooks/useScratchProject.ts, apps/web/src/components/chat/DraftHeroHeadline.tsx, docs/user/thread-sidebar.md

- **No-projects hero** [common] — With no projects at all, the page shows "Add a project to start your first thread." or, when scratch threads are allowed, "Add a project, or start without one." with buttons "Add project" and "Start without a project". With projects but no thread selected (side routes) it shows "No active thread", "Pick a thread to continue", "Select an existing thread or create a new one to get started.". The composer placeholder when no project is chosen is "Choose a project above to start a thread".
  Driven: no (the shared instance always had projects)
  Source: apps/web/src/components/NoProjectsHero.tsx, apps/web/src/components/NoActiveThreadState.tsx, apps/web/src/routes/_chat.index.tsx

- **Index route opens a draft** [common] — Visiting `/` waits up to 5 s for the primary environment, then opens the last-used project's draft (`<app>:last-used-project:v1` in localStorage). If it never connects it shows the no-thread state.
  Driven: yes (00-home.png)
  Source: apps/web/src/routes/_chat.index.tsx, apps/web/src/hooks/useHandleNewThread.ts

- **Triage hero** [niche] — Drafts created from a problem report show the headline "What went wrong?" instead of the build prompt.
  Driven: no (needs the triage entry point)
  Source: apps/web/src/components/chat/TriageDraftHero.tsx

- **Multi-model draft (fan-out)** [common] — On a new thread, Shift-click in the model picker toggles several models. The model button then reads "{a, b}, {n} more" with up to 3 provider icons and "+N"; the picker title reads "Choose models". The workspace control adds "Each model starts in its own worktree.". Sending starts one background thread per model, each in its own worktree. It needs a Git project: otherwise "Choose models and a base branch" / "Multiple models need a new thread in a Git project. Each gets its own worktree.". Success toast "Started {n} thread(s) in background". Failed models stay selected and the prompt returns to the composer, or via a "Restore prompt" toast if the user navigated away.
  Driven: no (would start several paid agent runs)
  Source: apps/web/src/components/chat/useMultipleModelSend.ts, apps/web/src/components/chat/chatViewSend.ts, apps/web/src/components/chat/ModelPickerContent.tsx, docs/user/thread-sidebar.md

## Drafts and persistence

- **Per-thread and per-project drafts** [core] — Every thread and every unsent draft has its own composer state: prompt text, images, files, terminal contexts, preview annotations, review comments, thread and environment mention contexts, reply target, model selection per provider, active provider, explicit-selection flag, runtime mode and interaction mode. An unsent draft session also stores project, environment, logical project key, branch, worktree path, workspace mode (local or worktree), start-from-origin, explicit-workspace flag, pull request checkout, worktree repositories, thread group and creation time. Each logical project has at most one ordinary draft; drafts for a thread group are separate and never replace it. Switching threads and coming back restores the text and cursor.
  Driven: yes (31-draft-in-new-project.png, 52-sidebar-unsent-draft.png)
  Source: apps/web/src/composerDraftStore.ts, apps/web/src/hooks/useHandleNewThread.ts

- **Draft persistence** [core] — Drafts persist in localStorage under `<app>:composer-drafts:v1` (schema version 9, migrated forward). Writes are debounced 300 ms and flushed on `beforeunload`. Other tabs merge only the keys that changed, so two tabs do not clobber each other. Image bytes may not fit; such images are recorded as non-persisted and the strip warns "Draft attachment could not be saved locally and may be lost on navigation.". Sticky model selection and options also persist so the next new draft starts with the last choice.
  Driven: partly (draft survived navigation and reload; cross-tab merge not driven)
  Source: apps/web/src/composerDraftStore.ts, apps/web/src/components/chat/ComposerAttachmentStrip.tsx

- **Unsent draft in sidebar** [core] — A draft with user content appears at the top of the sidebar as a card with a pen icon, project label ("No project" for scratch) and the first line of the prompt. Its accessible name is "{text}, Unsent draft, {project}". Hovering shows an × "Discard draft". Discarding removes it at once and offers undo for 5 s (an undo arrow appears in the sidebar footer). Undo fails with "Failed to restore draft" / "The draft has new content." if the slot was reused. A draft stays listed while it has an open terminal even when empty.
  Driven: yes (52-sidebar-unsent-draft.png, 53-discard-draft-undo.png)
  Source: apps/web/src/components/sidebar/SidebarDraftBlock.tsx, apps/web/src/lib/discardComposerDraft.ts, apps/web/src/components/threadActionMenu.logic.ts

- **Send keeps draft until accepted** [core] — On send the composer clears optimistically. If dispatch fails the prompt and attachments are restored and an error toast appears ("Message not sent" with the reason). A disconnected environment shows "Not connected: message not sent".
  Driven: no (no failure induced)
  Source: apps/web/src/components/chat/useComposerSend.ts, apps/web/src/components/chat/chatViewSend.ts

## Prompt editor

- **Editor and placeholder** [core] — A rich-text editor (contenteditable) grows with content up to a max height, then scrolls. Idle placeholder: "Ask anything. @ files, $ skills, / commands". While a pending approval waits: "Send feedback to decline this request" or "Send a message to decline and redirect the agent". While a pending question waits: "Choose an option above", "Type your answer", or "Type your own answer, or leave this blank to use the selected option". With no provider enabled: "Enable a provider in Settings to send a message". The composer font family and prompt font size follow Settings.
  Driven: yes (03-draft-hero.png)
  Source: apps/web/src/components/chat/ChatComposer.tsx, apps/web/src/components/ComposerPromptEditorTiptap.tsx, packages/contracts/src/settings.ts

- **Send shortcut** [core] — Settings → Chat → Composer → "Send shortcut — Choose when Enter sends a prompt or inserts a new line". Options: "Enter" (default; Shift+Enter is a newline), "⌘ + Enter for multiline prompts" (Enter sends single-line prompts, mod+Enter sends once the prompt has a newline), "⌘ + Enter always". IME composition and keyCode 229 never send. On touch keyboards Enter inserts a newline.
  Driven: yes (44-settings-chat.png, 45-send-shortcut-options.png)
  Source: apps/web/src/composer-logic.ts, packages/contracts/src/settings.ts, apps/web/src/components/settings/SettingsPanels.tsx

- **Live Markdown (rich text composer)** [common] — On by default ("Rich text composer — Show formatted Markdown as you type."). Typing `- `, `1. `, `- [ ] `, `> `, `# ` (to six levels), `---` or ` ``` ` then Enter converts the line. `**bold**`, `*italic*` and ``code`` render inline. Shift+Enter in a list continues it; on an empty item it exits the list. Tab and Shift+Tab indent and outdent list items. In a code block Enter keeps indentation; a closing fence plus Enter, or two blank lines, exits. The sent message is Markdown text. When off, the editor is plain text.
  Driven: yes (48-rich-text-markdown.png)
  Source: apps/web/src/components/ComposerPromptEditorTiptap.tsx, docs/user/composer.md

- **Code block language picker** [niche] — A code block shows a language button "Plain text" by default (aria "Code language: {lang}"). It opens a search "Search languages" with empty state "No matching languages.". The choice writes the fence info string.
  Driven: yes (48-rich-text-markdown.png)
  Source: apps/web/src/components/chat/ComposerCodeBlockLanguagePicker.tsx

- **Message length limit** [core] — A message is at most 120,000 characters. Over the limit, send is blocked with "Prompt is {excess} character(s) over the {limit}-character limit. Shorten or split it before sending.".
  Driven: no (copy and limit from code)
  Source: packages/contracts/src/chatAttachment.ts, apps/web/src/components/chat/composerSubmission.ts

- **Type and paste to focus** [common] — With no editable element focused and no dialog, menu or palette open, a printable keypress or a paste goes into the composer. Terminal, preview, side-chat panes and the open model picker keep their own input.
  Driven: no (described from code)
  Source: apps/web/src/components/chat/composerFocusRedirect.ts, apps/web/src/components/chat/usePasteToFocusComposer.ts

- **Typing guard for approvals** [niche] — If an approval or question arrives while the composer is focused and the user typed within the last 1,500 ms, its buttons are held inert until the user idles, blurs or sends, so a keystroke cannot answer it by accident.
  Driven: no (needs a provider approval mid-typing)
  Source: apps/web/src/components/chat/composerTypingGuard.ts

- **Reply to a response** [common] — Each assistant message has a reply button ("Reply to this response"). It shows a strip above the composer: "Replying to {excerpt}" with an × "Cancel reply". The sent message carries the reply reference and the timeline links it.
  Driven: yes (54-reply-to-response.png)
  Source: apps/web/src/components/chat/ChatComposer.tsx, apps/web/src/composerDraftStore.ts

- **Cite assistant text** [common] — Selecting text in an assistant message offers Cite, which inserts the selection as a quoted context into the composer.
  Driven: no (described from docs)
  Source: docs/user/composer.md, apps/web/src/components/chat/MessagesTimeline.tsx

- **Responsive footer** [common] — Below the text sits a footer: attach button (left), then model, mic and send (right); on a draft, a second row below the card holds workspace, branch and permissions controls. Under 620 px width (780 px with wide actions) the footer switches to a compact layout; controls that do not fit fold into an ellipsis menu "More composer controls" that holds the permissions section. The resting composer shows at most 3 image thumbnails plus "+N".
  Driven: partly (desktop width only, 03-draft-hero.png)
  Source: apps/web/src/components/composerFooterLayout.ts, apps/web/src/components/chat/CompactComposerControlsMenu.tsx, apps/web/src/components/chat/useRestingComposerControlsLayout.ts

## Trigger menus: mentions, pull requests, commands, skills

- **Trigger detection** [core] — A menu opens for the token under the cursor. `@` searches paths and mentions. `#` searches pull requests, also directly after an opening bracket, a digit or a word. `/` opens commands only at token start and not for a path with a second slash. `$` and any currency symbol open skills, except amounts like `$5`, `$10k`, `$5-10`, `$20/month`. `:` at token start opens the skill expander. `@file:12-14` line references are not searched. Full-width punctuation counts as a boundary. Arrow keys move, Enter or Tab inserts, Escape closes.
  Driven: yes (04-slash-menu.png, 05-at-mention-menu.png, 07-dollar-skill-menu.png, 08-hash-pr-menu.png, 09-colon-skill-expander.png)
  Source: packages/shared/src/composerTrigger.ts, apps/web/src/components/chat/useComposerMenuItems.ts

- **@ file and folder search** [core] — `@` alone lists workspace files. Typing filters by fuzzy path. Group label "Files and folders". Loading: "Searching workspace files...". Empty: "No matching files or folders.". Choosing inserts an inline chip with a file or folder icon; clicking the chip opens "Preview {name}". The sent text carries the path.
  Driven: yes (05-at-mention-menu.png, 06-at-file-search.png, 12-file-chip-inserted.png)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts, apps/web/src/components/chat/ComposerCommandMenu.tsx, packages/shared/src/composerInlineTokens.ts

- **@ thread mentions** [common] — `@` matches threads (ranked by recency, including threads on linked machines) with a "Thread" label. Choosing one attaches that thread as context; the agent receives its summary. Threads can also be dragged from the sidebar onto the composer. Prompt recall restores thread mentions.
  Driven: yes (06-at-file-search.png)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts, apps/web/src/lib/composerContextRecords.ts, docs/user/composer.md

- **@ project mentions** [common] — `@` matches projects; rows show a folder icon, name and full path. Choosing adds that project as context.
  Driven: yes (10-at-project-mention.png)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts

- **@ model mentions** [common] — `@` matches models, shown as "{model} {provider}" (e.g. "GPT-6.3-Astra Codex"); typed form `@opus:opencode`. Choosing switches the model for this message.
  Driven: yes (11-at-model-mention.png)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts, docs/user/composer.md

- **@ machine mentions** [niche] — When linked environments exist, `@` also lists machines (not inside question answers); choosing one routes or references that environment.
  Driven: no (single machine)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts

- **# pull requests** [common] — `#` lists the project's pull requests (fetch limit 99, show 12, 180 ms debounce). Group label "Pull requests". Loading: "Finding pull request...". Empty and error states: "Pull requests are not available for this project.", "Pull requests could not be read for this project.", "No pull request matches {query}.", "No pull requests found in this repository.". Choosing inserts a PR chip and adds it as context; on a new draft it can set the worktree to check out that PR.
  Driven: yes (08-hash-pr-menu.png, 59-hash-pr-number.png; repo had no remote)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts, apps/web/src/components/chat/ComposerCommandMenu.tsx

- **/ command menu** [core] — Group label "Commands". Built-ins: "/model — Switch response model for this thread"; on a started thread also "/side — Ask a side question in a new side chat", "/btw — Same as /side", "/fork — Fork from the last response", "/clear — Start a fresh session; earlier messages stay visible". Provider commands follow with their own description or "Run provider command" (Codex showed /goal, /feedback "Send this thread and Codex logs to OpenAI", /usage-limits "Show this provider's usage limits", /compact "Summarize the conversation and reduce context usage"). Provider fork is hidden; provider clear is hidden when the built-in fresh session exists; compact shows only when available. Skills appear as `/skill:name` unless "Show skills in slash menu" is off. Empty: "No matching command.". Provider commands must start the message; `/model` works on any line.
  Driven: yes (04-slash-menu.png, 41-slash-menu-started-thread.png)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts, apps/web/src/composer-logic.ts, docs/user/composer.md

- **$ skills** [common] — `$` lists skills with a scope badge: "App Skill", "Repo Skill", "Project Skill", "Personal Skill", "System Skill", "Provider Skill". Group label "Skills". Loading: "Searching workspace skills...". Empty: "No skills found. Try / to browse provider commands.". Choosing inserts a coloured skill chip with a cube icon (aria "Skill {name}").
  Driven: yes (07-dollar-skill-menu.png, 58-skill-chip-inserted.png)
  Source: apps/web/src/components/chat/useComposerMenuItems.ts, apps/web/src/components/chat/ComposerCommandMenu.tsx

- **: skill expander** [niche] — `:` at token start lists the same skills; choosing pastes the skill's instructions (without YAML front matter) into the prompt as editable text instead of a chip.
  Driven: yes (09-colon-skill-expander.png)
  Source: packages/shared/src/composerTrigger.ts, docs/user/composer.md

- **/model** [common] — Running `/model` opens the model picker anchored to the composer instead of sending.
  Driven: yes (43-slash-model.png)
  Source: apps/web/src/composer-logic.ts, apps/web/src/components/chat/ChatComposer.tsx

- **/usage-limits** [niche] — Opens a panel above the composer: "Usage limits {provider} · {plan}" with rows "Session" and "Weekly", each "{n}% left", a bar and "resets in {duration}"; optional "{n} reset credit banked · next expires in {duration}" with "Use reset"; × closes.
  Driven: yes (60-usage-limits-panel.png)
  Source: apps/web/src/components/chat/ComposerUsageLimits.tsx, apps/web/src/components/chat/ComposerPrimaryActions.tsx

- **/goal** [niche] — For Codex, Claude and OpenCode 2.2.5+: `/goal <text>` sets a standing goal, `/goal clear` removes it, `/goal pause` and `/goal resume` toggle it. Unlike other slash commands it does not wait for the running turn.
  Driven: no (listed in menu only, 04-slash-menu.png)
  Source: docs/user/composer.md, apps/web/src/composer-logic.ts

- **/side and /btw** [common] — `/side [prompt]` or `/btw [prompt]` opens a side chat pane forked from this thread and sends the prompt there. Errors: "Could not start a side chat.", "The side chat was created, but it did not reach this client.", "The side chat is no longer available.", "Could not send the side chat message.", toast "Side chat not started".
  Driven: no (menu entries seen in 41-slash-menu-started-thread.png)
  Source: apps/web/src/components/chat/useSideChat.ts, packages/shared/src/composerTrigger.ts

- **/fork** [common] — Forks a new thread from the last response and opens it.
  Driven: no (menu entry only)
  Source: apps/web/src/composer-logic.ts, docs/user/composer.md

- **/clear (fresh session)** [common] — `/clear` as the whole message arms a fresh session instead of sending. A banner shows "Your next message starts a fresh session" / "The agent won't see earlier messages in this thread." with an info icon and × "Keep the current session". The next message starts a new provider session; the timeline shows a "New session" divider. Prompt suggestions are hidden while armed.
  Driven: yes (42-clear-fresh-session-armed.png)
  Source: apps/web/src/components/chat/ComposerFreshSession.tsx, packages/shared/src/composerTrigger.ts, docs/user/composer.md

## Attachments and context

- **Attach button** [core] — The paperclip "Attach files" opens the native file chooser on web. On desktop it is a menu "Attach files or a folder" with "Files…" and "Folder…"; a folder adds its path as a mention, not its contents. Files can also be pasted or dropped anywhere on the thread.
  Driven: yes (20-attach-menu.png, web only)
  Source: apps/web/src/components/chat/ComposerAttachmentStrip.tsx, apps/web/src/components/chat/useComposerAttachmentIntake.ts

- **Attachment limits** [core] — Up to 100 files per message ("You can attach up to 100 files per message or question response."). Images: 10 MiB each, 80 MiB total. Other files: 50 MiB each, 2 GiB to a local or Tailscale server. Supported images: GIF, HEIC, HEIF, JPEG, PNG, WebP ("Attach GIF, HEIC, HEIF, JPEG, PNG, or WebP images."); HEIC/HEIF convert to JPEG (decode max 64 MP). Empty files are refused.
  Driven: no (limits from code)
  Source: packages/contracts/src/chatAttachment.ts, apps/web/src/components/chat/useComposerAttachmentIntake.ts, docs/user/composer.md

- **Image resize and compression** [common] — Images scale so the longest edge is at most 2000 px, re-encoding at quality 0.92, 0.85, 0.78, 0.68, then scaling by 0.75 and 0.55 until under the limit; sources over 50 MiB are not compressed. Setting "Resize image attachments — Scale attached images to at most 2000px on the longest edge. Turn off to keep original dimensions up to 10 MB; some providers reject oversized images in long threads. Saved on this device." (on).
  Driven: yes (setting seen in 44-settings-chat.png)
  Source: apps/web/src/lib/imageCompression.ts, apps/web/src/components/settings/SettingsPanels.tsx

- **Image shelf** [core] — Pasted or attached images show as thumbnails above the text with an × each ("Preview {name}", "Remove {name}"). Uploads start at once; a spinner shows "Preparing"; failures show "Retry upload for {name}". Removing an image that the text references asks for confirmation.
  Driven: yes (49-image-pasted-thumbnail.png)
  Source: apps/web/src/components/chat/ComposerAttachmentStrip.tsx, apps/web/src/lib/attachmentUploadQueue.ts

- **File chips** [common] — Non-image files show as inline chips with a document icon (aria "File attachment, {name}, {size}").
  Driven: yes (50-large-paste-attached.png)
  Source: apps/web/src/components/chat/ComposerAttachmentStrip.tsx

- **Large paste to file** [common] — A paste of 32 KiB or more becomes a text-file attachment `pasted-text.txt`. Toast: "Large paste attached as pasted-text.txt" / "{size} · Use ⌘⇧V to keep a large paste inline." (Ctrl+Shift+V elsewhere). mod+shift+V pastes inline. A paste too large even as a file: "Pasted text is too large for this message".
  Driven: yes (50-large-paste-attached.png)
  Source: packages/client-runtime/src/textPaste.ts, apps/web/src/components/chat/useComposerAttachmentIntake.ts

- **Send waits for uploads** [core] — Sending with unfinished uploads holds the message: banner "Sending once image is ready" or "Sending once {n} images are ready", then "Sending message", with "Edit or press Esc to cancel" and "Cancel". Failed uploads block: "Retry or remove failed uploads before sending.". Attachments that expired show "Attach again" or "Remove to send".
  Driven: no (uploads finished instantly on localhost)
  Source: apps/web/src/components/chat/ComposerHeldSendBanner.tsx, apps/web/src/components/chat/useComposerSend.ts

- **Drop overlay** [common] — Dragging files over the thread shows a full-panel drop target; dropping attaches. Dragging a sidebar thread adds it as a thread mention.
  Driven: no (drag and drop not simulated)
  Source: apps/web/src/components/chat/workspaceFileDrop.ts, apps/web/src/components/ChatView.tsx

- **Other context chips** [niche] — Terminal selections, preview annotations and diff review comments sent to the composer appear as chips above the text and travel with the message. Setting `persistComposerContextStrip` (off) keeps the strip after send.
  Driven: no (needs terminal, preview and review flows)
  Source: apps/web/src/lib/composerContextRecords.ts, apps/web/src/lib/terminalContext.ts, packages/contracts/src/settings.ts

- **Pasted secrets** [niche] — When the server supports pasted secret files and the user may store them, pasting a recognised API key (OpenRouter, Anthropic, Claude Code OAuth, OpenAI, GitHub `ghp_`/`github_pat_`, Google `AIza`, Groq `gsk_`, xAI `xai-`, Hugging Face `hf_`, Perplexity `pplx-`, Replicate `r8_`, Stripe, npm `npm_`, Linear `lin_api_`, SendGrid and others) replaces it with a chip. Each chip has a key-name field (`^[A-Za-z_][A-Za-z0-9_]{0,63}$`), "Secure key" / "Secure all (n)", Rename, Remove and "Paste as is" (confirm: "The full key will appear in your draft and chat history if you send it."). Duplicate names show "Duplicate key name" with "Replace existing". Send is blocked with "Secure or remove pending keys before sending." or "Resolve duplicate key names before sending.". A pending agent secret request can be filled the same way.
  Driven: no (this server does not enable pasted secret files; the key stayed inline, 51-pasted-secret-chips.png)
  Source: packages/client-runtime/src/secretRequest.ts, apps/web/src/components/chat/PastedSecretChips.tsx, apps/web/src/components/chat/ChatComposer.tsx

## Model, provider and traits

- **Model button** [core] — The footer button shows the provider icon, a short model name and the effort ("6.3 Astra Low"); aria "{model}, {effort} · {speed}". `mod+shift+m` toggles the picker. If no picker is possible: "Model picker is disabled".
  Driven: yes (03-draft-hero.png)
  Source: apps/web/src/components/chat/ProviderModelPicker.tsx, apps/web/src/components/chat/ComposerControlsBar.tsx

- **Model picker** [core] — A popover with three columns. Left rail: Favorites (star), one icon per provider, and "Add provider" (+). Middle: "Search models..." and the provider's models; the selected one has a check; legacy models hide behind "Show more" / "Show less"; new models carry a "New" badge; hovering shows a star "Add to favorites" / "Remove from favorites". Right: the trait column for the highlighted model. Footer: a speed segmented control and the permissions button. Empty states: "No favorites yet", "No models found", "Searching project models...". Unready providers show "Set up {provider}" and tooltips "{label}: Disabled in settings.", "Unavailable.", "Limited.", "Not ready.". "Provider settings" links to Settings → Providers. Keyboard: Left or Shift+Tab to the rail, Right to search or traits, mod+shift+Up/Down switch providers, mod+1..9 jump to provider N on desktop.
  Driven: yes (13-model-picker.png, 14-model-picker-claude.png, 55-effort-picker-shortcut.png)
  Source: apps/web/src/components/chat/ModelPickerContent.tsx, apps/web/src/components/chat/ModelPickerSidebar.tsx, apps/web/src/components/chat/ModelListRow.tsx

- **Provider lock and handoff** [common] — A started thread is tied to its provider. If the provider supports handoff, other providers' models stay selectable and switching hands the conversation over. If not, the rail is locked and other providers show "{provider} is unavailable in this thread. Start a new thread to switch providers.".
  Driven: yes (57-model-picker-provider-locked.png; Claude models stayed selectable in a started Codex thread)
  Source: apps/web/src/components/ChatView.tsx, apps/web/src/components/chat/ModelPickerContent.tsx

- **Effort / reasoning** [core] — The trait column is titled per provider ("Reasoning", "Effort" or "Agent") with the model's short name. Codex showed Low (Default), Medium, High, Extra High, Max, Ultra, Persistent; Claude offers levels such as Low, High (default), Max, Ultrathink. `mod+shift+e` opens the picker on effort; ctrl+shift+, and ctrl+shift+. step down and up. Models without levels show "No effort levels". On Claude, typing "ultrathink" in the prompt forces the top level, adds a rainbow frame, sends "Ultrathink:" as a prefix line, and locks the control with "Your prompt contains "ultrathink" in the text. Remove it to change this option.".
  Driven: yes (13-model-picker.png, 55-effort-picker-shortcut.png)
  Source: apps/web/src/components/chat/TraitsPicker.tsx, apps/web/src/components/chat/ComposerModelEffort.tsx, apps/server/src/provider/ClaudeModelCatalog.ts

- **Speed (fast mode)** [common] — Footer segmented control "Standard" / "Fast" (labels vary: Fast/Standard/Normal). Fast shows "Fast mode on" or "Ultrafast mode on" in the button tooltip.
  Driven: yes (13-model-picker.png)
  Source: apps/web/src/components/chat/TraitsSpeed.tsx

- **Provider sub-options** [niche] — Models may expose extra select or boolean traits as submenus with Default/On/Off; Codex showed "Cyber Access" with "Standard Default".
  Driven: yes (15-model-picker-cyber-access.png)
  Source: apps/web/src/components/chat/TraitsPicker.tsx

- **Remembered defaults** [common] — The last provider, model and options become sticky for new drafts. Settings → Threads → New threads → "Model — Default model for new threads, selected automatically. Projects can override it.", plus "Fallback model" (None). Projects can override the model. Custom models are added in Settings → Providers → Models.
  Driven: yes (46-settings-threads.png)
  Source: apps/web/src/composerDraftStore.ts, apps/web/src/providerInstances.ts, docs/user/composer.md

- **Usage-limit switch** [niche] — When a provider is out of usage the composer shows "{provider} is out of usage · resets {time}" with "Use {model}" to switch to a fallback, "Using {model}" once switched, and "Manage usage". A banner offers "Resume at reset", "Resume now", "Snooze until reset", "Cancel auto-resume".
  Driven: no (no exhausted provider)
  Source: apps/web/src/components/chat/ComposerUsageLimits.tsx, apps/web/src/components/chat/UsageLimitRecoveryBanner.tsx

## Permissions, workspace and host

- **Permissions (runtime mode)** [core] — A button "Permissions: {mode}" in the draft footer row and inside the model picker opens a popover titled "Permissions" with four icon segments: "Supervised — Ask before commands and file changes.", "Auto-accept edits — Auto-approve edits, ask before other actions.", "Auto — Supported providers approve routine actions; others still ask.", "Full access — Allow commands and edits without prompts.". Default Full access (Settings → Threads → New threads → Permissions). `mod+shift+a` opens it. A managed policy can cap it: "{org} limits threads to {mode}.".
  Driven: yes (16-model-picker-permissions.png, 56-permissions-picker-shortcut.png)
  Source: apps/web/src/components/chat/runtimeModeConfig.ts, apps/web/src/components/chat/ComposerFooterControls.tsx, docs/user/permission-modes.md

- **Workspace mode** [core] — On a draft in a Git project, the "Workspace" control offers "Current checkout" and "New worktree". Default from Settings → Threads → Workspace ("Projects and their <cli>.json can override it."). `mod+shift+x` toggles; `mod+shift+l` reuses the previous worktree. Hidden after the thread starts and for scratch drafts.
  Driven: yes (17-workspace-mode-picker.png, 19-new-worktree-mode.png, 21-workspace-picker-worktree.png)
  Source: apps/web/src/components/BranchToolbarEnvModeSelector.tsx, packages/shared/src/projectSettings.ts

- **Branch / base ref** [core] — In current-checkout mode the branch control shows the current branch and switches it. In New worktree mode it reads "From {branch} (remote)" and picks the base. Search placeholder "Search refs...", the current branch marked "current". `mod+shift+g` opens it. Sending in New worktree mode without a base: "Select a base branch before sending in New worktree mode.". While the worktree is created the send status is "Preparing worktree".
  Driven: yes (18-branch-picker.png, 19b-worktree-state.png)
  Source: apps/web/src/components/BranchToolbar.tsx, apps/web/src/components/chat/useComposerSend.ts

- **Host (run on)** [niche] — With several machines, a "Run on" control picks the environment, with "Auto balance" and "Add to another machine". `mod+shift+h` opens it.
  Driven: no (single machine)
  Source: apps/web/src/components/BranchToolbarEnvironmentSelector.tsx, packages/shared/src/keybindings.ts

## Send, stop, steer and queue

- **Send button** [core] — A round button at the right of the footer. Idle: grey up arrow, blue when there is content; aria "Submit message". Running with an empty composer: red square "Stop generation". Running with text: blue corner arrow "Steer message" (follow-up = steer) or "Queue message" (follow-up = queue). Tooltip: "Click to steer, ⌘-click or ⌘↵ to queue" (and the reverse). Editing a queued message: check "Update queued message". Queue paused after a stop: play icon "Resume thread". Other states: "Compact and send", "Environment disconnected", "Sending when ready", "Preparing worktree", "Updating queued message", "Submitting message", "Stopping".
  Driven: yes (32-turn-running.png, 33-running-with-draft-steer-button.png, 34-steer-tooltip.png, 36-editing-queued-message.png, 37-stopped-queue-paused.png)
  Source: apps/web/src/components/chat/ComposerPrimaryActions.tsx

- **Stop** [core] — The stop button and Escape (when not in a terminal or preview, and the composer is empty or unfocused) interrupt the run. The timeline shows "Run interrupted Stopped by user". Tooltip "Interrupt ({shortcut})"; while stopping "Stopping…".
  Driven: yes (37-stopped-queue-paused.png)
  Source: apps/web/src/components/chat/ComposerPrimaryActions.tsx, packages/shared/src/keybindings.ts

- **Follow-up behavior: steer vs queue** [core] — Settings → Chat → Follow-ups → "Follow-up behavior — Queue follow-ups while the agent runs or steer the current run. Press ⌘ + Enter to do the opposite for one message." Default Steer. Steer injects the message into the running turn. Queue holds it until the turn ends. mod+Enter (`composer.sendAlternate`, only while a turn runs) does the opposite once; if the send shortcut already uses mod+Enter, add Shift. Slash commands other than /goal always wait for the turn.
  Driven: yes (35-queued-message.png, 44-settings-chat.png)
  Source: apps/web/src/composer-logic.ts, packages/contracts/src/settings.ts, docs/user/composer.md

- **Send variants** [common] — On a draft: mod+Enter or mod+alt+Enter starts the thread in the background and keeps the hero for the next one ("Started in background"). On a thread that is idle: mod+Enter sends and jumps to the next thread needing attention; mod+alt+Enter sends and opens a new thread.
  Driven: no (shortcuts from code and docs)
  Source: packages/shared/src/keybindings.ts, apps/web/src/composer-logic.ts, docs/user/keybindings.md

- **Queued messages panel** [core] — Queued messages render as dashed bubbles at the end of the timeline and a compact control above the composer: "{n} queued", rows "Queued message {p} of {t}, not sent", up to 3 visible then "Show more"/"Show fewer". Each row has "Send now" (`ctrl+Enter` for the oldest; tooltips "Send into the current turn ({shortcut})", "Start a turn with this message", "Skip compaction and send this message", "Move this command to the front of the queue"), a pencil "Edit in the composer ({shortcut})" and × "Remove queued message". Messages queued by automations or agents are labelled with their source; ones from the app "Sent by <app>". Send failure: "Could not send queued message". mod+shift+Enter steers the oldest queued message into the running turn.
  Driven: yes (35-queued-message.png)
  Source: apps/web/src/components/chat/QueuedRunsControl.tsx, packages/shared/src/keybindings.ts

- **Edit a queued message** [common] — Alt+Up in the composer (or the pencil) loads the most recent queued message into the composer with a strip "Editing in the composer" and "Cancel"; the send button becomes "Update queued message". Saving rewrites it in place.
  Driven: yes (36-editing-queued-message.png)
  Source: apps/web/src/components/chat/useQueuedRunEdit.ts, apps/web/src/components/chat/QueuedRunsControl.tsx

- **Paused queue and resume** [common] — Stopping or restarting pauses the queue; queued messages stay. With an empty composer the send button becomes "Resume thread"; pressing it adds a "Resumed thread" row and sends the next queued message.
  Driven: yes (37-stopped-queue-paused.png, 38-turn-complete-suggestion.png)
  Source: apps/web/src/components/chat/ComposerPrimaryActions.tsx, apps/web/src/components/chat/QueuedRunsControl.tsx

- **Compact before send** [niche] — When a resumed thread's history is large, the send area offers a toggle "Compact {tokens} tokens of history before sending" with "Next send keeps all tokens" / "Next send compacts {tokens} tokens first." and Keep/Compact. Default compacts; the button reads "Compact and send".
  Driven: no (history too small)
  Source: apps/web/src/components/chat/ComposerPrimaryActions.tsx

- **Pending approvals and questions in the composer** [core] — When the agent asks for approval, the composer action area shows "Cancel", "Decline", "Approve" and "Always allow this session"; typing a message instead declines and redirects. A pending question panel ("Show the question and its options" / "Hide the question and its options", "Dismiss question without answering") replaces send with "Previous", "Next" and "Submit answer(s)".
  Driven: no (Full access runs produced no approvals)
  Source: apps/web/src/components/chat/ComposerPendingApprovalActions.tsx, apps/web/src/components/chat/ComposerPendingUserInputPanel.tsx

## Recall, suggestions and stash

- **Prompt history recall** [common] — In an empty composer, ArrowUp recalls the previous message sent in this thread, again for older ones; ArrowDown walks forward. Recall restores thread and machine mentions.
  Driven: yes (40-prompt-history-recall.png)
  Source: apps/web/src/components/chat/ChatComposer.tsx, docs/user/composer.md

- **Suggested next prompt** [common] — After a turn ends, providers that support it (Codex CLI 0.165+) predict the next message. It shows as the placeholder text with a "⇥ Tab" hint button. Tab or Right Arrow accepts (Space on mobile); Escape dismisses for that run. Only when the composer is empty, no run is active, and no fresh session is armed. Setting: Settings → Threads → "Suggest next prompt — Show a predicted next message in the empty composer after a turn, for providers that support it. Tab uses it on web and desktop, Space on mobile. Each is an extra cached request on your plan. Open threads may need a restart to pick up a change." (on).
  Driven: yes (38-turn-complete-suggestion.png, 39-suggestion-accepted.png, 46-settings-threads.png)
  Source: apps/web/src/components/chat/usePromptSuggestion.ts, packages/contracts/src/settings.ts

- **Prompt stash** [common] — mod+S with text stashes the whole draft (text and attachments) and clears the composer. A tab "Stash {n}" appears above the composer (aria "Stashed prompts: {n}. Open stash."). The drawer "Stashed prompts" lists entries with preview and age ("just now") and × "Delete stashed prompt"; clicking restores into the composer. Empty: "Nothing stashed yet." / "Press {shortcut} with a prompt in the composer to stash it.". Limit 100 ("Stash is full"; "The stash holds 100 prompts..."), 2.7 M characters of attachment data per entry. Stored in browser storage (`<app>:prompt-stash:v2`), synced across tabs, never auto-deleted; uploads inside expire after 24 h and must be attached again.
  Driven: yes (24-stash-after-save.png, 25-stash-menu.png, 26-stash-restored.png)
  Source: apps/web/src/promptStashStore.ts, apps/web/src/components/chat/ComposerStashMenu.tsx, apps/web/src/components/chat/useComposerStash.ts

## Voice input

- **Dictation button** [common] — A mic button beside send ("Start voice input"/"Stop voice input"); `mod+shift+d` toggles. Shortcut mode Auto (tap toggles, hold records while held), Hold or Toggle. States "Starting…", "Recording", "Transcribing…", "Cleaning up…", "Saving…"; "Esc discards the recording". Max recording 5 minutes. Requires HTTPS or localhost. Transcript inserts at the cursor; "Draft changed" if the draft moved underneath.
  Driven: yes (22-voice-input-setup.png, 23-voice-download-cancelled.png)
  Source: apps/web/src/components/chat/ComposerSpeechButton.tsx, docs/user/voice-input.md

- **Voice setup and model download** [common] — First use opens "Set up voice input": microphone select (System default), destination, "Download model" / "Other models", then "Voice input is ready" and "Start dictating". On localhost a local model downloads automatically ("Downloading model {n}%", "Cancel download"). A toast may say "This model accepts audio. You can turn on raw audio in Voice settings." with "Voice settings". Some installs show "Needs an admin to download".
  Driven: yes (22-voice-input-setup.png, 23-voice-download-cancelled.png; download cancelled at 4%)
  Source: apps/web/src/components/chat/VoiceInputSetup.tsx, docs/user/voice-input.md

- **Voice errors** [niche] — Error pill titles: "Mic blocked", "No mic found", "Draft unavailable", "Already recording", "Voice input unavailable", "Still transcribing", "Language unsupported", "Couldn’t start", "Recording interrupted", "Couldn’t finish", "Transcription failed", "Draft changed", "Mic failed", "Mic disconnected"; actions "Settings", "Retry", "Record again", "Dismiss". "No speech heard" when silence filtering drops everything.
  Driven: no (needs real microphone failures)
  Source: apps/web/src/components/chat/VoiceInputErrorPill.tsx

- **Voice settings** [niche] — Language auto, silence filtering on, streaming on, filler-word removal on, cleanup off by default (with "Skip" while it runs), custom dictionary up to 100 entries, raw audio to models that accept it, destinations: local model, Apple Speech, a connected environment, or cloud (OpenAI, Grok, OpenRouter, ElevenLabs). "Test microphone" records 10 s.
  Driven: no (settings page not opened)
  Source: packages/contracts/src/settings.ts, docs/user/voice-input.md

## Links, banners and settings

- **Prompt links** [common] — `/new?prompt=...` opens a draft prefilled with the prompt (up to 8,000 characters, invisible characters stripped), optionally with `repo`, `provider`, `model` and `pr`. It never sends automatically. Toast "Prompt added from a link" / "Read it before you send.". Bad links: "Could not open the link". The command palette has "Copy prompt link" for the current draft.
  Driven: yes (47-prompt-link-new.png)
  Source: apps/web/src/routes/_chat.new.tsx, docs/user/prompt-links.md

- **System banners above the composer** [common] — The composer area hosts banners for environment state ("{env} is offline", "{env} is reconnecting", "{env} is waiting to approve this device", with "Retry now"/"Reconnect"), server updates ("Updating server", "Could not update server", "Retry", "Dismiss update notice") and provider status ("{provider} is not set up on {computer}" / "Install it and sign in. It takes about a minute." / "Set up {provider}"; "{provider} is not signed in on {computer}" / "Sign in to use it here."; "{provider} provider is unavailable.", "{provider} {version} is known to be broken", "No models are available for this provider.", with "Refresh"/"Refreshing..." and dismiss buttons). A disconnected environment disables send ("Environment disconnected").
  Driven: no (all environments healthy)
  Source: apps/web/src/components/chat/useSystemComposerBanners.tsx, apps/web/src/components/chat/ProviderStatusBanner.tsx

- **Read aloud** [niche] — Assistant messages can be read aloud; a bar shows "Preparing to read", "Reading aloud", "Paused", with "Pause reading"/"Resume reading", "Read-aloud speed", "Jump to current" and "Stop reading".
  Driven: no (not opened)
  Source: apps/web/src/components/chat/ReadAloudBar.tsx

- **Composer keybindings** [core] — Defaults: mod+s stash; Escape stop; mod+Enter send-alternate while running; Ctrl+Enter send oldest queued; mod+shift+Enter steer oldest queued; Alt+Up edit queued; mod+Enter / mod+alt+Enter background start on drafts; mod+alt+Enter send and new thread; mod+Enter send and next thread when idle; mod+n, mod+shift+o new thread; mod+shift+n new local thread; mod+alt+n new without project; mod+shift+m model picker; mod+shift+h host; mod+shift+e effort; ctrl+shift+, and ctrl+shift+. effort down/up; mod+shift+a permissions; mod+shift+x workspace; mod+shift+g branch; mod+shift+l previous worktree; mod+shift+d dictation; mod+1..9 provider jump in the open picker (desktop). All are remappable; when-clauses use composerFocus, composerEmpty, draftThreadRoute, turnRunning, editableFocus, terminalFocus, previewFocus, modelPickerOpen.
  Driven: partly (mod+s, Alt+Up, mod+Enter, mod+shift+m, mod+shift+e, mod+shift+a)
  Source: packages/shared/src/keybindings.ts, docs/user/keybindings.md

- **Composer settings** [common] — Settings → Chat: Composer (Rich text composer, Send shortcut, Resize image attachments), Advanced ("Show skills in slash menu — Also include skills in the / command menu. Skills always appear when you type $."), Follow-ups (Follow-up behavior). Settings → Threads → New threads: Model, Fallback model, Permissions, Workspace; Text generation model; Suggest next prompt.
  Driven: yes (44-settings-chat.png, 45-send-shortcut-options.png, 46-settings-threads.png)
  Source: apps/web/src/components/settings/SettingsPanels.tsx, packages/contracts/src/settings.ts

## Not covered

- Mobile layouts (bottom-sheet composer, Space to accept suggestions, mobile view transitions): described from code only.
- The desktop shell (Electron): folder attach menu, native drag of folders, mod+1..9 provider jump.
- Paths needing failures or external state: upload failures, held sends, disconnected environments, usage-limit recovery, pasted-secret chips, approvals and questions, managed policy caps, compaction before send.
- Multi-model fan-out, side chats, /fork, /goal and host selection were not driven to avoid extra agent runs and because only one machine was linked.
- Edit from here (revert to a message and resend) and Restart agent session belong to the timeline area and are only mentioned.
- Voice transcription itself: the model download was cancelled; no audio was recorded.
- Exact draft-store migration history (versions 1 to 9) and the cross-tab merge algorithm beyond "changed keys only".

## Completeness check

Items that the [completeness check](README.md#completeness) found in the source and the sections above leave out.

- **modelPicker.previousProvider / modelPicker.nextProvider** [common] — `mod+shift+arrowup` / `mod+shift+arrowdown` cycle the provider column while the model picker is open (`when: modelPickerOpen`). The default table in navigation.md and the picker section in composer.md omit them. — packages/shared/src/keybindings.ts, packages/contracts/src/keybindings.ts

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Live Markdown source reveal and backtick pairing** [common] — When the caret enters styled text (bold, italic, strike, code), its Markdown source shows again. Backticks auto-pair, including on dead-key layouts that type through IME composition. `***` also makes a horizontal rule, and `#` needs a following space so `#123` PR refs stay text. (from the 2026-12-17 map; apps/web/src/composer-markdown-source.ts, apps/web/src/composer-rich-text.ts)
- **Ordered list renumbering** [niche] — Continuing an ordered list renumbers it. (from the 2026-12-17 map; apps/web/src/composer-list-continuation.ts)
- **Code blocks in the composer** [niche] — Typing ```lang then Enter makes a fence with that language. Language aliases (ts, yml) resolve. Code inside composer code blocks is syntax-highlighted. (from the 2026-12-17 map; apps/web/src/composer-code-block.ts, apps/web/src/composer-code-languages.ts, apps/web/src/components/composerCodeBlockHighlight.ts)
- **Per-line text direction** [niche] — Each block gets its own direction, so Arabic or Hebrew lines run right to left. Lists and quotes follow their container, and code stays left to right. (from the 2026-12-17 map; apps/web/src/composer-text-direction.ts, apps/web/src/textDirection.ts)
- **Undo grouping** [niche] — Undo groups edits by kind (insert, delete, other) with a 1 s idle window. Paste, cut and IME edits are separate undo steps. Undo history survives remounts and draft switches. (from the 2026-12-17 map; apps/web/src/composer-undo-grouping.ts, apps/web/src/components/chat/composerDraftHistory.ts)
- **Chip selection** [niche] — Inline chips select as single units, and select-all works during IME composition. (from the 2026-12-17 map; apps/web/src/components/ComposerPromptEditorTiptap.tsx)
- **Autofocus on thread open** [common] — The composer takes focus when a thread opens. (from the 2026-12-17 map; apps/web/src/components/chat/useFocusComposerOnThreadOpen.ts)
- **Trigger dismissal** [niche] — Escape dismisses a trigger menu until the token under the cursor changes. (from the 2026-12-17 map; apps/web/src/components/chat/useComposerTriggerState.ts)
- **File mention format and drag from the tree** [common] — Picking a file inserts a Markdown link `[name](path)` that renders as a chip. Files dragged from the file explorer into the composer become mentions. (from the 2026-12-17 map; apps/web/src/composer-editor-mentions.ts, apps/web/src/components/files/fileTreeDragMention.ts, apps/web/src/components/chat/composerMentionDrag.ts)
- **Thread mention access check** [niche] — Before send, the app checks that the agent's environment can read every mentioned thread. (from the 2026-12-17 map; apps/web/src/components/chat/composerSend.logic.ts (referencedThreadContexts, environmentsReadingEveryThread))
- **Provider command ranking** [niche] — Provider slash commands are fuzzy-ranked against both command name and description. (from the 2026-12-17 map; apps/web/src/composerSlashCommandSearch.ts)
- **PR mention lookup** [niche] — `#123` does an exact-number lookup, and PRs linked to the thread are listed first. (from the 2026-12-17 map; packages/shared/src/composerPullRequestMatches.ts)
- **Command menu deferred mount** [niche] — The trigger menu mounts one frame late so the keystroke that opened it paints first. (from the 2026-12-17 map; apps/web/src/components/chat/ComposerCommandMenu.tsx)
- **Saved secret chips** [niche] — A secret saved from a paste stays in the prompt as a saved-secret chip. (from the 2026-12-17 map; apps/web/src/components/chat/SavedSecretChip.tsx)
- **Context reference chips** [common] — Non-text context is held as inline `context:` link chips of these kinds: image, file, terminal, element, preview-annotation, review-comment, mention, skill, thread, environment, response. Deleting a chip drops its record, and undo brings it back. (from the 2026-12-17 map; packages/contracts/src/composerContext.ts, apps/web/src/lib/composerContextRecords.ts, apps/web/src/components/chat/composerContextUndo.ts)
- **Copy and paste context between drafts** [niche] — Copying from the composer carries context records as clipboard fragments, and pasting into another draft imports them. (from the 2026-12-17 map; packages/shared/src/composerContextClipboard.ts, apps/web/src/components/chat/useComposerContextImport.ts, apps/web/src/lib/copiedComposerAttachments.ts)
- **Attachment strip extras** [common] — Each attachment also gets an inline reference chip in the text. The strip shows SnapShot and video thumbnails. After a reload, an attachment whose bytes are gone shows a "needs reattach" marker. (from the 2026-12-17 map; apps/web/src/components/chat/composerAttachmentReferences.ts, apps/web/src/components/chat/ComposerAttachmentStrip.tsx)
- **Image preparation details** [niche] — Images are downscaled and re-encoded in a worker that keeps the colour profile (P3, ICC). Decoding is bounded to avoid running out of memory. (from the 2026-12-17 map; apps/web/src/lib/imageCompression.ts, apps/web/src/lib/imageCompression.worker.ts)
- **Upload queue lifecycle** [common] — Attachments upload as soon as staged, with progress, retry and cancel. Uploads survive moving the draft to another project and are revalidated at send. Pending uploads expire after 24 h. (from the 2026-12-17 map; apps/web/src/lib/attachmentUploadQueue.ts, apps/web/src/lib/composerDraftUploads.ts)
- **Paste over the input limit** [niche] — A paste that would push the prompt over the message length limit also folds into a pasted-text.txt attachment, even under 32 KiB. (from the 2026-12-17 map; apps/web/src/components/chat/useComposerAttachmentIntake.ts (foldPastedText))
- **Folder attach per environment** [niche] — An attached or dropped folder becomes a local path, a remote upload or a WSL path depending on the environment. (from the 2026-12-17 map; apps/web/src/components/chat/folderDrop.ts)
- **Draft image annotation tools** [niche] — Drawing on a draft image offers freehand (D), arrow (A), text (T) and erase (E), a stroke colour and undo. The result is flattened back into the attachment. (from the 2026-12-17 map; apps/web/src/components/chat/ImageAnnotationOverlay.tsx)
- **Send blocked by load balancing** [niche] — Send is also blocked while a load-balancing machine choice is unresolved. (from the 2026-12-17 map; apps/web/src/components/chat/composerSend.logic.ts)
- **Prompt history extras** [niche] — Recalled prompts restore their attachments too. History pages in lazily. (from the 2026-12-17 map; apps/web/src/components/chat/composerPromptHistory.ts)
- **Stash extras** [niche] — The stash badge pulses after stashing. A queued message can be moved to the stash. (from the 2026-12-17 map; apps/web/src/components/chat/ComposerStashBadge.tsx, apps/web/src/components/chat/QueuedRunsControl.tsx)
- **Permission mode limits and chip** [common] — Modes are also filtered by per-folder provider limits. Outside the picker, a mode chip shows only when the mode differs from the default. (from the 2026-12-17 map; apps/web/src/state/runtimeModeLimits.ts, apps/web/src/components/ComposerContextPermissions.tsx)
- **Dictation feedback and send** [common] — While recording, a live level meter and, with streaming models, a live transcript show. Pressing send during dictation finishes the transcription, then submits. (from the 2026-12-17 map; apps/web/src/components/chat/VoiceLevelLine.tsx, apps/web/src/components/chat/VoiceInputPill.tsx, apps/web/src/speech/useDictationSubmissionShortcut.ts)
- **Voice capture and destinations** [niche] — Apple Speech is desktop-only on macOS 26 or later. Cloud destinations use the user's own keys. Audio is captured as PCM through an AudioWorklet, resampled and streamed. (from the 2026-12-17 map; apps/web/src/speech/appleSpeech.ts, apps/web/src/speech/pcmWorklet.ts, apps/web/src/speech/pcmResampler.ts)
- **Transcript cleanup scope and dictionaries** [niche] — Cleanup fixes punctuation, numbers and lists and accepts custom instructions. Dictionaries come in personal, project and shared scopes, with aliases. (from the 2026-12-17 map; apps/web/src/components/settings/VoiceSettingsPanel.tsx)
- **Microphone order, consent and global indicator** [niche] — Microphones are an ordered list where the first connected one wins. First use shows a consent hint. Recording continues across navigation, with a window-wide indicator naming the draft it records into. (from the 2026-12-17 map; apps/web/src/speech/microphoneOrder.ts, apps/web/src/speech/voiceConsent.ts, apps/web/src/components/chat/GlobalVoiceInputIndicator.tsx)
- **Local speech synthesis engine** [niche] — Server read-aloud can run locally through FFI bindings to audio.cpp (Metal, Vulkan or CPU) for text-to-speech and forced word alignment. (from the 2026-12-17 map; packages/audio-cpp/src/bindings.ts, apps/server/src/speech/LocalSpeechSynthesis.ts)
- **Feedback banner** [niche] — The banner stack includes a feedback notice with "Copy ID". The usage-limit banner can reveal the account. (from the 2026-12-17 map; apps/web/src/components/chat/ComposerFeedback.tsx, apps/web/src/components/chat/ComposerUsageLimits.tsx)
- **Read-only composer bar** [niche] — Threads that take no messages show a read-only bar in place of the composer. (from the 2026-12-17 map; apps/web/src/components/chat/ReadOnlyComposerBar.tsx)
- **Skill text expander** [niche] — `:skill` expands skill text in the prompt, alongside `$` skills and `/` commands. (from the 2026-12-17 map; docs/user/composer.md)
