# the reference app feature map: thread / transcript view (apps/web/src)

Paths are relative to `apps/web/src`. "chat/" = `components/chat/`.
Centrality: [core] = every-thread, high-traffic; [common] = regularly hit; [niche] = special-case / provider- or platform-specific.

## 1. Timeline structure and navigation

- **Virtualized message timeline** [core] — scroll a thread's full transcript. LegendList virtual list; rows derived by `deriveMessagesTimelineRows` into kinds: message, assistant-meta, work, work-live, working, thinking, work-toggle, viewed-images, turn-fold, attempt-fold, context-compaction, proposed-plan, html-render, mcp-app, sent-message, event, worktree-setup, home-widget. Empty state "No messages yet". Files: chat/MessagesTimeline.tsx, chat/MessagesTimeline.logic.ts, chat/useTimelineRows.ts, chat/timelineRowContext.ts, session-logic.ts (`deriveTimelineEntriesFromVisibleTurnItems`).
- **Auto-follow + scroll-to-end** [core] — timeline sticks to the bottom while streaming; "Scroll to end" button when scrolled away; position restored when returning to a thread. chat/useTimelineFollow.ts, chat/TimelineOverlays.tsx (ScrollToEndButton), chat/useTimelinePositionRestore.ts, chat/timelineScrollAnchoring.ts.
- **Paged history** [common] — "Load earlier turns" / "Load skipped items" buttons for long threads (history gaps). MessagesTimelineHistoryControls in chat/MessagesTimeline.tsx.
- **Turn folding ("Worked for 3m")** [core] — each finished turn's tool/thinking rows collapse into a single "Worked for <duration>" row (or "You stopped after <d>"); click to expand. Final assistant reply stays visible. `deriveTurnFolds` in MessagesTimeline.logic.ts (~L1570); onToggleTurnFold.
- **Superseded attempt fold** [niche] — a retried run's earlier attempt collapses to "Superseded attempt". attempt-fold rows, MessagesTimeline.logic.ts.
- **Turn navigation** [common] — previous/next user-turn buttons plus shortcuts `thread.previousTurn` / `thread.nextTurn`. TimelineTurnNavigation (chat/MessagesTimeline.tsx), chat/useChatShortcuts.ts.
- **Timeline minimap** [common] — a gutter strip of marks, one per user message; hover shows "Jump to message: <text>", click jumps. chat/TimelineMinimap.tsx, chat/timelineMinimapItems.ts, chat/timelineMinimapWheel.ts.
- **Find in thread** [common] — Cmd-F bar to search transcript text with prev/next match highlights, including inside collapsed rows. chat/ThreadFindBar.tsx, chat/useThreadFind.ts, chat/threadFindHighlights.ts, chat/threadFindStore.ts, chat/useThreadFindNavigation.ts.
- **Timestamps** [core] — day-aware time on messages, full timestamp in a tooltip; format is a setting. chat/TimelineRowParts.tsx (TimelineRowTimestamp), timestampFormat.ts.
- **Screen-reader announcements** [niche] — turn progress, the latest tool, and the finished reply are announced to a live region. chat/ThreadActivityAnnouncer.tsx, chat/turnDetailAnnouncement.ts.
- **Read-only / guest timeline** [niche] — the same timeline without fork/reply actions, for shared guest links and moved threads. chat/ReadOnlyThreadTimeline.tsx, components/guest/GuestPage.tsx.

## 2. User messages

- **User message bubble** [core] — the prompt rendered as markdown, with inline context chips (files, excerpts, review comments, terminal output, threads, skills), image/file attachments, and pasted-text cards. Long messages fold with "Show full message" / "Show less". chat/TimelineUserMessageRow.tsx, chat/UserMessageContextChips.tsx, chat/UserMessageReviewCommentCard.tsx, chat/TimelineUserMessageRow.logic.ts.
- **Copy message / copy prompt link** [core] — hover action that copies the prompt; copying keeps the markdown form of chips (`data-markdown-copy`). "Copy prompt link" copies a deep link. chat/MessageCopyButton.tsx, promptLinks/copyPromptLink.
- **Edit from here (rewind)** [core] — on a user message: confirm dialog "Edit from here?" with options "Revert files too" / "Revert repositories too" or "Revert and keep changes". Rolls the conversation back to the checkpoint before that turn, optionally restores files, and puts the prompt and attachments back in the composer. Blocked while running or when the provider cannot roll back. chat/useTimelineRewind.ts, chat/ChatOverlayHosts.tsx (RevertConfirmHost), chat/chatViewSend.ts (rewindToMessage), `deriveRevertTurnCountByUserMessageId` (MessagesTimeline.logic.ts).
- **Steer labels** [common] — messages sent mid-turn show "Steered the active turn" / "Steer · waiting to be read" / "Originally queued, then promoted". TimelineUserMessageRow.tsx.
- **Image attachment preview** [common] — click a thumbnail to open a lightbox with prev/next, draw-on-image annotation, and "Add to chat". chat/ExpandedImageDialog.tsx, chat/ImageAnnotationOverlay.tsx, chat/ZoomableImage.tsx.
- **Optimistic send state** [core] — a "Sending…" state on the message before the server acknowledges it. chat/optimisticUserMessages.ts.
- **Automation / guest / moved-thread provenance** [niche] — badges such as "Sent by the reference app", "Open automation", "(guest)", and "Thread moved from…". TimelineUserMessageRow.tsx.

## 3. Assistant messages and markdown

- **Streaming assistant markdown** [core] — incremental rendering: the text is split into finished blocks and a live tail so only the tail re-renders; GFM, syntax-highlighted code (Shiki), KaTeX math (a setting), and bidi text direction. components/ChatMarkdown.tsx, chat/markdownStreamBlocks.ts, chat/markdownIslands.ts, chat/markdownRenderer.ts, markdown/wordsHast.ts.
- **Code blocks** [core] — copy, wrap toggle, language label, and "Run in terminal" for shell blocks. chat/MarkdownCodeBlock.tsx, chat/MarkdownCodeBlock.logic.ts.
- **Tables** [common] — copy as Markdown, CSV, HTML, "for chat apps", or PNG. chat/MarkdownTable.tsx, chat/tablePng.ts, markdown-clipboard.ts.
- **Mermaid diagrams** [common] — rendered diagram with a code/diagram toggle and expand. chat/MermaidDiagram.tsx, chat/MarkdownMermaidCodeBlock.tsx.
- **GitHub alerts and "★ Insight" callouts** [common] — Note/Tip/Important/Warning/Caution blocks and insight boxes. ChatMarkdown.tsx (GITHUB_ALERT_PRESENTATIONS, renderInsights).
- **File link chips** [core] — paths in replies become chips that open the file preview, open in an editor, reveal, copy the relative or full path, or "Open diff". A link to a file changed in a turn jumps to that turn's diff. chat/MarkdownFileLink.tsx, ChatMarkdown.tsx (resolveOpenInDiff), markdown-links.ts.
- **Thread, PR, issue, and external links** [common] — thread links become chips; PR and issue links get previews. chat/MarkdownThreadLink.tsx, chat/MarkdownExternalLink.tsx.
- **Inline media** [common] — images, video, and audio referenced in replies; click to expand. chat/ChatMarkdownMedia.tsx.
- **Task-list checkboxes, `<details>`, skill chips, markdown preview fences** [niche] — "Toggle task" checkboxes, collapsible details, skill popovers, and a rendered/source toggle for markdown fences. ChatMarkdown.tsx, chat/MarkdownDetails.tsx, chat/SkillInlineText.tsx.
- **Artifact templates** [niche] — a "Use template" card in a reply. ChatMarkdown.tsx (CodexArtifactTemplateCard).
- **HTML renders and MCP apps inline** [niche] — sandboxed iframes for HTML the agent published and for MCP app UIs, with a full-screen/zoom dialog. chat/HtmlRenderFrame.tsx, chat/HtmlRenderDialog.tsx, chat/McpAppFrame.tsx.
- **(empty response) / interrupted badge** [common] — a placeholder for empty replies and a status pill (for example "interrupted"). TimelineAssistantRows.tsx (AssistantStatusBadge).

## 4. Message actions (assistant)

- **Copy response** [core] — copy button in the hover footer; hidden while the reply streams. MessageCopyButton.tsx, `resolveAssistantMessageCopyState`.
- **Fork from this response** [common] — creates a new thread "<title> fork" from this run and navigates to it; shown only when the provider supports forking. TimelineAssistantRows.tsx (AssistantForkButton), useTimelineRewind.ts (onForkFromRun → threadEnvironment.forkFromRun).
- **Reply to this response** [common] — adds a citation card for this reply to the composer. TimelineAssistantRows.tsx (AssistantReplyButton), lib/composerContextRecords.ts.
- **Selection toolbar** [common] — select reply text to get "Cite selection in composer", "Ask in side chat", or "Read from here"; citation chips link back to the cited text and can carry comments. chat/AssistantSelectionToolbar.tsx, chat/AssistantCitationChip.tsx, chat/AssistantCitationSource.tsx, chat/AssistantCitationCommentEditor.tsx, lib/assistantTextSelection.ts.
- **Read aloud** [niche] — text-to-speech for a reply with word highlighting; click a word to jump. chat/ReadAloudButton.tsx, chat/ReadAloudBar.tsx, speech/readAloud*.ts.
- **No retry/regenerate button.** Retry exists only for failures (usage limit, failed setup, failed loads), not as a per-message regenerate.

## 5. Tool calls, work log, thinking

- **Live work rows** [core] — while running: "Working for <timer>" row, a live current-tool row, and a "Thinking" shimmer. chat/TimelineWorkGroupRows.tsx (WorkingTimelineRow, LiveWorkEntryTimelineRow, ThinkingTimelineRow), TimelineRowParts.tsx (ActivityShimmerOverlay).
- **Tool call groups** [core] — consecutive tool calls collapse into a summary row ("Read 5 files, ran 2 commands") with an icon and failure tint; expand to list entries. work-toggle rows, chat/TimelineWorkGroupRows.tsx, chat/WorkLog.tsx, chat/TimelineWorkEntryRow.logic.ts (toolGroupSummaryIconName).
- **Tool call row + inspector** [core] — click an entry to expand details: tool input JSON, raw command, changed files, streamed command output (resizable, "Earlier output not shown"), file read excerpts with line ranges, file/web search results, output images, and the exit code. chat/TimelineWorkEntryRow.tsx, chat/V2ItemInspector.tsx, chat/CommandOutputPanel.tsx, chat/ShellCommandBlock.tsx, chat/FileReadResult.tsx, chat/FileSearchResults.tsx, chat/TimelineToolActivityIcon.tsx.
- **Per-tool-call diff** [common] — "Open diff" on a file_change entry opens the diff panel scoped to that tool call; shows +/- counts. V2ItemInspector.tsx (onOpenToolDiff), lib/toolCallDiff.ts, chat/DiffStatLabel.tsx.
- **Failed tool calls** [common] — red icon and "Tool call failed" label; usage-limit failures show "Retry". TimelineWorkEntryRow.tsx.
- **Thinking / reasoning** [core] — reasoning items show as "Thought" with a one-line preview; expand to stream the full reasoning markdown. TimelineWorkEntryRow.tsx (ReasoningTraceContent), TimelineWorkEntryRow.logic.ts (thoughtPreviewMarkdown).
- **Viewed images** [niche] — images the agent opened stay visible as thumbnails even when the group is collapsed. ViewedImagesTimelineRow.
- **Tool call visibility setting** [common] — Show all / Hide successful / Hide all / Zen. components/settings/SettingsPanels.tsx (ToolCallVisibilityRow), applied in MessagesTimeline.logic.ts.
- **Subagent / side-chat / workflow rows** [common] — child-thread cards ("Subagent · Needs approval/input", "Open subagent"), "Read thread …" rows, the workflow opening block, and fork/new-session/handoff lifecycle rows. chat/V2LifecycleRow.tsx, chat/WorkflowOpeningBlock.tsx, chat/ProviderSubagentBar.tsx, chat/ThreadSubagentsPanel.tsx, chat/SideThreadPane.tsx.
- **Context compaction divider** [common] — "Context compacted <before> → <after> tokens", "Compacting for <timer>", and failure state. context-compaction row, MessagesTimeline.tsx (~L2275), chat/compaction.logic.ts.

## 6. Plans and to-dos

- **Proposed plan card** [common] — a plan-mode output card: collapsible markdown preview with copy, "Download as markdown", and "Save to workspace" (prompts for a relative path). chat/ProposedPlanCard.tsx, proposedPlan.ts. Implementing the plan sends a prompt prefixed "PLEASE IMPLEMENT THIS PLAN:" (composerPromptHistory.ts).
- **Agent task list (to-dos)** [common] — the latest `to-do_list` plan appears in thread details as "Tasks n/m" with Pending/Running/Completed steps; collapsed, it shows the current step. to-do_list items also show in the timeline inspector. chat/ThreadDetailsTasks.tsx, session-logic.ts (findLatestTaskList), chat/ThreadDetailsPanel.tsx.

## 7. Diffs, checkpoints, review

- **Diff panel (right panel)** [core] — scopes: Latest turn, Turn N (checkpoint diff), Tool call, Uncommitted, Branch vs base ref (ref picker, remote refs), and Commits. Stacked/split layout, line wrap, whitespace toggle, hide test files, file tree, expand/collapse all, per-repository sections, size-limit notices, and refresh. components/DiffPanel.tsx, diffPanelStore.ts, components/diffs/*, lib/diffRendering.ts, lib/turnDiffTree.ts, DiffWorkerPoolProvider.tsx.
- **Checkpoints** [core, mostly invisible] — the server captures a checkpoint per turn; turn diff summaries drive the Turn-N diffs, the edit-from-here revert, and file-link-to-diff. ChatView.tsx (useThreadCheckpointSummaries, hasThreadStartCheckpoint), client-runtime thread-checkpoints.
- **Inline review comments on diffs** [common] — select lines in a diff (or a file preview) to add a comment ("Comment on lines …", shortcut to send); comments attach to the composer as review-comment context and appear as cards in the sent message. components/diffs/DiffCommentAnnotation.tsx, components/diffs/AnnotatableCodeView.tsx, reviewCommentContext.ts, chat/UserMessageReviewCommentCard.tsx.
- **File path copy / open from diff** [common] — components/DiffFilePathCopyButton.tsx, diffFileActions.ts.
- **Undo for thread actions** [niche, sidebar-adjacent] — undo toast for archive and similar actions (not transcript undo). hooks/showThreadUndoNotice.ts.

## 8. Approvals and permission UI

- **Pending approval in the composer** [core] — command, file change, file read, and app permission approvals render as a composer banner with Decline / Approve, plus a "…" menu (Cancel, "Always allow this session", project-scoped allow). Provider-supplied options and warnings are supported. chat/ComposerPendingApprovalActions.tsx, chat/TimelinePendingApprovalRow.tsx, chat/ApprovalText.tsx, chat/usePendingThreadRequests.ts, session-logic.ts (derivePendingApprovals).
- **Child-thread approvals** [common] — approve a subagent's request from the parent ("Approval needed from <child>"). chat/ChildThreadApprovals.tsx.
- **Runtime mode (permission level)** [core] — Supervised / Auto-accept edits / Full access, chosen in the composer; can be limited by org policy. chat/runtimeModeConfig.ts, state/runtimeModeLimits.ts.
- **Other agent request cards** [niche] — secret request ("Save securely"), MCP sign-in, link-a-machine, move-thread handoff, and feedback report consent. chat/SecretRequestCard.tsx, chat/McpSignInCard.tsx, chat/LinkRequestCard.tsx, chat/HandoffRequestCard.tsx, chat/FeedbackRequestCard.tsx.

## 9. User input requests (agent asks questions)

- **Question panel** [common] — replaces the composer top: one or more questions with single- or multi-select options (number-key shortcuts, auto-advance), a custom typed answer that uses the composer, Previous/Next/"Submit answers", collapse, and "Dismiss question without answering". Text typed earlier is set aside and restored afterwards. Answered questions show as history in the timeline. chat/ComposerPendingUserInputPanel.tsx, pendingUserInput.ts, chat/usePendingThreadRequests.ts, ComposerPrimaryActions.tsx, TimelineWorkEntryRow.tsx (QuestionAnswerHistory).

## 10. Run status, stop, errors, timing, usage

- **Stop / interrupt** [core] — the send button becomes Stop (Esc / shortcut); "Stopping…" then "Agent not responding to Stop" → "Force stop". chat/ComposerPrimaryActions.tsx, chat/ThreadActivityBanners.tsx (runStopNowItem), chat/useForceStopThread.ts, useChatShortcuts.ts (`thread.stop`).
- **Queue vs steer** [core] — while running, a new message either steers the turn or queues; queued messages can be edited, sent now, or removed. chat/QueuedRunsControl.tsx, chat/useQueuedRunEdit.ts, ComposerPrimaryActions.tsx.
- **"Now" status strip** [common] — running/waiting background work, "Waiting on you" (approval/question), goal objective, side chat waiting, and branch mismatch with "Restore branch". chat/ThreadNow.tsx, chat/ThreadActivityBanners.tsx, chat/BackgroundWorkDetails.tsx.
- **Elapsed timers** [core] — the live "Working for" timer, "Worked for <d>" on folds, and subagent durations. chat/AgentElapsed.tsx, TimelineWorkGroupRows.tsx (WorkingTimer), @ref/shared/orchestrationTiming.
- **Error banner** [common] — dismissible thread error (provider errors, revert/fork failures) with "Copy request for admin" for usage limits. chat/ThreadErrorBanner.tsx, chat/ChatBannerLane.tsx, chat/ComposerBannerStack.tsx.
- **Usage-limit recovery** [common] — "Usage limit reached" with "Resume at reset" (auto-resume), "Resume now", and "Snooze until reset". chat/UsageLimitRecoveryBanner.tsx, chat/ComposerUsageLimits.tsx.
- **Provider status banner** [common] — provider not installed, not signed in, broken version, or no models, with Refresh. chat/ProviderStatusBanner.tsx.
- **Context window + token usage** [common] — thread details show the context window % used, "X of Y tokens", input (cached) / output tokens, and rate-limit windows (% left, resets in, pace). There is no per-message token or cost display in the transcript; cost lives on the separate Usage page. chat/ThreadDetailsUsage.tsx, chat/ThreadDetailsUsage.logic.ts, lib/contextWindow.ts, components/usage/*.
- **Compact before send** [niche] — the send button offers "Compact and send" when the context is large. ComposerPrimaryActions.tsx.
- **Settled / snoozed status** [niche] — "Settled 2h ago · Un-settle" and "Snoozed · Wake now" lines. chat/ThreadStatusLine.tsx, chat/useThreadLifecycle.tsx.
- **Worktree setup progress row** [common] — setup steps, cancel, "work locally", and open the setup terminal. chat/WorktreeSetupCard.tsx, worktree-setup row.

## Most central vs niche (summary)
Core: the virtualized timeline with auto-follow, streaming markdown with code blocks and file chips, collapsible tool-call groups with an inspector, thinking rows, turn folds with "Worked for", copy, edit-from-here (rewind to checkpoint), the diff panel (turn, latest, uncommitted, branch), composer approvals, stop/steer/queue, and live timers.
Common: fork, reply/cite, find, minimap, turn navigation, the plan card, the task list, the question panel, review comments on diffs, compaction dividers, context window usage, error and usage-limit banners, subagent rows.
Niche: read aloud, HTML/MCP app frames, artifact templates, home widget, secret/link/handoff/feedback cards, guest view, superseded attempts, settled/snooze.
