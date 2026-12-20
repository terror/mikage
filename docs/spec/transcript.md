# Transcript

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/transcript/

The transcript is the center column of a thread. It shows user messages, the agent's replies, and the agent's work between them. The composer sits below it. Everything here was checked against the source. Where a turn was driven live, the run used a Codex model ("GPT-6.3-Astra, Low") on a small Python repo, first in Supervised mode.

## Layout and timeline structure

- **Virtualized timeline** [core]
  - The transcript is one virtualized list (LegendList). Its scroll container has the class "messages-timeline-scroll". Rows are measured as they render, so very long threads stay fast.
  - Row kinds: worktree setup, work group, live work, working indicator, thinking, work toggle, viewed images, turn fold, attempt fold, context compaction, message, assistant meta row, lifecycle event, proposed plan, HTML render, sent message, Home Screen widget, MCP app.
  - The column has a max width set by Settings → Appearance → "Chat width". Wrapping follows Appearance → "Word wrap".
  - Driven: yes (08-turn-done.png)
  - Source: apps/web/src/components/chat/MessagesTimeline.tsx, apps/web/src/components/chat/MessagesTimeline.logic.ts, apps/web/src/components/chat/timelineRowContext.ts

- **Empty thread** [common]
  - A thread with no messages shows "No messages yet" and "Send a message to start the conversation."
  - Driven: yes (01-new-thread-draft.png shows the draft state)
  - Source: apps/web/src/components/chat/MessagesTimeline.tsx

- **Paged history** [common]
  - Long threads load the recent turns first. A button at the top reads "Load earlier turns" and shows "Loading earlier turns…" while it loads.
  - Items skipped inside a loaded range get "Load skipped items" / "Loading skipped items…".
  - Pressing Home from the composer, or scrolling to the top, loads the oldest history first and then scrolls there.
  - Driven: no (the test threads were short)
  - Source: apps/web/src/components/chat/MessagesTimeline.tsx, apps/web/src/components/chat/useTimelineFollow.ts

- **Turn fold ("Worked for")** [core]
  - When a turn ends, its work collapses into one header row above the reply: "Worked for {duration}" (for example "Worked for 54s"), or "Worked" when no duration is known. A chevron points right when folded and down when open.
  - If the user stopped the turn: "You stopped after {duration}" or "You stopped this response".
  - A steer splits a turn. The later segment reads "Continued for {duration}" or "Continued".
  - Folded work loads on demand. While loading, a "Loading work history" skeleton shows. On failure: "Couldn't load work. Click to retry."
  - Text the agent wrote between tool calls stays inside the fold. Only the final reply sits below it.
  - Driven: yes (08-turn-done.png, 11-work-group-expanded.png, 25-second-turn-expanded.png)
  - Source: apps/web/src/components/chat/MessagesTimeline.logic.ts, apps/web/src/components/chat/MessagesTimeline.tsx

- **Attempt fold (cut off by a steer)** [niche]
  - Work from an attempt that a steer cut short folds under "Cut off by a steer".
  - Driven: no (needs a steer mid-turn)
  - Source: apps/web/src/components/chat/MessagesTimeline.tsx

- **Live working indicator** [core]
  - While a turn runs, the last row shows "Working for {timer}" (it counts up each second), or "Working..." before the timer starts.
  - Variants: "Setting up worktree…"; "Compacting for {timer}" / "Compacting…".
  - When a worktree setup script is still running, a chip reads "Background setup". Its aria label is "Background setup is still running: {script}. Show setup progress."
  - Driven: yes (04-turn-starting.png, 05-approval-pending.png)
  - Source: apps/web/src/components/chat/TimelineWorkGroupRows.tsx

- **Thinking row** [core]
  - Reasoning shows as a "Thinking" row with a shimmer while it streams. It becomes "Thought" when done.
  - Before the provider has started, the row shows the provider-starting label instead.
  - Several reasoning items in one group summarize as "Thought" or "Thought (×N)".
  - Expanding a reasoning row shows its text.
  - Driven: yes (04-turn-starting.png)
  - Source: apps/web/src/components/chat/TimelineWorkGroupRows.tsx, apps/web/src/components/chat/MessagesTimeline.logic.ts, packages/client-runtime/src/work-log/presentation.ts

- **Context compaction row** [common]
  - Labels: "Compacting context" (running), "Context compacted {before} → {after} tokens", "Context compacted", "Context compaction failed", "Context compaction stopped".
  - The row shows "{title} {before} → {after} tokens".
  - /compact in the composer triggers it. The working row reads "Compacting for {timer}".
  - Driven: no (compaction was not triggered)
  - Source: packages/client-runtime/src/work-log/presentation.ts, apps/web/src/components/chat/MessagesTimeline.tsx

- **Lifecycle rows** [common]
  - "Run interrupted" with a "Retry" button.
  - Fork marker: "Forked from conversation" with "Open source conversation" in the fork. The source shows "Conversation fork" with "Open fork".
  - "Created thread" with "Open chat".
  - Subagent rows show the subagent's name and status chips "Needs approval" / "Needs input".
  - "New session" divider after /clear.
  - "Context handoff pending" / "Context handoff".
  - Long lifecycle groups collapse with "Show {count} more" / "Show less".
  - Driven: yes (27-forked-thread.png shows "Forked from conversation" and "Open source conversation")
  - Source: apps/web/src/components/chat/V2LifecycleRow.tsx, apps/web/src/components/chat/TimelineV2EventRow.tsx

- **Parent thread link** [niche]
  - A child thread (subagent or side chat) shows "Open parent thread" with "{title} on {environment}".
  - Driven: no
  - Source: apps/web/src/components/chat/MessagesTimeline.tsx

## User messages

- **User message bubble** [core]
  - Right-aligned bubble, at most 80% of the column wide. Markdown renders inside it (inline code, links with favicons).
  - Pasted long text becomes a "Pasted text" attachment.
  - Driven: yes (09-user-message-and-work-summary.png)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx

- **Long message fold** [common]
  - A message at least 22rem tall clips to 11rem with a fade. A toggle reads "Show full message" / "Show less".
  - Driven: no (the test prompts were short)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx

- **User message actions** [core]
  - Revealed on hover. On touch devices they are always visible. When the column is at least 37rem wide, they float to the left of the bubble. Otherwise they sit below it.
  - Order: timestamp, "Edit from here" (pencil), "Copy message", "Copy prompt link".
  - "Edit from here" is disabled while the agent is working or a revert is in progress.
  - "Copy message" swaps to a check with "Copied" briefly.
  - "Copy prompt link" copies a deep link to this message.
  - Driven: yes (17-user-message-hover-actions.png)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx, apps/web/src/components/chat/MessageCopyButton.tsx

- **Provenance badges on user messages** [common]
  - "Sent by <app name>" for prompts the app sent itself (automations, handoffs).
  - "Steer", or "Steer · waiting to be read" while the agent has not read it yet. Tooltips:
    - waiting: "Waiting for the agent to read this. It reads steers between steps, after a running command finishes."
    - promoted: "Originally queued, then promoted to steer the active turn"
    - plain: "Steered the active turn"
  - "{name} (guest)" for messages from a shared guest.
  - "Thread moved from" for messages carried across a move.
  - "Automation" with "Open automation" for scheduled task runs.
  - Driven: no (none of these sources were used)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx

- **User message attachments** [common]
  - Images and files show as chips under the text, with "Preview {label}" and "Download {label}". While uploading they show "Sending…".
  - Drag files over the transcript to get the "Drop files to attach" overlay.
  - Driven: no
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx, apps/web/src/components/chat/TimelineOverlays.tsx

- **Reply quote in a user message** [common]
  - A message sent with "Reply to this response" starts with a gray quote of the response (clipped to two lines). The quote is a link: "Go to the response this replies to: {preview}". Clicking it scrolls to that response.
  - Driven: yes (24-second-turn-done.png)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx, apps/web/src/components/chat/TimelineAssistantRows.tsx

## Assistant messages and markdown

- **Assistant message** [core]
  - Full-width, no bubble. A hidden heading "<app name>" labels it for screen readers.
  - An empty finished reply renders "(empty response)".
  - Response streaming follows Settings → Threads → Advanced → "Response streaming": "Show finished paragraphs" (default; "Each paragraph or code block appears as soon as it is complete.") or "Wait for the full response" ("Text appears once the agent finishes its turn.").
  - Driven: yes (10-assistant-markdown-reply.png, 33-settings-threads-text-generation.png)
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx, apps/web/src/components/settings/SettingsPanels.tsx

- **Markdown rendering** [core]
  - GitHub-flavoured markdown: headings, lists, tables, task lists, blockquotes, bold, inline code, line breaks.
  - Callouts: "Insight", "Note", "Tip", "Important", "Warning", "Caution".
  - Task list checkboxes have the aria label "Toggle task".
  - Math renders when Appearance → "Render math" is on.
  - A toggle switches between "Show markdown source" and "Show rendered markdown".
  - Markdown inside fenced markdown blocks can render as a preview.
  - Driven: yes (10-assistant-markdown-reply.png)
  - Source: apps/web/src/components/ChatMarkdown.tsx

- **Code blocks** [core]
  - Syntax-highlighted, with a language icon at top left (aria "Language: {language}").
  - Hover actions at top right: "Disable line wrap" / "Wrap lines", and "Copy code" (shows "Copied").
  - A "Code block actions" menu holds "Run in terminal" for shell blocks.
  - Driven: yes (10-assistant-markdown-reply.png)
  - Source: apps/web/src/components/chat/MarkdownCodeBlock.tsx, apps/web/src/components/chat/MarkdownCodeBlock.logic.ts

- **Tables** [common]
  - Tables render full width with a "Copy table" button below the right edge. Its menu: "Copy as Markdown", "Copy as CSV", "Copy as HTML", "Copy for chat apps", "Copy as PNG". The button shows "Copied" afterwards.
  - Driven: yes (10-assistant-markdown-reply.png)
  - Source: apps/web/src/components/chat/MarkdownTable.tsx

- **File links** [core]
  - Paths in replies become links with a file-type icon (for example a Python logo before "calc.py").
  - Click opens the file in the editor. A "File options for {label}" menu offers "Open diff", "Preview media", "Open in integrated browser", reveal, and copy relative or full path.
  - Errors are toasts: "Unable to open file", "Unable to open file in browser", "Unable to reveal file", "Failed to copy relative path", "Failed to copy full path".
  - Driven: yes (10-assistant-markdown-reply.png)
  - Source: apps/web/src/components/chat/MarkdownFileLink.tsx, apps/web/src/components/chat/MarkdownFileLink.logic.ts

- **External links** [core]
  - External links show the site's favicon before the text and open in the system browser. Errors: "Unable to open link in browser", "Preview access is unavailable for this client.", "Environment is not connected."
  - Pull request links can be linked to the thread. Errors: "Unable to link pull request" / "Unable to unlink pull request".
  - Driven: yes (10-assistant-markdown-reply.png, 24-second-turn-done.png)
  - Source: apps/web/src/components/chat/MarkdownExternalLink.tsx, apps/web/src/components/ChatMarkdown.tsx

- **Images and media in replies** [common]
  - Images, audio and video referenced in markdown render inline. They show "Loading image" while loading.
  - On failure: "Image unavailable", "Audio unavailable", "Video unavailable", "Media unavailable", "The file could not be loaded. It may have been moved or deleted.", "The file was not found on {machine} at {path}.".
  - A host-file image over a connection that cannot read files: "This connection cannot read host files. Pair again with a new link to view it."
  - Click "Preview image" to open the expanded viewer.
  - Driven: no (no images in test replies)
  - Source: apps/web/src/components/chat/ChatMarkdownMedia.tsx, apps/web/src/components/ChatMarkdown.tsx

- **Expanded image viewer** [common]
  - A dialog with "Previous media" / "Next media", "Close image preview" / "Close video preview".
  - "Draw on image" lets the user annotate, with "Cancel drawing". "Add to chat" attaches the result to the composer.
  - Screenshots from tools can switch between "Show screenshot", "Show accessibility JSON" and "Show extracted text".
  - Error: "This image could not be loaded." / "Image unavailable. The file may have been moved or deleted."
  - Driven: no
  - Source: apps/web/src/components/chat/ExpandedImageDialog.tsx

- **Mermaid diagrams** [niche]
  - Mermaid fences render as a diagram (aria "Mermaid diagram") with "Expand diagram".
  - Errors: "The diagram could not be rendered." and "The diagram renderer failed to load." with "Retry".
  - Driven: no
  - Source: apps/web/src/components/chat/MermaidDiagram.tsx

- **HTML renders** [niche]
  - An agent can publish an HTML page. It renders in a sandboxed frame above the agent's reply, with "Open full screen".
  - If the environment is gone: "Page unavailable" / "Reconnect to the environment and try again."
  - Width follows Appearance → "HTML preview width".
  - Driven: no
  - Source: apps/web/src/components/chat/HtmlRenderFrame.tsx, docs/user/html-renders.md

- **MCP apps** [niche]
  - An MCP tool that returns an app UI renders below its tool call as "{server} app", with "Show app" and full screen. "Exit full screen" or Esc leaves.
  - Driven: no
  - Source: apps/web/src/components/chat/McpAppFrame.tsx

- **Sent message and Home Screen widget rows** [niche]
  - A message the agent sent to the user's devices (send_to_user) gets its own row.
  - A widget the agent made shows "Home Screen widget". On platforms without widgets: "Home Screen widgets aren't supported on this platform...".
  - Driven: no
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx

- **Template cards** [niche]
  - Markdown can embed a template card titled "{name} template" with "Use template".
  - Driven: no
  - Source: apps/web/src/components/ChatMarkdown.tsx

## Message actions

- **Assistant meta row** [core]
  - Below each final reply. Revealed on hover, always visible on touch.
  - Order: status badge (only when the status is not "completed", for example "interrupted"), "Copy message", "Fork from this response", "Reply to this response", read aloud, timestamp.
  - The timestamp is day-aware ("12:18 AM" today, with the date otherwise). Its tooltip has the full time.
  - Driven: yes (16-assistant-message-actions.png, 19-assistant-hover-actions.png)
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx

- **Copy message** [core]
  - Copies the reply as markdown. The icon swaps to a check and the label to "Copied" for a moment.
  - Driven: yes (16-assistant-message-actions.png)
  - Source: apps/web/src/components/chat/MessageCopyButton.tsx

- **Fork from this response** [core]
  - Creates a new thread with the conversation up to this reply. It is titled "{title} fork" and opens at once. The icon pulses while the fork is being made.
  - The fork starts with a "Forked from conversation" row and "Open source conversation". The right panel shows a "Lineage" section linking both threads.
  - It is only offered when the provider supports forking and the reply belongs to a run. Error toast: "Failed to fork this response."
  - The slash command /fork does the same from the composer.
  - Driven: yes (27-forked-thread.png)
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx, apps/web/src/components/chat/useTimelineRewind.ts, apps/web/src/components/chat/V2LifecycleRow.tsx

- **Reply to this response** [common]
  - Puts a "Replying to {preview}" banner with an X above the composer. The next message carries a quote of that reply. It is hidden while the reply streams.
  - Driven: yes (20-reply-to-response-chip.png, 24-second-turn-done.png)
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx

- **Edit from here (rewind)** [core]
  - The pencil on a user message opens a dialog titled "Edit from here?".
  - Body: "Rewind chat to before this message. Your prompt and attachments return to the composer. “Revert files too” also undoes your own edits." With several repositories it says "Revert repositories too" instead.
  - Buttons: "Cancel", "Revert files too" (destructive outline), "Revert and keep changes" (primary).
  - "Revert files too" is disabled unless the thread runs in its own worktree that no other thread or session shares. It was disabled in the local-checkout test.
  - If a turn is running: "Interrupt the current turn before reverting checkpoints."
  - Driven: yes (18-edit-from-here-dialog.png)
  - Source: apps/web/src/components/chat/ChatOverlayHosts.tsx, apps/web/src/components/chat/useTimelineRewind.ts, docs/user/README.md

- **Read aloud** [niche]
  - A speaker button in the meta row reads the reply aloud with the voice set in Settings → Voice → "Read aloud".
  - Driven: no (no voice provider set up)
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx, apps/web/src/components/settings/settingsSearch.ts

- **Selection toolbar (cite, side chat)** [common]
  - Selecting text in a reply shows a "Selection actions" toolbar: "Cite selection in composer", "Ask in side chat", "Read from here".
  - A selection that is too long shows "Selection is too long to cite" with "Shorten selection".
  - The keybinding chat.citeSelection cites the selection without the mouse.
  - Driven: no
  - Source: apps/web/src/components/chat/AssistantSelectionToolbar.tsx, docs/user/keybindings.md

## Work rows (tool calls)

- **Work group with summary** [core]
  - Consecutive tool calls form one group. Its header is a sentence built from the top two action kinds by priority, joined by "and", with later clauses lowercased. Examples seen: "Ran 3 commands and changed 2 files", "Changed 2 files, ran 2 commands, and performed 1 other action".
  - Clause labels: "Read N file(s)", "Changed N file(s)", "Ran N command(s)", "Created N thread(s)", "Searched the web N time(s)", "Searched files", "Searched code N time(s)", "Used browser N time(s)", "Used device controls N time(s)", "Used N tool(s)", "Received N update(s)", "Used {names} integration(s)", "Linked / Unlinked / Watching / Stopped watching N pull request(s)", "Checked linked pull requests (N times)", "Performed N other action(s)".
  - Approvals and notifications do not count.
  - Each header has a kind icon and a timestamp on the right. The chevron toggles. " · N active agent(s)" is appended when subagents run.
  - Driven: yes (13-tool-group.png, 25-second-turn-expanded.png)
  - Source: packages/client-runtime/src/work-log/presentation.ts, apps/web/src/components/chat/TimelineWorkGroupRows.tsx

- **Expanded tool list** [core]
  - An open group shows a "Tool calls" region, one row per call with an icon and a label. It is capped at calc(min(18rem, 50dvh) + …) tall and scrolls with fade edges.
  - Rows expand with click, Enter or Space. Open state is remembered per entry.
  - Driven: yes (13-tool-group-expanded.png, 25-second-turn-expanded.png)
  - Source: apps/web/src/components/chat/TimelineWorkGroupRows.tsx, apps/web/src/components/chat/TimelineWorkEntryRow.tsx

- **Command rows** [core]
  - Labels by status: "Running X", "Ran X", "Failed X", "Declined X", "Stopped X". X is the command, with the shell wrapper removed (for example "python3 test_calc.py"). The generic forms are "Running command" / "Ran command" and so on.
  - Expanded: a "$ /bin/zsh -lc …" line with shell highlighting, then output in a mono panel.
  - Long commands fold with "Show more" / "Show less".
  - Failure is judged by exit code first, then by scanning up to 32,768 characters of output.
  - Driven: yes (14-command-and-edit-expanded.png)
  - Source: packages/client-runtime/src/work-log/presentation.ts, apps/web/src/components/chat/ShellCommandBlock.tsx, apps/web/src/components/chat/V2ItemInspector.tsx

- **Failed command** [core]
  - A failed row shows an X marker. Its aria label is "{label}, tool call failed". When expanded, a red "exit N" sits at the right of the command line and the output follows (it showed "exit 2" and "boom").
  - Driven: yes (26-failed-command-and-web-search.png)
  - Source: apps/web/src/components/chat/TimelineWorkEntryRow.tsx, apps/web/src/components/chat/V2ItemInspector.tsx

- **Streaming command output panel** [core]
  - Output streams while the command runs. Empty states: "Loading output…", "No output.", "Output is no longer available.". Very long output starts with "Earlier output not shown".
  - A drag handle under the panel resizes it (aria "Resize command output"). The range is 16 to 640 px in 16 px steps, capped at 60dvh. In compact mode the panel is max-h-16.
  - Driven: yes (14-command-and-edit-expanded.png)
  - Source: apps/web/src/components/chat/CommandOutputPanel.tsx

- **File change rows** [core]
  - Labels: "Editing X", "Edited X", "Creating X", "Created X", "Failed to create X" / "Failed to edit X". X is a repo-relative path such as "repo/calc.py". Several files show as "repo/calc.py +1 more".
  - Expanded: one line per file with its path, "+A -D" counts (aria "{a} additions, {d} deletions") and "Open diff". A failed edit shows the attempted diff text.
  - Driven: yes (14-command-and-edit-expanded.png)
  - Source: packages/client-runtime/src/work-log/presentation.ts, apps/web/src/components/chat/V2ItemInspector.tsx

- **Open diff from a tool call** [core]
  - "Open diff" opens the right panel's Diff tab scoped to that tool call. Its source reads "Tool call", and unchanged runs collapse ("5 unmodified lines").
  - Driven: yes (15-open-diff-from-edit-row.png)
  - Source: apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/components/chat/timelineRowContext.ts, docs/user/diffs.md

- **File read rows** [common]
  - "Read {path}", "Read {path} (+N more)", or "Read file" when there is no path.
  - Expanded: "Line N" or "Lines A–B" and the file contents (aria "File contents"), max-h-64.
  - Reads of another thread: "Reading / Read / Failed to read / Declined to read / Stopped reading thread “title”", with the title as a link.
  - Driven: yes (13-tool-group-expanded.png)
  - Source: packages/shared/src/toolActivityCopy.ts, apps/web/src/components/chat/FileReadResult.tsx, apps/web/src/components/chat/TimelineWorkEntryRow.tsx

- **File and code search rows** [common]
  - Labels: "Searched {query} in {target}", "Searched files {glob} in {target}", "Searched files {glob}", "Searched {query}", "Searched in {target}".
  - Expanded: the pattern, then results with "N match(es)". Matches are highlighted: at most 20 highlights per line, lines cut at 1,000 characters, list max-h-96.
  - Driven: yes (13-tool-group-expanded.png shows "Running rg" and the rg command)
  - Source: packages/shared/src/toolActivityCopy.ts, apps/web/src/components/chat/V2ItemInspector.tsx

- **Web search rows** [common]
  - A globe icon and the query (for example "python operator module"). The generic label is "Web search".
  - Expanded: the queries, then a list of result links with snippets ("Search result" when untitled).
  - Driven: yes (26-failed-command-and-web-search.png; the Codex search returned no result list)
  - Source: apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/components/chat/MessagesTimeline.logic.ts

- **MCP and other tool rows** [common]
  - Labeled with the tool name or a known label: "Computer use", "Run JavaScript", "Skill: {name}", "Tool call".
  - Expanded: arguments as key/value pairs with JSON highlighting ("Tool input"), then the output. Images in output render as "Tool output image".
  - Driven: no (no MCP tool was called)
  - Source: packages/shared/src/toolActivityCopy.ts, apps/web/src/components/chat/V2ItemInspector.tsx

- **Viewed images strip** [niche]
  - Images the agent looked at show as a thumbnail strip, max height 10rem. Clicking one opens the viewer.
  - Driven: no
  - Source: apps/web/src/components/chat/TimelineWorkEntryRow.tsx

- **Created thread and subagent rows** [common]
  - A tool call that created a thread shows "Created thread" with "Open chat". A subagent shows "Open subagent".
  - Where they open follows Settings → Chat → "Open subagents and side chats in" (default "Side panel"). ⌘-click or middle-click opens the main view instead.
  - Subagent approvals appear in the parent thread under the subagent's name.
  - Driven: no
  - Source: apps/web/src/components/chat/TimelineWorkEntryRow.tsx, docs/user/subagents.md

- **MCP sign-in card** [niche]
  - A system notice that needs an MCP sign-in shows a sign-in card in the row.
  - Driven: no
  - Source: apps/web/src/components/chat/TimelineWorkEntryRow.tsx

- **Tool call visibility setting** [common]
  - Settings → Chat → Activity → "Tool calls in chat": "Show all" (default), "Hide successful", "Hide all", "Zen".
  - Help text: "Hide the commands, edits, and searches agents run. Hide successful keeps failures. Zen shows only final answers. Approvals, questions, and errors always show."
  - It hides command, file change, file search, web search and dynamic tool items. Find in thread still reveals hidden messages.
  - Driven: yes (31-settings-chat-activity.png, 32-tool-calls-visibility-options.png)
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, docs/user/activity-log.md

## Plans and to-do lists

- **To-do checklist row** [core]
  - An agent's to-do list shows as one row: "Tasks {done}/{total} · {current step}" while working, or "Tasks {done}/{total}".
  - Expanded, each step has a mark: ✓ done, ◉ in progress, ○ pending.
  - The row updates in place as the agent moves through steps.
  - Driven: yes (12-tasks-checklist-expanded.png)
  - Source: apps/web/src/session-logic.ts, apps/web/src/components/chat/V2ItemInspector.tsx

- **Proposed plan card** [common]
  - A plan from plan mode renders as a card with a "Plan" badge and its title.
  - Tall plans clip at max-h-104 with a fade and "Expand plan" / "Collapse plan". The preview is the first 8 lines plus "...". Fallback: "Plan preview unavailable."
  - The "Plan actions" menu: "Copy to clipboard" (then "Copied!"), "Download as markdown", "Save to workspace".
  - "Save to workspace" opens "Save plan to workspace" with a "Workspace path" field and "Cancel" / "Save" ("Saving..."). Toasts: "Plan saved to workspace", "Could not save plan", "Could not copy plan".
  - The file name segment is capped at 240 bytes. Windows device names get a "-plan" suffix.
  - Driven: no (Codex did not enter plan mode)
  - Source: apps/web/src/components/chat/ProposedPlanCard.tsx, apps/web/src/proposedPlan.ts

## Approvals

- **Inline approval card** [core]
  - A pending approval appears at the end of the transcript as a card with a shield icon, in an "Activity" region.
  - Titles: "Command approval", "File change approval", "File read approval", "App permission approval", "App access approval", "Push hooks approval".
  - Detail labels: "Command", "File change", "File to read", "Permission request", "App access request".
  - The detail is in a mono box: the full command and its cwd, or "update {path}" for each file. Long detail scrolls with "Scroll to read all of it." / "Scroll each part to read all of it.".
  - It shows the app name for app requests and the agent's reason when there is one.
  - Approvals come one at a time. Several file approvals queued in a row during the test.
  - Driven: yes (05-approval-pending.png, 07-approval-2.png, 07-approval-6.png)
  - Source: apps/web/src/components/chat/TimelinePendingApprovalRow.tsx

- **Approval decisions** [core]
  - Buttons: "Decline" and "Approve" (primary). "More approval options" (ellipsis) opens a menu with "Always allow this session" and "Cancel".
  - "Always allow in this project" appears when the provider offers it and the client can write settings (the app's own tools under Codex).
  - Providers can supply their own options. Their labels come from the server and may carry a warning triangle with a tooltip.
  - Push hooks prompts have no "always allow" option.
  - After "Always allow this session", later prompts of the same kind in that session were not shown.
  - Driven: yes (06-approval-more-options.png; "Always allow this session" was used in turn 2)
  - Source: apps/web/src/components/chat/ComposerPendingApprovalActions.tsx, docs/user/permission-modes.md

- **Decline with feedback** [common]
  - While an approval is pending, the composer placeholder reads "Send a message to decline and redirect the agent" (or "Send feedback to decline this request"). Sending a message declines the request and passes the text to the agent.
  - Driven: yes (05-approval-pending.png shows the placeholder)
  - Source: apps/web/src/components/chat/ChatComposer.tsx, docs/user/permission-modes.md

- **Full access override explanation** [niche]
  - In Full access mode a prompt can still appear. A "Why am I being asked this?" hover popover explains why:
    - ask rule: "Full access skips approvals, but an ask rule in the agent's own settings matches this action, so it still asks. Remove or narrow that rule to stop these prompts."
    - otherwise: "Full access skips approvals, but the agent still stops for a few safety checks of its own that no setting can skip, such as a delete whose path it can't verify. <app name> can't turn these off, so check the request and approve it if it's what you expect."
  - Driven: no (the test ran in Supervised)
  - Source: apps/web/src/components/chat/TimelinePendingApprovalRow.tsx, packages/client-runtime/src/state/threadRequests.ts

- **Push hooks approval** [niche]
  - "Push hooks approval" / "Run this repository's push hooks?" with rows "Branch", "Hook file", "Configured hook".
  - Driven: no
  - Source: packages/client-runtime/src/state/threadRequests.ts

- **Stale approval** [niche]
  - If the provider process died, the card says "Provider process is gone. Interrupt or restart the run to respond."
  - Approvals expire when their turn ends.
  - Driven: no
  - Source: apps/web/src/components/chat/TimelinePendingApprovalRow.tsx

- **Resolved approval rows** [common]
  - Once answered, the approval collapses into a speech-bubble row in the work group showing the request (for example "update /…/calc.py"). It expands to show the prompt.
  - Driven: yes (25-second-turn-expanded.png)
  - Source: apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/session-logic.ts

- **Approval signals outside the transcript** [common]
  - The sidebar row shows an "Approval" badge. The window title can start with "Needs approval" (Settings → Chat → "Screen reader window title").
  - Driven: yes (05-approval-pending.png)
  - Source: docs/user/keyboard-focus.md, apps/web/src/components/settings/SettingsPanels.tsx

## Questions (user input requests)

- **Question panel** [core]
  - An agent question replaces the composer's top with a panel. The header reads "Question" (or the question's header) with an "i/N" count when there are several.
  - The question renders as markdown. Options are listed with radio marks (single-select) or checkboxes (multi-select), each with an optional description and preview.
  - The timeline shows an "Input requested" row and the sidebar an "Input" badge.
  - Driven: yes (21-question-panel.png)
  - Source: apps/web/src/components/chat/ComposerPendingUserInputPanel.tsx

- **Question keyboard paths** [core]
  - Options get shortcut badges 1–9. Outside an editable field, a bare digit picks the option.
  - Inside the answer box the badges read "⌥N" on Mac and "Alt+N" elsewhere. Option/Alt plus the digit picks it. Ctrl plus the digit also works on Mac. Numpad digits are ignored.
  - A single-select pick auto-advances after 200 ms and keeps focus. On the last question it submits.
  - Driven: yes (23-question-option-selected.png; Alt+2 picked "pow" and submitted)
  - Source: apps/web/src/components/chat/ComposerPendingUserInputPanel.tsx

- **Free-text answers** [common]
  - The composer acts as the answer box. Placeholders: "Choose an option above", "Type your answer", "Type your own answer, or leave this blank to use the selected option".
  - Buttons: "Previous question", "Next question", "Submit answer" / "Submit answers" ("Submitting..."), or "Submit" for one question.
  - Up to 100 files can be attached per set of answers.
  - Driven: yes (21-question-panel.png)
  - Source: apps/web/src/components/chat/ChatComposer.tsx, apps/web/src/components/chat/ComposerPrimaryActions.tsx, docs/user/question-attachments.md

- **Collapse and dismiss** [common]
  - The panel collapses to "Question · {text}". The toggle title is "Show the question and its options" / "Hide the question and its options".
  - Dismissible questions (Codex async) have an X: "Dismiss question without answering".
  - Message-mode questions stay answerable after the turn ends.
  - Driven: yes (22-question-collapsed.png)
  - Source: apps/web/src/components/chat/ComposerPendingUserInputPanel.tsx, packages/client-runtime/src/state/threadRequests.ts

- **Answered question row** [common]
  - After submission the question becomes a speech-bubble row: "{question} {answer}" (for example "Which operation should I add next? pow"). It expands to show the questions and options with bullets.
  - Driven: yes (24-second-turn-done.png)
  - Source: apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/session-logic.ts

## Errors, retries and stopping

- **Error rows** [core]
  - An error shows a red CircleAlert row with a title and the failure message below. Titles: "Provider error", "Usage limit reached".
  - A usage-limit row adds "Usage limit reached. Retry after {time} ({zone}).".
  - Some errors carry actions: "Retry" for a failed workspace preparation, "Verify Google account" for an account check.
  - Errors always show, whatever the tool call setting.
  - Driven: no (no provider error occurred)
  - Source: apps/web/src/components/chat/TimelineWorkEntryRow.tsx, apps/web/src/session-logic.ts

- **Provider retries** [common]
  - While the provider retries: "Retrying provider ({progress})" with "Retrying in {n}ms." / "Retrying in {n}s.".
  - Outcomes: "Provider recovered ({progress} retries)", "Provider retry stopped ({progress})", "Provider error after ... retries", "Usage limit reached after ... retries".
  - Driven: no
  - Source: apps/web/src/session-logic.ts

- **Thread error banner** [niche]
  - A workspace usage cap shows a banner above the composer: "ChatGPT usage limit reached" / "You've reached your workspace's limit for using your ChatGPT plan in other apps. Copy a request to ask your workspace admin for increased usage limits."
  - Buttons: "Copy request for admin" (toast "Request copied" / "Send it to your workspace admin.", or "Could not copy the request") and "Dismiss error".
  - Driven: no
  - Source: apps/web/src/components/chat/ThreadErrorBanner.tsx

- **Interrupted run** [core]
  - Stop with the composer's stop button ("Stop generation", tooltip "Interrupt ({shortcut})", then "Stopping…") or Escape (thread.stop).
  - The turn fold then reads "You stopped after {duration}". The reply's meta row shows an "interrupted" badge. A "Run interrupted" row offers "Retry".
  - After a server restart, the composer offers "Resume thread".
  - Driven: no (no run was stopped in this session)
  - Source: apps/web/src/components/chat/ComposerPrimaryActions.tsx, apps/web/src/components/chat/V2LifecycleRow.tsx, apps/web/src/components/chat/MessagesTimeline.logic.ts

## Scrolling and navigation

- **Stick to bottom** [core]
  - While at the end, new content keeps the view pinned to the bottom. Scrolling up releases it and shows a "Scroll to end" pill above the composer. Clicking it scrolls back down and re-pins.
  - When the user sends a message, the view moves to the new message.
  - Growth of the composer area pushes the last rows up rather than covering them.
  - Driven: yes (29-timeline-minimap-hover.png shows the "Scroll to end" pill)
  - Source: apps/web/src/components/chat/useTimelineFollow.ts, apps/web/src/components/chat/TimelineOverlays.tsx, apps/web/src/components/chat/timelineViewport.ts

- **Open at your last message** [niche]
  - Settings → Chat → "Open threads at your last message" (default off): "Show your last message at the top with the reply below it, instead of jumping to the end."
  - Driven: yes (30-settings-chat.png, setting only)
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, apps/web/src/components/chat/useTimelineFollow.ts

- **Keyboard scrolling from the composer** [common]
  - With focus in the composer, PageUp and PageDown scroll the transcript. Home and End animate to the top or bottom. Home loads the oldest history first.
  - Keys do nothing when the content does not overflow.
  - Driven: no
  - Source: apps/web/src/components/chat/useTimelineFollow.ts

- **Timeline minimap** [common]
  - A small marker column at the left edge of the transcript has one tick per user message. It needs at least 2 messages. Its max height is max(4rem, calc(100% - 14.75rem)).
  - Hovering shows a card with the prompt and the start of its reply. "Previous turn" and "Next turn" chevrons step through prompts and are disabled at the ends. The center button reads "Jump to message: {text}".
  - Keybindings thread.previousTurn and thread.nextTurn exist, unbound by default.
  - Driven: yes (29-timeline-minimap-hover.png)
  - Source: apps/web/src/components/chat/TimelineMinimap.tsx, apps/web/src/components/chat/MessagesTimeline.logic.ts

- **Find in thread** [core]
  - mod+F (chat.find) opens a "Find in thread" box at the top right with a match count ("4/9"), "Previous match", "Next match" and "Close find".
  - Enter goes to the next match and Shift+Enter to the previous one. Escape closes it. Matches are highlighted in user and assistant messages. The current match is a stronger color.
  - States: "Searching…", "Search failed" with "Retry". Find also reveals messages hidden by the tool call setting.
  - Driven: yes (28-thread-find-bar.png)
  - Source: apps/web/src/components/chat/ThreadFindBar.tsx, docs/user/keybindings.md

- **Prompt deep links** [niche]
  - "Copy prompt link" makes a URL that opens the thread scrolled to that user message.
  - Driven: no (copied but not opened)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx

## Thread titles

- **Automatic title generation** [core]
  - The first message gets a generated title within a few seconds. It replaced the placeholder with "Calculator subtraction function" about 3 s after sending.
  - The text generation model is Settings → Threads → "Text generation model".
  - The prompt asks for a title that helps the user recognize the thread weeks later. It returns JSON with "title" and "needsRefinement". needsRefinement is true only when the subject is still unknown (an unresolved link, "fix this", an unexplained attachment), and then the title is regenerated later.
  - Default style: sentence case, in the user's language, aiming for 24 characters and 2–4 words. No project name, quotes, labels, filler, trailing punctuation or ellipses. It must not copy or truncate the user's message or claim the work is done.
  - Up to 8,000 characters of the first message are used. A fork uses "User message after the fork" plus the source's context.
  - Titles are cleaned and capped at 120 characters (cut on grapheme boundaries, ending in "...").
  - Driven: yes (05-approval-pending.png shows the generated title)
  - Source: packages/provider-core/src/server/textGenerationPrompts.ts, packages/provider-core/src/server/textGenerationUtils.ts, apps/server/src/textGeneration/TextGeneration.ts

- **Title links** [niche]
  - Before generating, links in the message are resolved (for example PR and issue titles) so the title can name the subject. If a PR or issue cannot be read, the title falls back to the action plus its number, such as "PR 8588 takeover".
  - Driven: no
  - Source: apps/server/src/textGeneration/ThreadTitleLinks.ts, packages/provider-core/src/server/textGenerationPrompts.ts

- **Regenerate title** [common]
  - "Regenerate title" in the thread menu (keybinding thread.regenerateTitle, unbound) rereads all user messages and replaces generic, artifact-based or outdated titles. Accurate titles are kept.
  - Toasts: "Title kept" / "The current title already fits this thread."; for several threads "Titles kept" / "The current titles already fit these threads."; failure "Failed to regenerate thread title" / "Title generation failed.".
  - Driven: no
  - Source: apps/web/src/components/threadTitleRegenerationToast.ts, apps/server/src/orchestration-v2/ThreadTitleRegenerationService.ts, packages/provider-core/src/server/textGenerationPrompts.ts

- **Thread title instructions** [niche]
  - Settings → Threads → Text generation → Advanced → "Thread title instructions": "Appended to the prompt for new and regenerated thread titles." Placeholder "Keep titles to a few words. Lead with the main subject." When set, these instructions win over the default style rules, including length.
  - Projects can override it.
  - Driven: yes (33-settings-threads-text-generation.png)
  - Source: apps/web/src/components/settings/ThreadTitleInstructionsSettings.tsx, packages/provider-core/src/server/textGenerationPrompts.ts

- **Fork titles** [common]
  - A fork is named "{title} fork" at once and can be retitled later.
  - Driven: yes (27-forked-thread.png)
  - Source: apps/web/src/components/chat/useTimelineRewind.ts

## Accessibility

- **Screen reader announcements** [niche]
  - Settings → Chat → "Screen reader announcements": "Status only" (default), "Status and messages", "Everything". Help: "What a screen reader hears from the open thread: a turn starting, needing you, and ending. Status and messages adds what the agent writes before its last message. Everything adds each step."
  - "Screen reader window title" (default off) starts the window title with the status ("Working", "Needs approval", "Needs your input") and the thread name.
  - Driven: yes (31-settings-chat-activity.png, settings only)
  - Source: apps/web/src/components/chat/turnDetailAnnouncement.ts, apps/web/src/components/settings/SettingsPanels.tsx

## Not covered

- Plan mode end to end: the Codex model never produced a proposed plan, so the plan card and its save dialog are from source only.
- Claude, pi and other providers' tool kinds (Claude's Edit/Write diffs and Task subagents, MCP tool calls, computer use, browser use). Only Codex command, file change, search and web search rows were driven.
- Provider errors, usage limits and retries; the workspace error banner; interrupt and "Run interrupted"; compaction. None could be triggered on demand.
- Attachments, images in replies, the image viewer and drawing, Mermaid, HTML renders, MCP apps, Home Screen widgets.
- Steer, queue and their badges; guest, automation and moved-thread provenance; side chats.
- Hide successful, Hide all and Zen modes were seen as options only, not applied to a thread.
- Read aloud and voice; suggested next prompt; the selection toolbar (Cite, Ask in side chat).
- Mobile and touch layouts, where actions are always visible.
- The composer, sidebar, diff panel and settings belong to other areas of the spec; they appear here only where the transcript hands off to them.

## Completeness check

Items that the [completeness check](README.md#completeness) found in the source and the sections above leave out.

- **Citation comments** [common] — Cited assistant text becomes a chip in the composer that can carry a comment: "Add comment to citation" / "Edit citation comment", an editor "Comment on selected text" (Enter saves, Mod+Enter saves and sends, Shift+Enter newline), "Discard your comment?" / "Keep editing". Clicking the chip opens the source reply; when the reply changed: "The quoted text has changed / Showing the source response. The saved quote is unchanged."; failure "Could not open the cited response". Transcript/composer (cite). — apps/web/src/components/chat/AssistantCitationChip.tsx, AssistantCitationCommentEditor.tsx, AssistantCitationSource.tsx
- **Agent feedback request card** [niche] — When Agent feedback is "When I ask", an agent's report shows as a card in the thread: "Feedback for the <App> team", "Send this report to the <App> team?", "This is everything that leaves your machine. Nothing is sent unless you press Send.", and for read-only viewers "Only someone who can run agents on this machine can send or decline it." (answers via `agentFeedback.answerRequest`, which the specs list without the UI). Transcript (pending requests). — apps/web/src/components/chat/FeedbackRequestCard.tsx
- **Skill instructions popover** [niche] — A skill chip in a sent message opens "View instructions"; empty state "No description is available for this skill." Transcript. — apps/web/src/components/chat/SkillInlineText.tsx
- **SnapShot attachment details** [niche] — A SnapShot attachment opens details with "Copy snapshot" and "Accessibility data" ("No accessibility data", "The app or capture backend did not provide verified accessibility data."). Transcript/composer attachments. — apps/web/src/components/chat/SnapShotAttachmentDetails.tsx
- **Zoomable image controls** [niche] — The expanded image viewer supports pinch, Ctrl+scroll, drag to pan, Enter to toggle zoom, +/- to zoom, 0 to fit (described in its aria label). Expanded media errors: "Reconnect to this environment and open the media again.", "The environment returned an invalid media URL.", "Image copying is unavailable. Use a secure browser connection or save the image." Transcript (media). — apps/web/src/components/chat/ZoomableImage.tsx, ExpandedImagePreview.tsx, apps/web/src/components/media/MediaActions.tsx

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Scroll position restore** [common] — Returning to a thread restores its previous scroll position. (from the 2026-12-17 map; apps/web/src/components/chat/useTimelinePositionRestore.ts, apps/web/src/components/chat/timelineScrollAnchoring.ts)
- **Read-only timeline** [niche] — Guest links and moved threads use the same timeline without fork and reply actions. (from the 2026-12-17 map; apps/web/src/components/chat/ReadOnlyThreadTimeline.tsx, apps/web/src/components/guest/GuestPage.tsx)
- **Inline context chips in user messages** [common] — The sent bubble shows inline chips for files, excerpts, review comments, terminal output, threads and skills. Copying a message keeps the Markdown form of its chips. (from the 2026-12-17 map; apps/web/src/components/chat/UserMessageContextChips.tsx, apps/web/src/components/chat/MessageCopyButton.tsx (data-markdown-copy))
- **Rewind needs provider support** [common] — Edit from here is blocked when the provider cannot roll back the conversation. (from the 2026-12-17 map; apps/web/src/components/chat/useTimelineRewind.ts)
- **Streaming render and text direction** [niche] — Streaming replies split into finished blocks and a live tail so only the tail re-renders. Mixed-direction (RTL) text renders per block with bidi direction. (from the 2026-12-17 map; apps/web/src/components/chat/markdownStreamBlocks.ts, apps/web/src/textDirection.ts)
- **Mermaid code toggle** [niche] — A Mermaid diagram has a toggle between the diagram and its code. (from the 2026-12-17 map; apps/web/src/components/chat/MarkdownMermaidCodeBlock.tsx)
- **File link to turn diff** [common] — A link to a file that a turn changed opens that turn's diff. (from the 2026-12-17 map; apps/web/src/components/ChatMarkdown.tsx (resolveOpenInDiff))
- **Thread, PR and issue link chips** [common] — Links to threads render as thread chips. PR and issue links get previews. (from the 2026-12-17 map; apps/web/src/components/chat/MarkdownThreadLink.tsx, apps/web/src/components/chat/MarkdownExternalLink.tsx)
- **Collapsible details** [niche] — `<details>` blocks in replies render collapsible. (from the 2026-12-17 map; apps/web/src/components/chat/MarkdownDetails.tsx)
- **No per-message regenerate** [common] — There is no retry or regenerate button on replies. Retry exists only for failures (usage limit, failed setup, failed loads). (from the 2026-12-17 map)
- **Read-aloud word highlighting** [niche] — Read aloud highlights the current word, and clicking a word jumps playback there. (from the 2026-12-17 map; apps/web/src/components/chat/ReadAloudBar.tsx, apps/web/src/speech/)
- **Thought preview** [niche] — A finished reasoning row shows a one-line preview of the thought before expanding. (from the 2026-12-17 map; apps/web/src/components/chat/TimelineWorkEntryRow.logic.ts (thoughtPreviewMarkdown))
- **Viewed images stay visible** [niche] — Images the agent opened stay visible as thumbnails even when their work group is collapsed. (from the 2026-12-17 map; ViewedImagesTimelineRow)
- **Workflow opening block** [niche] — A thread started by a workflow shows a workflow opening block in the timeline. (from the 2026-12-17 map; apps/web/src/components/chat/WorkflowOpeningBlock.tsx)
- **Implement plan prompt** [common] — Implementing a proposed plan sends a prompt prefixed "PLEASE IMPLEMENT THIS PLAN:". (from the 2026-12-17 map; apps/web/src/components/chat/composerPromptHistory.ts)
- **Secret request card** [niche] — An agent's request for a secret shows a card with "Save securely". (from the 2026-12-17 map; apps/web/src/components/chat/SecretRequestCard.tsx)
- **Question panel keeps the draft** [common] — Text typed in the composer before a question arrives is set aside and restored after the answer. (from the 2026-12-17 map; apps/web/src/components/chat/ComposerPendingUserInputPanel.tsx)
- **"Now" status strip extras** [niche] — The thread's status strip also shows the active goal objective and a side chat that is waiting. (from the 2026-12-17 map; apps/web/src/components/chat/ThreadNow.tsx, apps/web/src/components/chat/ThreadActivityBanners.tsx)
- **Settled and snoozed status line** [niche] — A settled thread shows "Settled 2h ago · Un-settle"; a snoozed one shows "Snoozed · Wake now". (from the 2026-12-17 map; apps/web/src/components/chat/ThreadStatusLine.tsx, apps/web/src/components/chat/useThreadLifecycle.tsx)
- **No per-message usage** [niche] — The transcript shows no per-message token or cost figures. Cost lives only on the Usage page. (from the 2026-12-17 map)
- **Agent secret request card** [common] — An agent shows a private secret card. The user saves a value, fills fields, declines, or answers with a 1Password reference. Values sit behind one-use refs and never enter transcripts. Pasted keys are moved to owner-only files. (from the 2026-12-17 map; packages/contracts/src/secretRequest.ts, apps/server/src/secrets/SecretRequests.ts)
- **MCP elicitation requests** [niche] — Approvals also cover MCP elicitation, rendered as forms (Codex MCP elicitation, ACP elicitation forms). (from the 2026-12-17 map; S/provider/CodexMcpElicitation.ts, packages/provider-acp/src/server/elicitationForm.ts)
