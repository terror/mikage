# Git

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/git/

Conventions: `<cli>` is the reference app's CLI and its name in branch prefixes, refs and config file names (`<cli>.json`). `<app>` is the same name in storage keys. `<home>` is its home folder. `<account>` is a signed-in host login. "mod" is ⌘ on macOS and Ctrl elsewhere. Copy in double quotes is exact. "Observed" lines record what the running app showed; the rest comes from the v0.1.17 source.

## Worktrees and workspace modes

- **Workspace mode selector (composer context strip)** [core] — Git-backed projects show a workspace control below the composer on a new thread. Its menu is titled "Workspace" and has three items:
  - "Current checkout" (folder icon). When the draft already points at a worktree, this item reads "Current worktree".
  - "New worktree" (folder-git icon).
  - "Previous worktree", which appears only when one is available.
  The trigger's aria-label is "Workspace". The tooltip shows the current label plus " · <shortcut>". Shortcut: `mod+shift+x`, command `composer.workspace`, active when `!terminalFocus`. In Keybindings settings it is listed as "Composer: Workspace".
  - When the mode is locked (a started thread, or a thread already in a worktree), the control becomes a plain label: the worktree folder's basename, or "New worktree", or "Local checkout". Its tooltip is the full worktree path.
  - The strip shows only on a new thread, unless Settings → Appearance → "Composer context" is on ("Keep branch and worktree controls below the composer after a thread starts.", key `persistComposerContextStrip`).
  - Modes are offered only when the project is not the no-project scratch project and is either a Git repo or tracks Git repositories.
  - In the thread details panel the same choice is a radio group under "Workspace". Its details item is labelled "Local checkout or worktree".
  - Platforms: web, desktop, mobile (mobile has the "Switches to a new worktree" control).
  - Observed: menu title "Workspace", items "Current checkout" and "New worktree" (no previous worktree existed). In New worktree mode the branch trigger read "From main (remote)" (05).
  - Driven: yes (01-draft-thread-details.png, 02-workspace-mode-picker.png, 05-new-worktree-mode.png)
  - Source: apps/web/src/components/BranchToolbarEnvModeSelector.tsx, apps/web/src/components/BranchToolbar.logic.ts, apps/web/src/components/BranchToolbar.tsx, packages/shared/src/keybindings.ts

- **Reuse previous worktree** [common] — On a new draft, the workspace menu offers "Previous worktree". Its row has a history icon and the branch underneath, middle-truncated. The plain label is "Previous worktree (<branch>)", or "Previous worktree" when there is no branch.
  - The seed is the most recently updated non-archived thread in the same project and environment that has a worktree path different from the current one.
  - Picking it sets the draft's branch and worktree path and sets the mode to worktree. The new thread then runs inside that existing worktree; no new checkout is made.
  - Shortcut: `mod+shift+l`, command `composer.previousWorktree` (`!terminalFocus`), listed as "Composer: Previous Worktree". It applies the reuse directly and refocuses the composer. Key repeats are ignored.
  - Not offered for started threads, locked modes, or multi-model sends.
  - The user docs mention a branch-toolbar item "New thread in this worktree". No such string exists in the v0.1.17 web code; reuse happens through this item or the branch picker (see "Branch picker").
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/PreviousWorktreeItemContent.tsx, apps/web/src/components/BranchToolbar.tsx (onUsePreviousWorktree), apps/web/src/components/chat/composerShortcuts.ts

- **Default workspace mode for new threads** [common] — Settings → Threads has a "Workspace" row (search item "New threads") with options "Current checkout" and "New worktree". Select aria-label: "Default workspace".
  - Description at environment scope: "Where new threads start. Projects and their <cli>.json can override it." At project scope: "Where new threads in this project start."
  - Reset aria-label: "Reset default workspace to default". Shows "Mixed" when targets differ and "Unavailable" when no environment is connected.
  - Resolution order: project override → environment `defaultThreadEnvMode` (null means inherit) → `<cli>.json` `defaultThreadEnvMode` (`"local"`/`"worktree"`) → built-in `"local"`.
  - Background start (`Cmd/Ctrl+Enter` on a new thread) opens the next draft with the same workspace mode and base branch.
  - Driven: yes (59-settings-threads.png). Default observed: "Current checkout"
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx, packages/contracts/src/settings.ts, packages/contracts/src/<cli>ProjectFile.ts

- **Base branch for a new worktree (branch picker in worktree mode)** [core] — In "New worktree" mode the branch trigger reads "From <branch>", or "From <branch> (remote)" when start-from-remote is on and the branch is local. With nothing chosen it reads "Select ref".
  - The default base is the repo's default ref, else the current ref. During a clone (unborn HEAD) there is no default.
  - The picker has a search box ("Search refs...") and loads "Loading refs..." / "Loading more refs...". The empty state is "No refs found." Long lists show "Showing N of M refs".
  - Ref badges: "current", "worktree" (checked out in another worktree), "remote", "default".
  - Footer switch: "Start from remote" (aria-label "Start worktree from remote"). Tooltip: "Uses the latest commit of the base branch’s tracked remote branch, even if its name differs. Otherwise uses the same-named branch on origin. Uses your local branch if that remote branch is missing."
  - Sending in worktree mode without a base fails with "Select a base branch before sending in New worktree mode." Mobile shows "Choose a base branch before creating a worktree."
  - Shortcut `mod+shift+g` (`composer.branch`) opens the picker.
  - For a new-worktree draft, the picker chooses the base branch without checking it out. The default is the default ref, else the current ref.
  - The footer switch "Start from remote" (aria "Start worktree from remote") is on by default. Tooltip: "Uses the latest commit of the base branch's tracked remote branch, even if its name differs. Otherwise uses the same-named branch on origin. Uses your local branch if that remote branch is missing."
  - Picking a remote base keeps the environment on "Auto"; picking a local branch pins the machine.
  - With multi-repo selection the strip shows "Each repository starts from its own default branch" or "Repositories start from {branch} where they have it".
  - Observed: the picker has a "Start from remote" switch, on by default (06).
  - Driven: yes (05-new-worktree-mode.png, 06-worktree-base-branch-picker.png)
  - Source: apps/web/src/components/BranchPicker.tsx, apps/web/src/components/BranchToolbarBranchSelector.tsx, apps/web/src/components/BranchToolbar.logic.ts, apps/web/src/components/chat/useComposerSend.ts, apps/web/src/components/BranchToolbar.tsx

- **WorktreeBaseBranchPicker (standalone)** [niche] — A reusable outline button with a branch icon, a middle-truncated label ("From <branch>" or "From <branch> (remote)") and a chevron. It is used in Settings → Scheduled tasks when "Workspace" is "Create a new worktree". The other workspace options there are "Use the project checkout" and "Use a specific checkout" (field "Checkout path", placeholder "/path/to/checkout").
  - It includes the same "Start from remote" switch. It is disabled while saving or offline, or when there is no project cwd.
  - It re-reads refs when its status stream's first snapshot arrives, and uses paginated search.
  - Test intent: it does not offer a retained ref that doesn't match while a search is pending.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/WorktreeBaseBranchPicker.tsx, apps/web/src/components/settings/ScheduledTasksSettings.tsx, apps/web/src/components/WorktreeBaseBranchPicker.browser.test.tsx

- **Start new worktrees from remote (setting)** [common] — Settings → Worktrees → "Creation" → "Start from remote". It uses the same description text as the tooltip above.
  - Switch aria-label "Start new worktrees from remote by default". Reset aria-label "Reset new worktrees start from remote to default".
  - Key `newWorktreesStartFromOrigin`, default `true`. Project-overridable.
  - When on, setup shows a "Fetch base branch" stage. If the requested base doesn't resolve, the server falls back to the remote default branch (it fetches it) and updates the base shown in the setup card.
  - Driven: yes (55-settings-worktrees.png)
  - Source: apps/web/src/components/settings/WorktreesSettings.tsx, apps/server/src/orchestration-v2/ThreadLaunchService.ts

- **Multi-repo selection for a new worktree (WorktreeRepositoriesControl)** [common] — Shown in the context strip when a new draft in worktree mode belongs to a project with tracked folders.
  - The trigger label is one of "Repositories" (while loading), "Choose repositories" (shown in warning color when a choice is required), "No repositories", "All repositories", or "N repository/repositories". aria-label: "Repositories in the new worktree: <selection>".
  - The menu group label is "Each gets its own worktree on the thread's branch", or "Choose the repositories this thread works on" when a choice is required. Items are checkboxes showing the name and a relative-path detail.
  - A filter ("Filter repositories") appears when there are more than 8 choices. Its empty state is "No repositories match".
  - Footer items: "Select all" and "Select none".
  - Plain (non-repo) project folders also get a base-branch field: group label "Start from this branch where a repository has it", placeholder "Each repository's default branch", aria-label "Base branch".
  - The strip then reads "Each repository starts from its own default branch" or "Repositories start from <branch> where they have it".
  - Default: all repos are selected when there are 8 or fewer (`TASK_FOLDER_DEFAULT_REPOSITORIES_MAX = 8`); none above 8. Repos with no commits are excluded.
  - The choice and the base branch are remembered per project in device-local storage.
  - Server refusal when nothing would be checked out: "The project tracks N repositories, more than the 8 a worktree gets by default, so the worktree would hold none of them." or "None of the project's repositories can get a worktree, so the worktree would hold none of them."
  - Files outside repos in a plain folder are linked (shared), not copied. Repos that fail optional checkout produce a checkout-stage warning ending "Continued without it/them."
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/WorktreeRepositoriesControl.tsx, packages/client-runtime/src/state/threadRepositories.ts, apps/web/src/worktreeRepositoryChoiceStore.ts, apps/server/src/workspace/TaskFolders.ts

- **Adding repositories to a running worktree thread** [niche] — In thread details, the repository sections have a row "Other repositories...". While a worktree is being added it reads "Adding a worktree of <name>...". Failure toast: "Could not add <name>".
  - Empty states: "Repositories appear here once this thread changes them." (no task folder) and "This thread has no repository worktrees yet."
  - RPC `workspace.addTaskFolderRepository`. Mobile uses the Git sheet ("Add a worktree of a tracked repository").
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/chat/ThreadRepositorySections.tsx

- **Worktree creation and location** [core] — New worktrees go in `<worktreesDir>/<repo>/<branch>` (exactly two path segments under a managed root). The default directory is `<home>/.<cli>/worktrees`.
  - Settings → Worktrees → "Creation" → "Worktree location". Environment scope only; not shown at project scope.
  - Description: "Folder where new worktrees are created, on any drive, such as D:\\worktrees or ~/worktrees. Existing worktrees stay where they are. Leave empty to use the <product> home folder."
  - Placeholder "Default" (or "Mixed"). Reset aria-label "Reset worktree location to default". Pasted paths are normalized and `~` is expanded.
  - Relative paths and filesystem roots are rejected and fall back to the default.
  - Old locations are kept in `previousWorktreesDirectories`, so cleanup and recreation still cover them.
  - Hidden when a connected environment lacks the `worktreesDirectory` capability.
  - Observed: the folder was `<home>/worktrees/<repo>/<cli>-<8 hex>-<16 hex>`, named from the temporary branch, not from the final branch.
  - Driven: yes (22-worktree-thread-starting.png, 55-settings-worktrees.png)
  - Source: apps/web/src/components/settings/StorageSettings.tsx (WorktreesDirectoryRow), apps/server/src/worktreesDirectory.ts, apps/server/src/config.ts

- **Branch naming settings** [common] — Settings → Worktrees → "Branches" → "Worktree branch naming". Environment-only in search. Description: "Choose how new worktree branches are named from your first message."
  - Options: "Static prefix" (default), "Semantic prefix", "Custom instructions". Reset aria-label "Reset branch naming to default".
  - Semantic status text: "The model chooses a prefix that describes the work, such as feat/add-search, fix/login-timeout, or refactor/auth."
  - Static adds a "Branch prefix" input: "For example, <cli> or <cli>/ produces <cli>/add-search. Leave empty for no prefix." Placeholder "No prefix". Default prefix `<cli>`. Each prefix segment is sanitized to `[a-zA-Z0-9_-]`.
  - Custom adds a "Branch naming instructions" textarea: "Appended to the naming prompt. The model returns the complete branch name; no prefix or suffix is added." Placeholder "Use julius/ followed by the issue ID and a short description." When mixed: "Mixed. Enter instructions to apply to all selected targets."
  - Generated fragments are lowercased, diacritics folded, and limited to `[a-z0-9/_-]`, max 64 chars, falling back to `update`.
  - Generation uses the text-generation model (or the source-control writer model), with a 20-second timeout.
  - Observed: "Worktree branch naming" default "Static prefix"; "Branch prefix" field "<cli>", "For example, <cli> or <cli>/ produces <cli>/add-search. Leave empty for no prefix."
  - Driven: yes (55-settings-worktrees-3.png)
  - Source: apps/web/src/components/settings/BranchNamingSettings.tsx, packages/shared/src/git.ts, apps/server/src/orchestration-v2/ThreadLaunchService.ts

- **Temporary branch names, rename, and collisions** [common] — A new worktree first gets a temporary branch `<cli>/<8 hex>`. With the static or custom modes the temporary name is formatted through the prefix.
  - Branch-name generation starts in parallel with fetch, checkout and setup. The rename finishes before the agent starts.
  - If any parent ref exists (for example a branch named `<cli>`), the temporary name is flattened to `<cli>-<hex>`.
  - Renames pick a free name with a numeric suffix (for example `-2`) under a lock, so parallel launches don't collide. Custom mode uses the exact name.
  - If generation or rename fails, the branch keeps its temporary name. A timeline item "Branch not renamed" reads "Could not rename the worktree branch, so it stays <branch>. <error>".
  - Other threads sharing the worktree on the old name are renamed too.
  - Explicit names fail with: `Branch "<b>" already exists in project "<p>".`, `Branch "<b>" cannot be created in project "<p>": branch "<c>" exists.`, and `Base ref "<ref>" does not resolve to a commit in project "<p>" (<root>).`
  - Legacy temporary patterns `<app>/<hex>` and `<app>/<uuid>` are also treated as temporary.
  - Observed: the worktree started on `<cli>/1b5f7521` and was renamed to `<cli>/add-notes-update-readme` after the first turn. The folder `<home>/worktrees/demo/<cli>-1b5f7521-4216f2bd2bd4151e` kept its temporary name.
  - Driven: yes (22-worktree-thread-starting.png, 23-worktree-turn-complete.png, 24-worktree-thread-details.png)
  - Source: packages/shared/src/git.ts, apps/server/src/orchestration-v2/ThreadLaunchService.ts, apps/server/src/vcs/GitVcsDriverCore.ts (renameBranch)

- **Submodules setting** [common] — Settings → Worktrees → "Creation" → Advanced → "Submodules". Select aria-label "Worktree submodules". Options "Recursive", "Top level only", "Skip".
  - Descriptions: "How new worktrees populate git submodules. Projects and their <cli>.json can override it." / "How new worktrees in this project populate git submodules."
  - Key `worktreeSubmodules`, default null (inherit). `<cli>.json` `worktreeSubmodules`: `recursive` (default), `top-level`, `none`.
  - In the setup card, a disabled-by-settings stage shows "disabled in <source>". A failed submodule checkout is a warning, not a failure.
  - A pending-submodules mark lets an interrupted run finish the submodules later.
  - Driven: yes (55-settings-worktrees-2.png). Default observed: "Recursive"
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx (WorktreeSubmodulesRow), apps/server/src/workspace/restoreMissingWorktree.ts, docs/user/project-settings.md

- **Sparse checkout** [niche] — `<cli>.json` `worktreeSparsePatternsPath` is a repo-relative pattern file in non-cone syntax (Git 2.35+). It enables `extensions.worktreeConfig`.
  - Both files are read from the branch being checked out. A missing pattern file fails the worktree instead of checking out everything.
  - Docs suggest setting Submodules to "Skip" to avoid initializing submodules under excluded paths.
  - Sparse checkouts skip the fast-checkout cache.
  - There is no settings UI.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: packages/contracts/src/<cli>ProjectFile.ts, docs/user/project-settings.md

- **Fast worktree checkout (Labs, macOS)** [niche] — Settings → Labs → "Fast worktree checkout". Description: "On a Mac, clone new worktrees from a checkout cached in the <product> home folder instead of writing every file. Uses Git’s normal checkout when it can’t. Turning it off deletes the cache."
  - Key `fastWorktreeCheckout`, default false. Environment scope only; it is the only search item blocked in "All environments" scope.
  - Shown only when every connected environment reports the `fastWorktreeCheckout` capability.
  - Docs: needs Git 2.42+ and uses APFS copy-on-write. Falls back for cross-drive paths, sparse checkouts, LFS or filter repos, and differing core/filter/lfs config.
  - Driven: yes (text read in Settings → Labs; no screenshot, Labs opens behind an acknowledgement dialog: "Labs features are not stable", buttons "Go back" / "I understand")
  - Source: apps/web/src/components/settings/LabsSettingsPanel.tsx, apps/server/src/vcs/worktreeCheckoutCache.ts

- **Worktree setup card (progress UI)** [core] — An inline timeline card (section aria-label "Worktree setup") shows the stages in order:
  - "Check project and base branch" (client-side, shown before the server answers)
  - "Fetch base branch"
  - "Check out files" (shows a live `NN%`, or "<repo> (i of n)" for multi-repo)
  - "Init submodules" (shows the current submodule path or progress, throttled to 1 update/s)
  - "Run setup script" (replaced by the script's name when there is one)
  - "Start agent"
  Each stage has a status icon: done ✓, running spinner, failed ✗, warning, skipped "–" (shows "skipped" or a detail), pending (dimmed). Stages show elapsed time; the header has a live timer.
  - Headers: "Setting up worktree…", "Worktree ready", "Worktree ready, setup script failed", "Worktree setup failed", "Worktree setup cancelled".
  - The last 4 lines of the setup script's output show in a mono box (red on failure).
  - Buttons: "Details" (expands Project, Branch, "Base", Path, "Setup" command), "Open terminal", "Work locally", "Cancel". "Work locally" and "Cancel" are hidden during the project check.
  - After the run, an embedded collapsed summary row shows in the work log.
  - While setup blocks, the send button is disabled with "Preparing worktree". Features that need the worktree say "Available once the thread's worktree is set up."
  - Limits: detail 200 chars, tail line 400, error 1000. Snapshots are kept 30 s after finishing.
  - Mobile has its own card ("Worktree setup details", "Cancel worktree setup").
  - Observed (22): "Setting up worktree…" with steps "Fetch base branch" (skipped), "Check out files" (1.2s), "Init submodules" (none), "Run setup script" (skipped), "Start agent"; buttons "Details" and "Cancel". The sidebar row showed "Setting up 3s". The diff header showed "<cli>/1b5f7521 → main" and "No net changes in this selection."
  - Driven: yes (22-worktree-thread-starting.png)
  - Source: apps/web/src/components/chat/WorktreeSetupCard.tsx, apps/web/src/components/chat/useWorktreeSetup.ts, packages/contracts/src/worktreeSetup.ts, apps/server/src/project/WorktreeSetupTracker.ts

- **Cancel / Work locally during setup** [common] — "Cancel" calls `worktreeSetup.cancel`. It works only until the agent-start point (`markUncancellable`). A failed or cancelled bootstrap rolls back the created checkout and branch and deletes the draft thread.
  - "Work locally" (shown only while running, on a new draft) cancels setup, switches the draft to "Current checkout" with start-from-remote off, and resends the same message once sending is idle.
  - If the draft changed in the meantime: "Draft changed while preparing this message. Review it and send again."
  - Driven: yes (22-worktree-thread-starting.png). Buttons seen; Cancel not clicked
  - Source: apps/web/src/components/ChatView.tsx (onWorktreeSetupWorkLocally), apps/web/src/components/chat/useWorktreeSetup.ts

- **Retry workspace preparation** [niche] — A run whose worktree preparation failed (error code `workspace_preparation_failed`), or was interrupted before starting, shows an outline "Retry" button with a rotate icon. A lifecycle row also reads "Run interrupted" with "Retry".
  - Retry dispatches `prepared-run.retry`.
  - Server error text has the form "Workspace preparation failed during <operation>: <detail>".
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/chat/TimelineWorkEntryRow.tsx, apps/web/src/components/chat/V2LifecycleRow.tsx, packages/client-runtime/src/state/turnItemPresentation.ts, packages/client-runtime/src/operations/commands.ts

- **Setup scripts on worktree creation (runOnWorktreeCreate, async)** [core] — In the project action editor:
  - "Run automatically on worktree creation"
  - "Wait for it to finish before the agent starts" (disabled unless the first is on)
  - also "Run in the thread's worktree when the thread settles" and "Stop this action when the thread settles"
  Only the first script with `runOnWorktreeCreate` runs. It runs in a terminal in the worktree with `<APP>_PROJECT_ROOT` and `<APP>_WORKTREE_PATH` set.
  - `async` defaults to true: the agent starts while the script runs, and later sends queue behind setup.
  - With `async: false`, a non-zero exit fails setup with "Setup script exited with <code>." With async, a failure only marks the stage failed ("exited with N") and the header reads "Worktree ready, setup script failed".
  - Skipped for agent-initiated worktrees below Full access, and for fenced linked-environment threads.
  - The workspace is rescanned after the script so skills it links are picked up.
  - Settle scripts (`runOnSettle`) run only in worktrees, one at a time server-wide.
  - Driven: no (no project script configured; only the "Add project script" entry in thread details was seen, 24-worktree-thread-details.png)
  - Source: apps/web/src/components/projectScriptEditor.tsx, apps/server/src/project/ProjectSetupScriptRunner.ts, packages/shared/src/projectScripts.ts, apps/server/src/orchestration-v2/ThreadLaunchService.ts

- **Custom worktree layout (worktreeLayout create/remove)** [niche] — `<cli>.json` `worktreeLayout: { create, remove }` replaces built-in worktree creation for a thread's folder.
  - `create` runs in the project folder with `<CLI>_PROJECT_ROOT`, `<CLI>_WORKTREE_ROOT`, `<CLI>_WORKTREE_PROJECT_PATH`, `<CLI>_WORKTREE_BRANCH`, `<CLI>_WORKTREE_BASE` and `<CLI>_WORKTREE_REPOSITORIES` (one path per line) set.
  - Timeout 10 minutes (`LAYOUT_COMMAND_TIMEOUT_MS = 600_000`), serialized per project. It must be idempotent: it reruns when the folder goes missing. Failed runs roll back.
  - Every checkout must be a linked worktree on the thread's branch. Errors: "The project's worktree layout command must make each checkout with git worktree add on the thread's branch: …" and "The project's worktree layout command left no folder at <path>."
  - `remove` runs before cleanup.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: packages/contracts/src/<cli>ProjectFile.ts, apps/server/src/workspace/TaskFolders.ts, docs/user/multi-repo-projects.md

- **Layout command approval dialog** [niche] — Before a worktree send, when the project's layout commands are unapproved, a dialog opens titled "Let this project run its worktree commands?"
  - Body: "<Project> sets up worktree threads with its own commands from <cli>.json. They run on this environment's machine with your permissions, outside any agent sandbox. You are asked again whenever their text changes."
  - Each command shows its exact text with a caption: "Runs when a worktree thread starts, and when its folder is restored" (create) or "Runs when a thread's worktree is removed" (remove).
  - Buttons "Cancel" and "Approve and continue". Closing the dialog declines.
  - A newer request replaces an older one, and a press begun on the old request cannot approve the new one (tested).
  - No dialog host, or no filesystem-read scope, means the send proceeds and the server decides.
  - Without terminal-operate scope: "This project sets up worktrees with its own command, which nobody has approved as it is written now. This connection cannot approve it: approve it from a client that can use the terminal." Approval failure: "Could not approve the worktree layout command."
  - Server refusals:
    - "…which nobody has approved as it is written now. Review and approve it in the web or desktop app, under Worktree layout in the project's settings or when starting a worktree thread there."
    - "…which an agent can only have run from a thread in Full access. Switch the calling thread to Full access, or start the worktree thread yourself."
    - a policy message: "…'s policy does not allow project worktree layout commands."
  - Approval is web/desktop only; mobile, scheduled tasks and agents are blocked until approved.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/WorktreeLayoutApprovalDialogHost.tsx, apps/web/src/worktreeLayoutApproval.ts, apps/server/src/workspace/TaskFolders.ts, apps/server/src/workspace/LayoutCommandApprovals.ts

- **Project Worktree layout settings** [niche] — Settings → Projects → section "Worktree layout" (shown only when commands exist), one per checkout.
  - Intro: "This project's <cli>.json sets up worktree threads with its own commands. They run on this environment's machine with your permissions, and only as approved here: a command whose text changes needs approval again." When multiple checkouts exist it adds "<environment> · <root>".
  - Rows "Create command" / "Remove command" with badges "Approved", "Needs approval", or "Off" (policy).
  - Buttons "Approve" / "Revoke". aria-labels: "Approve the <kind> command" / "Revoke approval of the <kind> command".
  - Toasts "Could not approve the command" / "Could not revoke the approval".
  - Without the scope: "This connection cannot approve commands. Use a client that can use the terminal."
  - Load error: "Could not load the worktree layout commands" with "Retry".
  - Approvals are stored per environment and keyed to the exact command text. Requires `terminal:operate`.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/settings/ProjectWorktreeLayoutSettings.tsx

- **Worktree cleanup rules (Settings → Worktrees → Cleanup)** [common] — At project scope there is an "Automatic worktree cleanup" select with "Inherit", "Off", "Custom". Descriptions: "Use each machine's worktree cleanup settings." / "Keep this project's worktrees until you delete them manually." / "Use these rules for this project." Rules:
  - "Delete worktrees with deleted threads": "Remove unused worktrees when active or archived threads are deleted. Worktrees with local changes are kept."
  - "Delete merged worktrees": "Remove worktrees whose pull request is merged and whose commits are included in the default branch."
  - "Delete inactive worktrees" (days): "Remove worktrees after their threads have been inactive for this many days. Branches and thread history are kept."
  - Under Advanced, "Delete settled worktrees" (days, minimum 0): "Remove worktrees this many days after their thread settles. Set 0 days to remove them at the next cleanup. Branches and thread history are kept." It shows "Offline machines will not get this setting" when relevant.
  - Under Advanced, "Delete unchanged worktrees": "Remove worktrees with no commits beyond the default branch." This applies only to settled or archived threads.
  Day rows show "Off" until switched on. Switching on starts at 8 days; the range is 1–3650 (settled 0–3650). Escape reverts.
  - "Mixed across selected machines" shows when machines differ.
  - Gate messages: "Update the selected machines to configure project worktree cleanup." and "Update the selected environments to use storage cleanup, or choose a machine that supports it."
  - Policy locks `worktreeCleanup` together with `storageCleanup.*`.
  - Observed defaults: "Delete worktrees with deleted threads" off, "Delete merged worktrees" off, "Delete inactive worktrees" Off; Advanced: "Delete settled worktrees" Off ("Set 0 days to remove them at the next cleanup."), "Delete unchanged worktrees" off ("Remove worktrees with no commits beyond the default branch.").
  - Driven: yes (55-settings-worktrees-2.png, 55-settings-worktrees-3.png)
  - Source: apps/web/src/components/settings/StorageSettings.tsx (WorktreeCleanupSection), packages/contracts/src/settings.ts

- **Keep worktrees with local changes** [common] — Advanced row "Keep worktrees with local changes", options "Any local files", "Uncommitted changes" (default), "Edited tracked files". Descriptions:
  - "Includes ignored files, except node_modules."
  - "Keeps edits and untracked files. Deletes ignored files, including .env."
  - "Deletes untracked and ignored files, including .env."
  Shown only when all machines support `storageCleanupRun`.
  - For scratch folders, anything other than "Edited tracked files" keeps a folder that has any file besides `node_modules`.
  - Driven: yes (55-settings-worktrees-3.png). Default observed: "Uncommitted changes"
  - Source: apps/web/src/components/settings/StorageSettings.tsx, apps/server/src/storageCleanup.ts

- **Cleanup engine behavior** [common] — Cleanup runs:
  - at startup
  - hourly
  - on any cleanup-settings change
  - on a thread deletion, or when a provider session stops, if the delete rule is on
  It never removes worktrees that are shared, running, or have pending work, an open terminal, a queued settle script, a settle less than 60 s ago, a project checkout inside, a symlinked folder, a folder outside managed roots, or a folder that is not a linked worktree.
  - Example reasons: "shared by N threads", "thread is running or has pending work", "open terminal", "settled moments ago", "inactive for X of Y days", "not merged", "has commits beyond the default branch", "no rules apply", "contains a nested Git repository".
  - Orphan folders get a 1-hour grace and are listed but never auto-deleted ("No thread uses this worktree" / "No thread uses this folder").
  - The report is capped at 200 entries.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/storageCleanup.ts

- **Delete now / Last run** [common] — Settings → Maintenance → "Cleanup" (search title "Delete now"). Button "Delete now", reading "Deleting…" while running.
  - Disabled with "Turn on a cleanup rule to use this." until a rule is on.
  - Status lines: "Last run <when>. <bytes> recovered.", the failed variant "… N item(s) couldn't be removed.", "Could not load the last run.", "Loading last run…", "Cleanup hasn't run yet."
  - Toasts: "Cleanup failed on <machine>" (with the first reason) and "Could not run cleanup on <machine>".
  - The folded "Last run" section lists each entry with Machine, Project, Folder, Thread and size. Summary text: "N removed, N kept[, N failed]", or "… on every machine".
  - Empty state: "<machine>: Nothing needed cleanup." Overflow: "<machine>: N more results."
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/settings/StorageSettings.tsx (CleanupSection), packages/contracts/src/settings.ts (StorageCleanupReport)

- **Deleting a thread that owns a worktree** [core] — If the thread is the only one using its worktree (no other thread's or project's path is the same or inside it), is not scratch, and the client has source-control-write scope, a destructive confirm asks: "This thread is the only one linked to this worktree:\n<folder>\n\nDelete the worktree too?"
  - The prompt is skipped when "Delete worktrees with deleted threads" is on; cleanup handles it instead.
  - On confirm, the worktree is force-removed after the delete, with a recheck that no thread joined meanwhile.
  - Toasts: "Failed to delete worktree" ("Could not remove <path>. <msg>"), "Worktree deleted, but Git status refresh failed", "This connection can no longer remove worktrees."
  - Deleting a scratch thread leaves its folder. A worktree handed off by an agent stays after deletion.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/hooks/useThreadActions.ts, apps/web/src/worktreeCleanup.ts

- **Archiving a thread with a worktree** [common] — Archiving does not remove the worktree, and archived threads keep their worktree binding. Archived threads still count as "working" for the shared-checkout guard.
  - Archived threads are excluded from the "Previous worktree" seed.
  - Cleanup's "unchanged" rule applies to archived threads, and "Delete worktrees with deleted threads" covers deleted archived threads.
  - The agent handoff refuses archived threads: "Thread '<id>' is archived and cannot be handed off to a worktree."
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/storageCleanup.ts, apps/web/src/components/BranchToolbar.logic.ts, apps/server/src/mcp/WorktreeMcpService.ts

- **Missing worktree recreation and "Workspace folder missing"** [common] — On the next send, a thread whose worktree was removed (for example by cleanup) is recreated on its branch. This happens only for managed paths. Leftover `node_modules`/`.next` folders are cleared. A layout `create` reruns. Setup is marked pending if checkout partially failed.
  - Errors: "Could not recreate the worktree for branch '<b>' at <path>." and "…the project workspace has no commit to start it from."
  - When the folder is truly gone and can't be restored, a warning shows "Workspace folder missing" with the path and buttons "Choose folder" (or "Change project folder"), "Continue without project", and "Check again" ("Checking…"). Sending is blocked with "Workspace folder missing".
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/workspace/restoreMissingWorktree.ts, apps/web/src/components/chat/ThreadWorkspaceDialog.tsx, apps/web/src/components/ChatView.tsx

- **Moving a thread's workspace (Move to project / directory / scratch)** [niche] — The thread menu item "Move to project…" (disabled while running) and the missing-folder dialog call `threads.moveWorkspace`. Targets: `project`, `scratch`, `directory` (absolute path; `~` expanded), `project-directory` (repairs a moved project folder).
  - Toasts: "Thread workspace updated" / "Project folder updated" / "Could not change the workspace."
  - Server errors:
    - "Thread is unavailable."
    - "This thread cannot change workspace." (subagents, threads in a handoff)
    - "Finish or stop the thread's current work before moving it."
    - "This thread is still saving a checkpoint. Try again after it finishes."
    - "Enter an absolute path on the thread's machine."
    - "The destination project is unavailable."
    - "This thread does not use the project directory."
    - "The thread moved, but its scheduled tasks could not be updated. Retry the move."
  - There is no built-in local-to-worktree conversion for a started thread in the web UI. The agent tool and mobile "Create worktree" cover that.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/project/ThreadWorkspaceService.ts, apps/web/src/components/threadActionMenu.logic.ts, apps/web/src/components/CommandPalette.tsx

- **Branch picker: switching into existing worktrees** [common] — Selecting a ref that is checked out in another worktree (badge "worktree") binds the thread to that worktree instead of checking it out. Selecting the default branch from a worktree returns to the project checkout. Other refs are checked out in place ("Failed to switch ref.", "Failed to create and switch ref.", "Create new ref "<name>"").
  - Changing worktree while a turn runs is blocked: "Stop the current turn to switch worktrees."
  - Without permission: "Action unavailable" / "This connection cannot change the thread's branch."
  - Mobile: "This project is a repository subdirectory. Choose another branch or add the repository root as a project to reuse this worktree."
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/BranchToolbarBranchSelector.tsx, apps/web/src/components/BranchToolbar.logic.ts (resolveBranchSelectionTarget)

- **Worktree branch sync** [niche] — The server watches branch-change events from VCS status. When a worktree's HEAD branch changes (for example the agent runs `git checkout` inside it), it updates every live or archived non-deleted thread bound to that worktree whose recorded branch differs. It uses optimistic `expectedBranch`/`expectedWorktreePath` checks, re-confirms the current branch first, and serializes per worktree path.
  - `<cli>_worktree_status` also triggers a refresh when the recorded and actual branches differ.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/orchestration-v2/WorktreeBranchSync.ts

- **Agent worktree MCP tools** [common] — Three tools, all hidden from outside MCP clients:
  - `<cli>_worktree_handoff`, title "Hand off thread to a git worktree": "Move THIS thread to a new git worktree and branch. Runs setup by default. Call last in your turn. The next turn resumes the task there automatically. … Fails if already in a worktree. Deleting the thread keeps the worktree."
    - Inputs: `branch`; `baseRef` (default: checked-out branch); `startFromOrigin` (default: server setting); `runSetupScript` (default true); `continuationPrompt` (max 120,000 chars).
    - Result: `worktreePath`, `branch`, `baseRef`, `startedFromOrigin`, `setupScript` (`started`/`no-script`/`skipped`/`failed`), `continuation` (`scheduled` with delivery `started`/`queued`/`steered`/`restarted`, or `skipped`/`failed`), and `note`. The note includes "Handoff recorded…" and "Project setup scripts do not run for a handoff from a thread below Full access."
    - Errors: `already_in_worktree`, `handoff_in_progress`, `capability_denied`, `invalid_request` (for example "Branch '<b>' already exists[ and is checked out at '<p>']…", "…(detached HEAD?). Pass baseRef explicitly."), and others.
    - Below Full access, repository Git hooks are not run either.
  - `<cli>_worktree_status`: attached, path, branch, project root, `defaultStartFromOrigin`.
  - `<cli>_worktree_list`: refs and checkout paths for a thread. Requires the `worktree` capability ("This credential cannot inspect worktrees."). Falls back to the project root if the worktree is gone.
  - Work-log copy: "Handing off thread to a git worktree", "Handed off to N worktree(s)", "Got thread worktree status".
  - Delegation (`<cli>_thread_launch` / `delegate_task`) takes `workspaceStrategy` `root`, `existing_worktree`, or `worktree {baseRef, branch?, startFromOrigin?, repositories?}`. The CLI equivalent is `<cli> thread start --worktree <base-branch>`.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/mcp/toolkits/worktree/tools.ts, apps/server/src/mcp/toolkits/worktree/handlers.ts, apps/server/src/mcp/WorktreeMcpService.ts, packages/contracts/src/worktreeMcp.ts

- **Multiple-model sends force worktrees** [niche] — With multiple models selected, the workspace control locks to "New worktree" with the tooltip "Each model starts in its own worktree." The server needs the `requiredWorktreeBootstrap` capability.
  - In a non-Git or existing thread, a toast titled "Choose models and a base branch" says "Multiple models need a new thread in a Git project. Each gets its own worktree." An old server gives "Update this server before starting multiple models."
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/BranchToolbarEnvModeSelector.tsx, apps/web/src/components/chat/useComposerSend.ts

- **Project inside another repo / worktree container errors** [niche] — A project folder that sits inside a repository without being tracked by it cannot get a worktree:
  "Cannot create a worktree from "<cwd>" because it is not tracked by the Git repository at "<root>" that contains it. Add the repository root as a project to create a worktree of that repository, or run git init in the project folder to give it its own repository."
  - Adding a folder that only holds a repository's metadata and worktrees (a bare-style container) is refused: "<root> holds a repository's worktrees but is not a checkout itself. Add one of its worktrees as the project instead."
  - Other launch errors: `Project "<p>" (<root>) is not a Git repository.` and "Git cannot use the repository of project … Check the repository's Git configuration, such as a core.worktree that points outside the project folder."
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/vcs/GitVcsDriverCore.ts, apps/server/src/project/worktreeContainer.ts, apps/server/src/project/ProjectService.ts, apps/server/src/orchestration-v2/ThreadLaunchService.ts

- **Scratch (no project) folders** [common] — "No project" threads (`mod+alt+n`, command `chat.newWithoutProject`) get a folder `~/.<cli>/scratch/<date>-<slug>-<id>`.
  - Git, branch, worktree and diff controls are hidden. Workspace modes are never offered.
  - Scratch threads are unavailable if the data dir is inside a Git repo.
  - Deleting the thread keeps the folder. A missing scratch folder is recreated.
  - "Turn into project" promotes the folder in place and moves its threads. Errors: "Only a No project thread with its own folder can become a project." and "<title> is still working. Finish or stop it first."
  - Cleanup's inactive and settled rules apply to scratch folders. Folders are skipped if they hold files (depending on the keep setting) or belong to a thread with a scheduled task ("thread has a scheduled task").
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/server/src/project/ThreadWorkspaceService.ts, apps/server/src/storageCleanup.ts, docs/user/thread-sidebar.md

- **Pull request threads in a worktree** [niche] — PR checkout can open a new worktree: "In a separate worktree", "This puts the pull request's code in a new worktree and runs your project's setup script on it.", "Preparing worktree...". Mobile has "Work on PR".
  - A dirty PR worktree gives "The PR worktree has local changes and could not update to the PR head. Resolve them before trying again."
  - Prompt links with `pr` prepare a worktree draft after you confirm.
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/web/src/components/PullRequestThreadDialog.tsx, apps/web/src/components/pullRequest/PullRequestDetailActions.tsx

- **Mobile branches and worktrees sheet** [niche] — Sheet titled "Branches & worktrees" (mobile only).
  - Section "New worktree" with fields "Base branch" and "New branch" (aria-labels "Worktree base branch", "Worktree branch name"), button "Create worktree", progress "Creating worktree".
  - The branch name is sanitized to `feature/<name>` when it has no slash.
  - This moves the selected thread into the new worktree via `vcs.createWorktree`.
  - The branch list shows "Checked out in another worktree".
  - Driven: no (described from code; not reproduced in the isolated instance)
  - Source: apps/mobile/src/features/threads/git/GitBranchesSheet.tsx, apps/mobile/src/state/use-selected-thread-git-actions.ts

## Branches and checkout

- **Branch selector in the composer toolbar** [core] — A combobox trigger with a git-branch icon and a middle-truncated label. Its aria-label is "Branch: {label}".
  - Labels: "Select ref" when there is none; for a new-worktree draft "From {branch}" or "From {branch} (remote)"; otherwise the branch name.
  - The trigger is disabled while the first ref page loads or a branch action is pending.
  - Next to it: the thread's PR badge (opens the linked-items panel) and linked issue badges.
  - Right-click shows "Copy branch name". Failure toast "Failed to copy branch name".
  - Shortcut: command `composer.branch`, default `mod+shift+g`, when `!terminalFocus`. Keybinding settings name it "Composer: Branch". It does nothing while the picker is loading, already open, or busy.
  - Observed (03): search "Search refs...", rows "main" with a "current" tag, "feature/foo", "fix/bar". The thread branch menu shows "Loading refs..." while it loads (26).
  - Driven: yes (03-branch-picker.png)
  - Source: apps/web/src/components/BranchToolbarBranchSelector.tsx, apps/web/src/components/BranchToolbar.logic.ts, packages/shared/src/keybindings.ts, apps/web/src/components/chat/composerShortcuts.ts

- **BranchPicker search, list and pagination** [core] — Search input placeholder "Search refs...". Empty states: "Loading refs..." or "No refs found.".
  - The list is virtualized: max height 14rem, item estimate 28 px. Enter selects the highlighted item.
  - Each page is 100 refs (server default 100, max 200). The next page loads when scrolling past 50% from the end ("Loading more refs..."). A status line shows "Showing {shown} of {total} refs".
  - Ordering: current ref, then default ref, then the rest.
  - Search is a case- and diacritic-folded substring match. Spaces in the query are also tried as "-".
  - Badges: "current", "worktree" (checked out in another worktree), "remote", "default".
  - Picker notice when a turn is running: "Stop the current turn to switch worktrees."
  - Opening the picker refreshes local status and stale refs, including after a clone finishes.
  - Driven: yes (03-branch-picker.png, 26-thread-branch-menu.png)
  - Source: apps/web/src/components/BranchPicker.tsx, apps/web/src/state/queries.ts, apps/server/src/vcs/GitVcsDriverCore.ts

- **Create branch from picker** [core] — Typing a name with no exact match adds 'Create new ref "{name}"'. ASCII whitespace becomes "-". It runs vcs.createRef with switchRef: true and the thread's branch updates optimistically. Failure toast: "Failed to create and switch ref.".
  - Not offered while choosing a new-worktree base, or without write permission.
  - Driven: yes (04-branch-picker-create.png). Not submitted
  - Source: apps/web/src/components/BranchToolbarBranchSelector.tsx, packages/shared/src/git.ts

- **Checkout (local, remote, other worktree)** [core] — Selecting a local ref runs vcs.switchRef. The label is optimistic and rolls back on failure with the toast "Failed to switch ref.".
  - A remote ref (for example origin/feature): if a local branch already tracks it, that branch is checked out. Otherwise a local branch named after the remote branch is created with its upstream set. Remote names are matched longest first.
  - In the list, origin remote refs are hidden when a local branch of the same name exists.
  - A ref checked out in another worktree is first confirmed there. The thread then moves into that worktree without a checkout.
  - Picking the default ref from inside a worktree moves the thread to the project checkout.
  - While a turn is running, moving worktrees is blocked: refs are disabled, and a warning toast says "Stop the current turn to switch worktrees.".
  - Without write permission: "Action unavailable" / "This connection cannot change the thread's branch.".
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/BranchToolbarBranchSelector.tsx, apps/web/src/components/BranchToolbar.logic.ts, apps/server/src/vcs/GitVcsDriverCore.ts, apps/server/src/git/remoteRefs.ts

- **Dirty-tree checkout handling** [common] — Git's local-changes failure is shown as "Your local changes would be overwritten by switching branches. Commit, stash, or discard them, then switch again." There is no automatic stash. Checkouts have no timeout. A stale ref is never turned into a path checkout that would discard edits.
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/server/src/vcs/GitVcsDriverCore.ts

- **Shared-checkout busy guard** [common] — Before switchRef, createRef with switch, a feature-branch checkout, or a local PR checkout, the server looks for threads with an active run in the same checkout. This includes archived threads, project folders inside it, and task folders. If any are found it refuses: "'{A}' and '{B}' are still working in this checkout. Wait for them to finish, or use a worktree for a separate branch." It names at most 2 threads plus "and N more", and uses "is…it" wording for a single thread.
  - Server refusal for switch, create-ref, or PR checkout while threads are working in the same checkout. The check covers subdirectories, tracked folders, task folders, nested projects and archived threads. Message: "'<A>' is still working in this checkout. Wait for it to finish, or use a worktree for a separate branch." With several threads it reads "'A', 'B' and N more are still working…".
  - Related banner for local threads whose checkout moved: "Branch changed from <branch>", tooltip "This thread last ran on <a>. Sending will continue on <b>.", buttons "Restore branch" ("Restoring...") and dismiss ("Dismiss branch change notice").
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/server/src/git/sharedCheckoutGuard.ts, apps/server/src/ws.ts, apps/web/src/components/chat/ThreadActivityBanners.tsx

- **Checkout pull request from picker** [common] — Typing a PR reference (number or URL) adds the item "Checkout pull request", with the reference as its description. It opens the pull request thread dialog.
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/BranchToolbarBranchSelector.tsx, apps/web/src/components/chat/ChatOverlayHosts.tsx

- **Branch-in-panel mode** [common] — The same selector appears in thread details as a full-width row (block "Branch and pull request"). Below it are the thread's PR rows and issue rows.
  - Driven: yes (24-worktree-thread-details.png, 26-thread-branch-menu.png)
  - Source: apps/web/src/components/BranchToolbar.tsx, apps/web/src/components/chat/ThreadDetailsPanel.tsx

- **Live branch following** [niche] — A draft thread records the branch that live status reports, for example after the agent or a terminal runs a checkout. It skips this during an action, a clone, worktree-base selection, or a jump to a temporary worktree branch.
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/GitActionsControl.logic.ts, apps/web/src/components/GitActionsControl.tsx

- **Branch mismatch banner and restore** [common] — When a local-checkout thread last ran on a different branch than the checkout now has, an info banner appears: "Branch changed from {threadBranch}". Tooltip: "This thread last ran on X. Sending will continue on Y." Button "Restore branch" ("Restoring..."); dismiss label "Dismiss branch change notice".
  - With uncommitted changes, a confirm dialog asks "Switch to {branch}?" with "You have uncommitted changes. They'll carry over to the other branch, or block the switch if they conflict." and buttons "Cancel" / "Switch branch".
  - Error toasts: "Failed to switch checkout" and "Checkout switched, but the thread could not be updated".
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/chat/ThreadActivityBanners.tsx, apps/web/src/components/chat/useThreadLifecycle.tsx, apps/web/src/components/chat/ChatOverlayHosts.tsx

- **New thread on branch** [common] — The thread actions menu (the "⋯" in the thread header, also the sidebar context menu) has "New thread on {branch}" when the thread has a branch. It opens a new draft in the same project on that branch. If the thread is in a worktree, the draft reuses that worktree (mode "worktree", same path); otherwise it uses the local checkout. It never starts from the remote (startFromOrigin false). The same menu has a "Copy other" submenu with the branch name and the folder path.
  - Observed (39): the menu reads Find in thread, "New thread on <cli>/add-notes-update-readme", Pin ⇧⌘P, Settle ⇧⌘S, Snooze, Rename, Regenerate title, Mark unread, Move to project…, Continue on another machine…, Auto-settle behavior, Copy link, Copy other, Project settings, Archive thread, Delete.
  - Driven: yes (39-thread-actions-menu.png). Seen, not clicked
  - Source: apps/web/src/components/threadActionMenu.logic.ts, apps/web/src/hooks/useThreadActionMenu.ts

## Git actions: commit, push, pull, publish and PR creation

- **Git actions row (split button in thread details)** [core] — A row in the thread details card. It has a primary quick-action button and a chevron menu (aria-label and tooltip "Git action options"). The group's aria-label is "Git actions for {name}" or "Git actions". The primary button's label and icon change with git state (see the next block). When there is no working directory the row is not rendered. When the folder is not a repository, the row becomes one button, "Initialize Git" ("Initializing..." while running). Its failure toast is "Git initialization failed". When the connection lacks the source-control write scope, every action shows the hint "This connection cannot change source control." Opening the menu triggers a status refresh. If the menu has nothing usable, hovering or focusing the row also triggers a refresh. Status is refreshed again when the window wakes (debounced) and on reconnect. "Compact" density (any card density other than full) shows the row only while an action is running or a success is showing. For a new draft, or a thread with no turns yet, the action row and the Changes row stay hidden until there is something to commit, push or review.
  - Observed: thread details rows, top to bottom: the machine name, the worktree folder basename, "Open in Zed" with a chevron, "Add project script", the branch row, the Git actions split button, then "Changes" with "vs origin/main" and "+3 -0".
  - Driven: yes (08-thread-details-git-actions.png, 33-git-actions-with-remote.png)
  - Source: apps/web/src/components/GitActionsControl.tsx, apps/web/src/components/chat/ThreadDetailsPanel.tsx, packages/client-runtime/src/state/vcsStatusRevalidation.ts

- **Quick action resolution (primary button)** [core] — The rules are checked in this order:
  1. Busy: "Commit", disabled, hint "Git action in progress.".
  2. No status: "Commit", disabled, hint "Git status is unavailable.".
  3. Detached HEAD: "Commit", disabled, hint "Create and checkout a ref before pushing or opening a pull request.".
  4. Uncommitted changes:
     - Behind upstream, or no upstream and no primary remote: "Commit" (action commit).
     - An open PR exists or the current ref is the default ref: "Commit & push" (commit_push).
     - Otherwise: "Commit, push & PR" (commit_push_pr).
  5. No upstream:
     - No primary remote: "Publish repository" (opens the publish wizard).
     - Not ahead and an open PR exists: "Commit", disabled, hint "Branch is up to date. No action needed.".
     - Not ahead and no open PR: "Push", disabled, hint "No local commits to push.".
     - Ahead with an open PR, or on the default ref: "Push".
     - Ahead otherwise: "Push & create PR" (create_pr).
  6. Diverged (ahead and behind): "Sync ref", disabled, hint "Branch has diverged from upstream. Rebase/merge first.".
  7. Behind: "Pull".
  8. Ahead: "Push" with an open PR or on the default ref, otherwise "Push & create PR".
  9. Open PR and up to date: disabled "Commit", hint "Branch is up to date. No action needed.".
  10. Ahead of the default branch (aheadOfDefaultCount > 0) and not on the default ref: "Create PR".
  11. Otherwise: disabled "Commit", "Branch is up to date. No action needed.".

  A disabled primary button shows its hint in a hover popover. The fallback text is "This action is currently unavailable.". "PR" becomes "MR" or "change request", and "pull request" becomes "merge request" or "change request", depending on the host's terminology. Icons: commit icon, cloud-upload for push, cloud-download for pull, host icon for PR actions.
  - Observed: on main with uncommitted changes and no remote the primary read "Commit". With a remote and a pushed branch it read "Commit, push & PR". With the remote added but nothing published, the options menu offered "Publish repository...".
  - Driven: yes (08-thread-details-git-actions.png, 33-git-actions-with-remote.png)
  - Source: apps/web/src/components/GitActionsControl.logic.ts, apps/web/src/components/GitActionsControl.tsx

- **Git action options menu** [core] — Menu items:
  - "Commit": opens the commit dialog. Disabled unless there are working-tree changes.
  - "Push": runs at once. Needs a branch, aheadCount > 0, not behind, and either an upstream or a primary remote.
  - "Create PR": runs at once. Needs a branch, no open PR, aheadOfDefaultCount (or aheadCount) > 0, not behind, and an upstream or primary remote.

  Without a primary remote only "Commit" is listed. With an open PR, "Create PR" is not listed. Each disabled item explains itself in a hover popover on the left:
  - "Worktree is clean. Make changes before committing."
  - "Commit is currently unavailable."
  - "Detached HEAD: check out a branch before pushing."
  - "Branch is behind upstream. Pull/rebase before pushing."
  - 'Add an "origin" remote before pushing.'
  - "No local commits to push."
  - "Push is currently unavailable."
  - "Detached HEAD: check out a branch before creating a pull request."
  - 'Add an "origin" remote before creating a pull request.'
  - "No local commits to include in a pull request."
  - "Branch is behind upstream. Pull/rebase before creating a pull request."
  - "Create pull request is currently unavailable."

  "Git action in progress." and "Git status is unavailable." apply to all items. Extra rows:
  - "Publish repository..." when the folder is a repository with no primary remote and the user can write.
  - A warning when HEAD is detached: "Detached HEAD: create and check out a branch to enable push and pull request actions."
  - "Behind upstream. Pull/rebase first." when the tree is clean and behind but not ahead.
  - The status error text, in red.

  The menu is disabled while an action runs.
  - Observed: with no remote, "Commit" and "Publish repository..." (09). With a remote, "Commit", "Push", "Create PR" (34); "Push" was disabled while the branch was in sync (60). After a commit with a clean tree, "Commit" was disabled (32).
  - Driven: yes (09-git-action-options-menu.png, 25-worktree-git-options.png, 34-git-options-with-remote.png, 60-git-options-uncommitted.png, 32-git-options-after-commit.png)
  - Source: apps/web/src/components/GitActionsControl.logic.ts, apps/web/src/components/GitActionsControl.tsx

- **Commit dialog** [core] — Title "Commit changes". Description "Review and confirm your commit. Leave the message blank to auto-generate one."
  - A summary card shows "Folder" (target name) and "Branch" (ref name or "(detached HEAD)"). It adds a warning tag "Default branch" when on the default ref.
  - "Files" list: scrollable, 11rem tall. Each row shows path +N / -N. Clicking a file opens it in the preferred editor. Failure toasts: "Unable to open file" and "Editor opening is unavailable.".
  - The "Edit" / "Done" toggle shows checkboxes: "Include all files" (tri-state) and "Include {path}" per file. Excluded rows read "Excluded". When not editing, the header shows "({selected} of {total})". A selected-total line +N / -N is shown.
  - Loading shows a spinner. Errors show inline with a "Retry" button. An empty list reads "none".
  - Field "Commit message (optional)", a textarea with placeholder "Leave empty to auto-generate".
  - Footer: "Cancel", "Commit on new branch" (outline), "Commit". Commit buttons are disabled when no file is selected.
  - File paths are sent only when a subset is selected (partial commit).
  - A typed message is kept for a retry if the commit fails.
  - The dialog loads full per-file status (omitWorkingTreeFiles: false) only while it is open.
  - Committing on the default branch does not ask for confirmation.
  - Observed exact copy (61): title "Commit changes"; "Review and confirm your commit. Leave the message blank to auto-generate one."; rows "Folder" (project name) and "Branch"; "Files" with an "Edit" link; a file row "notes.txt +1 / -0"; totals "+1/-0"; field "Commit message (optional)" with placeholder "Leave empty to auto-generate"; buttons "Cancel", "Commit on new branch", "Commit".
  - Driven: yes (61-commit-dialog.png). Opened and cancelled
  - Source: apps/web/src/components/GitActionsControl.tsx

- **AI-generated commit message** [core] — If the message is blank, the server emits the phase "Generating commit message..." and generates subject and body with the writer model. Input limits: staged summary 8,000 chars, staged patch 50,000 chars.
  - The subject is the first line, with trailing periods removed. It is cut to 72 chars. The fallback is "Update project files".
  - In Conventional Commits mode, a capitalized description after the prefix is lowercased.
  - A user message is split into subject (first line) and body (the rest).
  - Maximum commit message input: 10,000 chars. Commit timeout: 10 minutes.
  - Observed: the primary "Commit" committed straight away with no dialog. The button showed "Generating commit message... 1s", then "Committed 922424d" with the generated subject "Add text to README and create untracked file" (13, 14). In the worktree: "Committed af079e2", subject "Add README text and notes file" (31).
  - Driven: yes (13-commit-dialog.png, 14-after-commit.png, 31-worktree-committed.png)
  - Source: apps/server/src/git/GitManager.ts, packages/contracts/src/git.ts

- **Commit on new branch / feature branch** [common] — "Commit on new branch" in the dialog, or "Check out feature branch & continue" in the default-branch dialog, runs a commit with featureBranch=true.
  - The server emits "Preparing feature branch...". It generates a branch name together with the commit message, or derives one from the subject.
  - Naming: "feature/" is prepended if the name has no slash. The fallback is "feature/update". Names that collide get "-2", "-3"… suffixes.
  - The branch is created from the starting commit and checked out, then the commit runs on it.
  - Errors: "Cannot create a feature branch because there are no changes to commit."; "{branch} is no longer checked out at {cwd}. Nothing was changed."; "Feature-branch checkout is only supported for commit actions.".
  - The thread follows the new branch, including after a cancel if HEAD already moved.
  - The shared-checkout guard runs before the checkout.
  - Driven: no (the "Commit on new branch" button was seen in 61-commit-dialog.png but not clicked)
  - Source: apps/server/src/git/GitManager.ts, packages/shared/src/git.ts, apps/web/src/components/GitActionsControl.tsx

- **Default-branch confirmation dialog** [core] — Shown on the default ref for push, create_pr, commit_push and commit_push_pr. Plain "commit" is not confirmed. Web copy uses "ref":
  - Push, with a commit: title "Commit & push to default ref?". Description 'This action will commit and push changes on "{branch}". You can continue on this ref or create a feature ref and run the same action there.' Continue button "Commit & push to {branch}".
  - Push, no commit: "Push to default ref?", description '…will push local commits on "{branch}"…', button "Push to {branch}".
  - PR, with a commit: "Commit, push & create PR from default ref?", button "Commit, push & create PR".
  - PR, no commit: "Push & create PR from default ref?", button "Push & create PR".
  - Footer buttons: "Abort", the continue label, "Check out feature branch & continue". The fallback title is "Run action on default branch?" and the fallback continue label is "Continue".
  - The feature-branch button is disabled with an explanation: "There are no changes to commit, so a feature branch can't be named. Create a branch yourself or continue on {branch}." or "This action doesn't commit your changes, so a feature branch can't be named. Create a branch yourself or continue on {branch}.".
  - Mobile uses "Run action on default branch?" / "Choose how to continue." / "Continue" / "Feature branch & continue".
  - Driven: no (the throwaway repo committed on main only; push and PR ran from a worktree branch)
  - Source: apps/web/src/components/GitActionsControl.logic.ts, packages/client-runtime/src/state/gitActions.ts, apps/mobile/src/features/threads/git/GitConfirmSheet.tsx

- **Expected-branch guard** [common] — Every action sends the branch the user saw (expectedBranch). If the checkout moved, the server fails with "{branch} is no longer checked out at {cwd}. Nothing was changed." For push it says "…Nothing was pushed."; for PR creation "{branch} is no longer checked out at {cwd}. No pull request was opened. Try again.".
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/server/src/git/GitManager.ts, apps/server/src/vcs/GitVcsDriverCore.ts

- **Push** [core] — Runs `git push` toward the resolved destination. A branch without an upstream is pushed to the primary remote and the upstream is recorded (setUpstream). If the branch tracks its base branch, the server saves that base first (`branch.<b>.<app>-merge-base` / `-merge-base-ref` config) and tells the host.
  - Up-to-date branches return skipped_up_to_date.
  - Errors:
    - "Cannot push from detached HEAD."
    - "Cannot push because no git remote is configured for this repository."
    - "Could not resolve where to push {branch}. Nothing was pushed."
    - Non-fast-forward: "The remote has commits this branch doesn't have. Pull or rebase, then push again." (reason push_rejected_non_fast_forward)
    - "The remote rejected the push. Push this branch from a terminal to see the server's message."
    - "The pre-push hook exited with status N. Push this branch from a terminal to see its output."
    - "Another Git process kept the repository's config locked. Wait for it to finish, then retry."
  - Toast descriptions show "{detail} ({reason})".
  - Observed: "Pushing..." then "Pushed to origin/<cli>/add-no…" (truncated in the button) (35, 36).
  - Driven: yes (35-pushing.png, 36-pushed.png)
  - Source: apps/server/src/vcs/GitVcsDriverCore.ts, apps/server/src/git/GitManager.ts

- **Create PR / Commit, push & create PR** [core] — The server checks the base before committing. If the head equals the base, it fails with "{base} is the base branch. Check out a feature branch to create a PR."
  - Order: commit, then push (when there is no upstream or unpushed commits), then "Preparing PR...", "Generating PR content...", "Creating pull request...".
  - If an open PR already exists into the same base it is reused (status opened_existing, toast "Opened PR #N").
  - Errors: "The branch has N unpushed commit(s). Push before opening the PR."; "Current branch has not been pushed. Push before creating a PR."; "Cannot create a pull request from detached HEAD."; "Failed to write pull request body temp file.".
  - PR text input limits: commit summary 20,000 chars, diff summary 20,000, patch 60,000, thread context 16,000 bytes. The repository's PR template is used when the template setting is on.
  - The created PR is linked to the thread automatically (thread.pull-request.link, source "created"). Pushed PRs are refreshed.
  - Observed: "Generating change request c…" in the button, then the toast "Action failed" / "Source control provider unknown failed in createChangeRequest: No unknown source control provider is registered." when the remote was a local bare repository (37, 38).
  - Driven: yes (37-create-pr-attempt.png, 38-create-pr-result.png). Only the failure path: the remote was a local bare repo with no host
  - Source: apps/server/src/git/GitManager.ts, apps/server/src/git/linkCreatedPullRequest.ts, apps/server/src/ws.ts

- **Progress display and Cancel** [core] — While running, the primary button becomes a status line: spinner, phase label, elapsed time ("{s}s" or "{m}m {s}s", updated every second).
  - Labels: "Starting source control action...", "Pulling latest changes...", "Running {hook}..." during a git hook, and the server phase labels above.
  - The last hook output line shows under the label. ANSI codes are stripped, it is cut to 500 chars, and the full line is in a tooltip.
  - Phases: branch, commit, push, pr. Progress events: action_started, phase_started, hook_started, hook_output, hook_finished, action_finished, action_failed.
  - A "Cancel" button (ghost-destructive) appears only for push and commit_push. The elapsed time is hidden while it shows. Cancelling keeps commits already made and does not undo a push the remote accepted.
  - Actions on the same checkout run one at a time.
  - Driven: yes (13-commit-dialog.png, 35-pushing.png, 37-create-pr-attempt.png)
  - Source: apps/web/src/components/GitActionsControl.logic.ts, packages/client-runtime/src/state/vcsAction.ts, docs/user/source-control.md

- **Success and error feedback** [core] — Success replaces the button inline for 10,000 ms (GIT_ACTION_SUCCESS_VISIBLE_MS) with a check icon, title and description. Titles from the server:
  - "Created PR #N" or "Opened PR #N", with the PR title (cut to 72 chars).
  - "Pushed {sha7} to {branch}", with the commit subject.
  - "Committed {sha7}" or "Committed changes".
  - "Done".

  On the web a created PR shows "Created PR" with no description. If git's index update fails after a commit, the description becomes "Git could not update its index after the commit. Check git status before your next commit."
  
  The result carries a call to action ("Push", "View PR" or "Create PR"); the mobile app uses its PR URL.
  
  Error toasts stay until dismissed (timeout 0): "Action failed", "Pull failed", each with the git detail or "An error occurred.". Clicking a disabled show_hint quick action adds an info toast titled with the label and described by the hint.
  - Driven: yes (14-after-commit.png, 36-pushed.png, 38-create-pr-result.png)
  - Source: apps/server/src/git/GitManager.ts, apps/web/src/components/GitActionsControl.tsx

- **Pull (fast-forward only)** [core] — The "Pull" quick action appears when the branch is behind and not ahead. It runs `git pull --ff-only` and waits for any status fetch still running.
  - Inline results: "Pulled" with "Updated {ref} from {upstream}" (or "…from upstream"), or "Already up to date" with "{ref} is already synchronized.".
  - Errors: "Cannot pull from detached HEAD."; "Current branch has no upstream configured. Push with upstream first.".
  - There is no in-app merge or rebase of a diverged local branch. The diverged state only shows the disabled "Sync ref" hint.
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/server/src/vcs/GitVcsDriverCore.ts, apps/server/src/git/GitWorkflowService.ts, apps/web/src/components/GitActionsControl.tsx

- **Behind/ahead counts and upstream tracking** [common] — Status fields: hasUpstream, aheadCount, behindCount, aheadOfDefaultCount, isDefaultRef, hasPrimaryRemote, refName (null when HEAD is detached), headSha, pr (number/title/url/base/head/state/isDraft), workingTree (files, insertions, deletions), branchChanges (base-relative totals), refsRevision.
  - Remote status (upstream counts) is fetched in the background every 30 s by default.
  - The status stream sends snapshot, localUpdated and remoteUpdated events.
  - Passive observers (repository rows) read local status only (includeRemote: false).
  - Driven: no (described from code; this state was not reproduced)
  - Source: packages/contracts/src/git.ts, apps/server/src/git/GitManager.ts, apps/web/src/components/chat/ThreadRepositorySections.tsx

- **Multi-repo Git actions (Repositories block)** [common] — One row per repository the thread changed or the user pinned, or per worktree in the thread's task folder. Each row shows the name, branch (or "Detached HEAD" / "Not a Git repository"), PR #, and +/- counts. aria-label "Repository {name}".
  - Rows expand only when Git actions are on or the row is pinned. One row is expanded at a time. An expanded row shows a full Git actions control (no Changes row) and, for pinned rows, "Remove from this thread".
  - 4 rows are visible, then "Show N more" / "Show fewer".
  - "Other repositories..." menu: "Loading repositories...", "No other repositories", or a list of repositories. Picking one pins it and expands it. In a task folder it adds a worktree instead: "Adding a worktree of {name}...", failure "Could not add {name}".
  - Empty states: "Repositories appear here once this thread changes them." / "This thread has no repository worktrees yet.".
  - A PR created from a row links under that repository.
  - Mobile offers the same through "Git controls", with "Add a tracked repository to this thread".
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/chat/ThreadRepositorySections.tsx, packages/client-runtime/src/state/threadRepositories.ts, docs/user/multi-repo-projects.md

- **"Git actions" visibility preference** [core] — The thread details item "Git actions" (id gitActions) is off by default on web and desktop. Turn it on from the card's right-click menu or from Settings → Appearance → "Thread details".
  - That settings row reads "Choose what the thread details card shows. On the card, right-click for this list or drag an item to move it." Its control is "{n} of {total} on" with a reset ("Reset thread details to default").
  - The "Repositories" item, split out of Git actions, defaults to the saved gitActions value if there is one, else on. "Changes" defaults to on.
  - Block ids "git" and "repositories" are in the versionControl group and can be reordered.
  - Observed (07): context menu "Show in thread details" with items Environment, Local checkout or worktree, Open in editor, Project scripts, Branch and pull request, Git actions (off), Repositories, Changes, Servers, Automations, Lineage, Side chats, Agent tasks (off), Usage limits (off), Context window (off), Machine load (off), and "Reset to default". The thread details card toggles with ⇧⌘B (tooltip "Toggle thread details (⇧⌘B)").
  - Driven: yes (07-thread-details-context-menu.png)
  - Source: apps/web/src/components/chat/threadDetailsItems.ts, apps/web/src/components/settings/ThreadDetailsItemsRow.tsx, docs/user/source-control.md

- **Automatically pull default branch** [common] — Row "Automatically pull" (switch, aria "Default automatic pull") in source-control project defaults.
  - Global description: "Keeps the default branch current when the checkout has no local changes or commits. Projects can override it." Project description: "Keeps this project's default branch current when the checkout has no local changes or commits."
  - Reset tooltip "Reset automatic pull to off". Default off.
  - The server checks at startup, then every fetch interval (default 30 s). It pulls (`--ff-only`) only when the project root is a repository on its default branch, has an upstream, has no local commits, is behind, and has a clean working tree. Otherwise it skips quietly (debug logs only).
  - Pacing: up to 4 roots at once. The next delay is 4× the run's duration, capped at 15 minutes, with backoff on failures. Skipped when background work is paused.
  - Switch titled "Automatically pull", aria "Default automatic pull". Description: "Keeps the default branch current when the checkout has no local changes or commits. Projects can override it." In project scope: "Keeps this project's default branch current…". The reset button has tooltip "Reset automatic pull to off". Default off. It can be set per project and shows "Mixed" across targets.
  - Driven: yes (54-settings-source-control.png)
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx, apps/server/src/serverRuntimeStartup.ts, apps/server/src/git/GitWorkflowService.ts, packages/contracts/src/settings.ts

- **Push hooks approval (agent PR creation)** [niche] — When an agent below Full access opens a PR through the app's pull-request tool, the push runs the repository's hooks only after a person approves.
  - The chat approval card is titled "Push hooks approval" and asks "Run this repository's push hooks?". Rows: "Branch", "Hook file" (paths relative to the checkout, for example .husky/pre-push), "Configured hook" (name and command).
  - The agent's question reads "Push {branch} and run this repository's hook file(s) … and its configured hook(s) … (contents {digest 8 chars})?".
  - A hook changed while the question is open is asked about again, up to 3 times. Then: "This repository's push hooks kept changing while approval was asked. Nothing was pushed."
  - Decline: "The person declined to run this repository's push hooks. Nothing was pushed and no PR was opened."
  - A client that cannot ask: hooks are skipped ("The repository's push hooks were not run, because this client cannot ask a person to approve them.").
  - Unreadable hooks: "Could not read the repository's push hooks. Nothing was pushed."
  - Git actions run by the user in the UI use the default policy, which runs all hooks.
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/chat/PushHooksApprovalDetails.tsx, apps/web/src/components/chat/TimelinePendingApprovalRow.tsx, apps/server/src/mcp/toolkits/pullRequests/handlers.ts, packages/client-runtime/src/state/threadRequests.ts

- **PR merge conflicts and updating from base** [common] — The PR row in thread details detects conflicts (open and mergeability "conflicting"):
  - Draft PRs show "Merge conflicts with {base}".
  - The row action becomes "Resolve" (pending "Preparing..."). Tooltip "Check the branch out and resolve the conflicts in a new thread", or "Resolve the conflicts in this thread" when acting in the current composer. In the current composer the toast is "Added to the composer" / "The task is in the composer. Read it over, then send.".
  - The PR detail page has a "Resolve conflicts" button.
  - The handoff prompt tells the agent to bring the branch up to date with the base "using this repository's convention", resolve every conflict, and verify the build before pushing.
  - Out-of-date bases show a warning: "This branch is out-of-date with {base} by N commits." and "Changes can be cleanly merged.", with buttons "Update branch" / "Update with rebase" (run on the host).
  - Rebase failure hint: "The host refused it. A rebase stops at the first commit that does not apply cleanly; updating with a merge commit may still work."
  - Watching tooltip: "Watching: the agent wakes when checks finish, someone comments, or the branch conflicts. Click to stop."
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/web/src/components/chat/ThreadDetailsPrRow.tsx, apps/web/src/components/pullRequest/pullRequestDetail.logic.ts, apps/web/src/components/pullRequest/PullRequestBaseBranch.tsx, apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx

- **Stash and discard** [niche] — The app has no stash or discard action for git. Error texts tell the user to "Commit, stash, or discard" the changes. The server's PR checkout refuses on a dirty tree: "This repository has uncommitted changes. Commit or stash them before checking out pull request #N here, or check it out in its own folder."
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/server/src/vcs/GitVcsDriverCore.ts, apps/server/src/git/GitManager.ts

- **Git error classification** [niche] — Failure reasons: authentication_failed, branch_already_exists, branch_checked_out_in_worktree, config_locked, host_key_unverified, not_a_repository, path_already_exists, push_hook_failed, push_rejected_by_remote, push_rejected_non_fast_forward, ref_name_conflict, ref_not_found, remote_unreachable, tag_would_be_clobbered.
  - Only fixed reasons and details reach the client. Raw git stderr can contain credentials, so it is never shown.
  - Other refusal reasons: branch-missing, head-moved, detached-head, head-is-base, not-pushed, unpushed-commits, push-failed, upstream-not-recorded, push-hooks-unreadable, body-not-written, and more.
  - Driven: no (described from code; this state was not reproduced)
  - Source: packages/contracts/src/git.ts, apps/server/src/vcs/GitVcsDriverCore.ts, packages/client-runtime/src/errors/git.ts

- **Mobile Git sheets** [common] — Mobile has its own sheets:
  - Overview: "Pull latest", "Review changes", "Branches & worktrees".
  - Branches: "New branch", "Create & checkout", "New worktree", "Worktree base branch", "Existing branches", "Load more", plus badges "Checked out in this thread", "Checked out in another worktree", "Default branch", "Local branch".
  - Commit: "Commit changes", placeholder "Describe your changes…", "Leave empty to generate a message automatically.", "Deselect all", "Commit on a new branch", and the note "You're on the default branch. You can create a new branch when committing.".
  - Mobile uses the client-runtime rules. They differ from web: a "View PR" item and quick action, the "Sync branch" label, and push is disabled when the tree has uncommitted changes ("Commit or stash local changes before pushing.").
  - Driven: no (described from code; this state was not reproduced)
  - Source: apps/mobile/src/features/threads/git/GitOverviewSheet.tsx, apps/mobile/src/features/threads/git/GitCommitSheet.tsx, apps/mobile/src/features/threads/git/GitBranchesSheet.tsx, packages/client-runtime/src/state/gitActions.ts

## Checkpoints, rewind and fork

- **Per-turn checkpoints (capture)** [core] — Each agent turn (run) gets a Git snapshot of the thread's working folder. A baseline is taken when the turn starts and a checkpoint when the run settles (completed, interrupted, cancelled or failed). Stopped runs also get a checkpoint, so they count as turns with a diff. Snapshots are hidden Git refs under `refs/<app>/orchestration-v2/checkpoints`, not commits on your branch. A checkpoint has status `ready`, `missing` (folder not a Git repo, side chat, or no snapshot), `error` (capture failed) or `stale` (thrown away by a rewind). The users never see this directly; it feeds turn diffs and file restore.
  - Limits: the baseline capture has a 5-second budget ("a workspace too slow for this starts without one"). After 2 capture timeouts on a folder, baselines are skipped. Object preparation is capped at 6 minutes. At most 6 repository scopes are captured at once per thread, with 2 concurrent writers.
  - A folder that was clean at HEAD is only noted (one `git status`) and snapshotted from that commit later.
  - At most 200 changed files per checkpoint go over the wire (`MAX_WIRE_CHECKPOINT_FILES`). Past that, `filesTotal {count, additions, deletions}` carries the full totals.
  - Driven: yes (28-diff-latest-turn.png). Seen through the Latest turn scope
  - Source: apps/server/src/orchestration-v2/CheckpointCaptureService.ts, apps/server/src/orchestration-v2/CheckpointService.ts, apps/server/src/checkpointing/CheckpointStore.ts, apps/server/src/orchestration-v2/WireProjection.ts

- **Turn diff excludes pulled-in changes** [common] — A turn's diff shows only what that turn wrote: its edits, commits and conflict fixes. Files brought in by `git pull`, merge or rebase during the turn are left out; the server compares against the paths the turn actually wrote. Binary files count as 0 additions and 0 deletions. A turn diff is capped at 10,000,000 bytes (`CHECKPOINT_DIFF_MAX_OUTPUT_BYTES`). A cut-off diff ends with the marker "\n\n[truncated]". Turn 1 (from turn count 0) uses the full-thread diff endpoint; later turns use the turn-diff endpoint.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/server/src/checkpointing/CheckpointDiffQuery.ts, apps/server/src/checkpointing/Diffs.ts, packages/contracts/src/checkpointDiff.ts, apps/web/src/state/queries.ts

- **Multi-repository checkpoints** [niche] — In a project that tracks several Git repositories (a task folder), each repository gets its own checkpoint scope. Only repositories that changed are recorded. A repository added mid-turn has no baseline, so its first checkpoint lists no files. A turn diff has a `diff` for the thread folder plus a `repositories[]` list (`name`, `repositoryPath`, `relativePath`, `diff`). A plain folder that is not a repo but holds tracked repos has only turn diffs (no branch or working-tree scopes).
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: packages/client-runtime/src/state/threadRepositories.ts, packages/contracts/src/checkpointDiff.ts, apps/server/src/orchestration-v2/CheckpointService.ts

- **"Edit from here" (rewind button on user messages)** [core] — This is a pencil icon button under a sent user message, with tooltip and aria-label "Edit from here". Web and desktop only; mobile has no rewind.
  - It shows only when the provider supports conversation rollback (`supportsConversationRollback !== false`).
  - It shows only on messages that started or queued a turn (`turn_start` or `queued_turn`), not on steer messages, and not on the message of a run that is still unsettled.
  - It does not show across history gaps or on inherited (forked) history.
  - The target is the checkpoint of the previous run. The first message targets turn 0 (thread start) when that checkpoint exists.
  - It is disabled while a rewind is running or while the agent is working.
  - Read-only timelines never show it.
  - Driven: yes (29-edit-from-here.png)
  - Source: apps/web/src/components/chat/TimelineUserMessageRow.tsx, apps/web/src/session-logic.ts, apps/web/src/components/chat/MessagesTimeline.logic.ts

- **Rewind confirmation dialog** [core] — Clicking the button opens a dialog titled "Edit from here?".
  - Default body: "Rewind chat to before this message. Your prompt and attachments return to the composer. “Revert files too” also undoes your own edits."
  - Multi-repo body: "Rewind chat to before this message. Your prompt and attachments return to the composer. “Revert repositories too” also undoes your own edits in this thread’s repository worktrees. Files in the project folder itself stay as they are."
  - Buttons: "Cancel"; a destructive-outline "Revert files too" (or "Revert repositories too"); and the primary "Revert and keep changes".
  - The file-revert button is disabled when:
    - the thread has no worktree (the server refuses file restore outside an isolated worktree);
    - the target checkpoint is conversation-only;
    - the target checkpoint is not `ready`, unless it is `missing` in a task folder whose repositories still have snapshots (then the label is "Revert repositories too").
  - Observed (29): title "Edit from here?", the default body text above, buttons "Cancel", "Revert files too", "Revert and keep changes".
  - Driven: yes (29-edit-from-here.png)
  - Source: apps/web/src/components/chat/ChatOverlayHosts.tsx (RevertConfirmHost), packages/client-runtime/src/state/threadRepositories.ts (rewindFileRestore), packages/client-runtime/src/state/threadCheckpoints.ts (findRevertCheckpoint)

- **What a rewind restores** [core] — The conversation is cut back to before the message.
  - Later runs get status `rolled_back`. Their checkpoints become `stale`. Their plans and tasks become `superseded`. The provider's context usage is reset.
  - The message's text, mentions, image and file attachments, terminal-context chips, thread and environment mentions, and diff review comments go back into the composer. If the composer already has text, the restored prompt is added after a blank line.
  - Restored attachments must fit the composer's attachment limit (`PROVIDER_SEND_TURN_MAX_ATTACHMENTS`).
  - After success the cursor goes to the end of the composer and it is focused.
  - With "Revert files too", the worktree is reset to the checkpoint, tracked and untracked files alike. Ignored files such as `.env.local` survive. A managed worktree that was deleted is recreated first.
  - It cannot undo external actions or the provider's separate memory (user docs).
  - Driven: yes (30-after-rewind.png). "Revert files too" was used; the conversation took a few seconds to update
  - Source: apps/web/src/components/chat/chatViewSend.ts (rewindToMessage), apps/web/src/components/chat/useTimelineRewind.ts, apps/server/src/orchestration-v2/CheckpointRollbackService.ts, docs/user/composer.md

- **Rewind pre-checks and client errors** [common] — These are shown as a thread error banner:
  - "This provider does not support reverting conversation history. Start a new thread instead."
  - "Reconnect {environment} before reverting checkpoints."
  - "Interrupt the current turn before reverting checkpoints."
  - "Wait for attachments to finish preparing before rewinding."
  - "The environment is not connected."
  - "Make room for this message's attachments in the composer before rewinding."
  - "The thread has changed. Select a message to rewind again."
  - "Timed out waiting for the thread to rewind." (timeout 120,000 ms)
  - Fallback: "Failed to revert thread state."
  - A rewind also needs the environment's operate scope (`AuthOrchestrationOperateScope`). On error the composer draft is left unchanged.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/chat/useTimelineRewind.ts, apps/web/src/components/chat/chatViewSend.ts, apps/web/src/components/ChatView.logic.ts (waitForRevertedMessage)

- **Server-side rewind failures** [common] — The server sends back a `checkpoint.rollback.fail` message, which shows as the thread error.
  - Shared workspace (exact copy): "File restore requires an isolated worktree. This workspace may contain changes from another thread or a side chat. Rewind the conversation without restoring files instead, or delete side chats you no longer need."
  - Git index lock: "Git's index is locked. Wait for other Git operations to finish, then try again."
  - Generic: "The provider could not roll back this conversation. Try again; if it keeps failing, check the provider and server logs."
  - Rejected at dispatch: "The preceding run has no file checkpoint. Rewind the conversation and keep file changes.", "The provider conversation cannot be restored to the start of this handoff.", "No active provider thread exists for rollback.", plus cases where the thread is deleted or archived, or the checkpoint is not found or is in the wrong scope.
  - A conversation-only rewind with a `missing` or `error` checkpoint is allowed. A file restore needs a `ready` checkpoint, or a `missing` one in a task folder whose repositories have snapshots.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/server/src/orchestration-v2/CheckpointRollbackService.ts, apps/server/src/orchestration-v2/CheckpointRestoreSafety.ts, apps/server/src/orchestration-v2/Orchestrator.ts, apps/server/src/vcs/VcsProcess.ts

- **Restore-isolation safety check** [niche] — Before restoring files, the server checks that no other thread uses the folder. A conflict blocks the restore. A conflict is any other non-deleted thread whose worktree, checkpoint scope folder or live session folder sits inside, or contains, the folders being restored. Exceptions:
  - Idle side chats with no command, file-change or tool items do not count.
  - Stopped subagents of this thread with no pending work do not count. App-owned completed subagents are skipped outright. Provider-native ones are checked for pending background tasks, including on ancestor sessions.
  - Failed subagents always count, because errored sessions can keep writing.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/server/src/orchestration-v2/CheckpointRestoreSafety.ts, apps/server/src/orchestration-v2/CheckpointRestoreSafety.test.ts

- **Multi-repo rewind and skipped repositories** [niche] — "Revert repositories too" restores every tracked repository that has a snapshot from before the target turn. Repositories changed by the discarded runs that have no earlier snapshot keep their changes. The user then sees a warning toast titled "Some repositories were not rewound".
  - One repo: "{repos} had no snapshot from before these turns, so it keeps the changes. Check the uncommitted changes there."
  - Several repos: "… so they keep the changes. Check the uncommitted changes there."
  - Files in a plain project folder (not a repo) are never restored.
  - If the repository list cannot be read, the rewind fails with the generic message.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/server/src/orchestration-v2/CheckpointRollbackService.ts, apps/web/src/components/chat/chatViewSend.ts, docs/user/multi-repo-projects.md

- **Provider-native revert (Codex)** [niche] — For Codex threads the server calls Codex's own revert. It pages `thread/turns/list` (descending, up to 100 per page), finds the oldest turn to drop, and calls `thread/revert {beforeTurnId}`. If there is nothing to revert it calls `thread/read`. Variants revert by turn count, after a kept turn id (safe to retry), or from known native turn ids. A repeated page cursor errors with "Thread history pagination repeated a cursor."; a missing kept turn errors with "Turn {id} is not in Codex thread {threadId}." Rewinding to thread start (turn 0) resets Claude to a fresh root session. A first prompt stopped before the provider started skips the provider rollback.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/server/src/provider/CodexThreadRevert.ts, apps/server/src/orchestration-v2/Adapters/CodexAdapter.ts, apps/web/src/components/ChatView.logic.ts

- **Fork from this response** [common] — A git-fork icon button on assistant messages, with tooltip and aria-label "Fork from this response". It creates a new thread titled "{title} fork" from that run and navigates to it if you are still on the source chat. The icon pulses while the fork runs. Errors:
  - "Failed to fork this response."
  - "The fork was created, but its thread data did not reach this client. Reconnect and try opening it from the sidebar."
  - The button shows only when the provider session's capabilities allow forking.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/chat/TimelineAssistantRows.tsx, apps/web/src/components/chat/useTimelineRewind.ts

## Diff pane, diff statistics and inline review comments

- **Opening the Diff pane** [core] — The Diff pane is a right-panel surface whose tab title is "Diff". Ways to open it:
  - The shortcut `mod+d` (command `diff.toggle`, active when the terminal is not focused) toggles it. Its label in keybinding settings is "Diff: Toggle". `rightPanel.toggle` is `mod+alt+b`.
  - The right panel "+" menu item "Diff", with letter shortcut "D". When unavailable it is disabled with "Available for Git repositories." or "Diff is only available for server threads in Git repositories."
  - The thread-details "Changes" row.
  - An "Open diff" button on a file-change tool row.
  - "Open diff" in the context menu of a file link in an assistant message.
  - A link to a local commit.
  - Proactive opening after a turn.
  - It is available when the folder is a Git repo, the project has tracked folders, or a turn changed tracked repositories.
  - Panel modes: inline (42vw, min 360px, max 560px), sheet, sidebar, embedded. In inline and sidebar mode on desktop the header is a window drag region.
  - Web and desktop only; mobile has a separate "Review changes" sheet.
  - Observed (21): the right panel "+" menu lists Browser B, Terminal T, Files F, Diff D, Pull request P, Linked items L, Device M, Side chat S.
  - Driven: yes (15-diff-panel-uncommitted.png, 21-add-panel-surface.png)
  - Source: packages/shared/src/keybindings.ts, apps/web/src/components/chat/useRightPanelActions.ts, apps/web/src/components/RightPanelTabs.tsx, apps/web/src/components/DiffPanelShell.tsx

- **Diff source (scope) picker** [core] — A dropdown button at the top left. Its aria-label is "Diff scope: {scope}". It shows "Changes", "Uncommitted", "Latest turn", "Turn N", "Tool call", or a commit's subject (fallback "Commit {sha7}").
  - "Changes": the branch compared with a base.
  - "Uncommitted": the working tree.
  - "Latest turn": follows the newest turn, and falls back to Changes while the thread has none.
  - "Turn" submenu: "Turn N" plus a short timestamp, newest first.
  - "Commits" submenu.
  - Picking Changes, Uncommitted or Latest turn becomes the default scope for threads without their own pick. That default starts as `branch`.
  - In a non-repo folder that holds tracked repos, only Latest turn and Turn are offered.
  - If the selected turn disappears (after a rewind), the selection moves to the latest turn.
  - If a rewind discards the selected tool call, the pane switches to Changes.
  - Selections persist per thread in localStorage `<app>:diff-panel-state:v1` (version 2).
  - Observed (16): "Changes", "Uncommitted", "Latest turn", "Commits ›". The setting persisted: after choosing Latest turn, later threads opened on it.
  - Driven: yes (16-diff-scope-picker.png, 28-diff-latest-turn.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/diffPanelStore.ts

- **Commits submenu** [common] — Lists the newest commits of the branch, up to 100 (`REVIEW_BRANCH_COMMIT_LIMIT`). Subjects are cut at 300 characters. Each row shows the subject, a relative time and the short SHA. The SHA links to the commit on the code host when the project has a known remote; that link opens externally and does not reselect the commit.
  - Footer messages: "Loading commits...", "No commits on this branch.", "Checking file access...", "This connection cannot read local diffs.", or the error text. When the list was cut: "Showing latest {count} commits".
  - The open menu keeps the list it opened with and refreshes for next time.
  - Picking the selected commit again returns to Changes.
  - Header: the short SHA (a link when possible). The aria-label of a SHA link is "Open commit {sha7}".
  - Requires a Git repository: "Review commit lists require a Git repository."
  - Observed (18): "No commits on this branch." on main compared with itself.
  - Driven: yes (18-diff-commits-submenu.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/server/src/review/ReviewService.ts, apps/server/src/vcs/GitVcsDriverCore.ts

- **Base ref ("compare against") picker** [common] — In the Changes scope the header shows "{head} → {base}" with a combobox. Its aria-label is "Change comparison target. Currently {base}". The group label is "Comparing {head} against {base}".
  - The default option is "Automatic".
  - Search placeholder: "Search refs...". Column headers: "Branch" and "Remote". Empty state: "No matching refs.".
  - When a branch exists both locally and remotely, a switch with aria-label "Use remote version of {ref}" picks between them. Remote-only refs show a check icon labelled "Remote only".
  - Local and remote refs are fetched only when the picker opens, 100 each. Enter selects the first match.
  - When the header is narrow (under 20rem) the head is hidden and only "vs" shows.
  - The chosen base is remembered per thread.
  - Observed (17): "Automatic" first, then column headers "BRANCH" and "REMOTE".
  - Driven: yes (17-diff-compare-target.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/lib/baseRefChoices.ts, apps/web/src/components/DiffPanel.browser.test.tsx

- **Repository picker** [niche] — In a Git scope with tracked repositories, a dropdown labelled "Repository: {name}" lists the project folder (named after the project, fallback "Project folder") and each repository. Switching repository clears a chosen commit or base ref. For a turn that changed several repositories, a second dropdown filters sections: "All repositories" or one repository, with its relative path shown. Under 30rem header width the stats and layout toggle hide so both pickers fit. Not on mobile.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/DiffPanel.tsx, packages/client-runtime/src/state/threadRepositories.ts, docs/user/multi-repo-projects.md

- **Header toolbar controls** [core] — From left to right:
  - The total diff stat, shown as "+x -y".
  - Refresh: tooltip "Refresh diff", "Refreshing diff…" while running; aria-label "Refreshing diff". Git scopes only.
  - Collapse or expand all: "Collapse all files" / "Expand all files".
  - Layout toggle group, aria "Diff layout", with "Stacked diff view" and "Split diff view". This writes the `diffLayout` setting.
  - Wrap toggle: "Enable line wrapping" / "Disable line wrapping"; aria "Enable diff line wrapping" / "Disable diff line wrapping". This is a session-only override of the `wordWrap` setting.
  - Whitespace toggle (pilcrow icon): "Hide whitespace changes" / "Show whitespace changes". Session-only; until used it follows `diffIgnoreWhitespace`.
  - Hide test files toggle.
  - File tree toggle: "Show file tree" / "Hide file tree".
  - Driven: yes (15-diff-panel-uncommitted.png, 20-diff-split-view.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/diffPanelStore.ts

- **Per-file collapse and header actions** [core] — Each file header has a chevron: "Expand diff" / "Collapse diff" (aria "Expand {path}" / "Collapse {path}"). Clicking the header body also toggles. Clicking the file name opens the file in the Files viewer, or in your editor when the file is outside the thread folder. A copy button shows "Copy path" (aria "Copy file path"), then "Copied". Right-clicking a file header gives "Open", "Reveal in …" (label depends on the OS) and an "Open with" submenu of editors; errors are "Could not open file" and "Unable to reveal file".
  - Fold state is kept per scope for the session.
  - Files that appear after you change a fold follow the default (`diffFilesCollapsed`).
  - Tool-call diffs always open expanded.
  - Observed (19): status badges M, A and D in the file tree; collapsed context rows read "More unchanged context may be available".
  - Driven: yes (19-diff-file-expanded-tree.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/components/DiffFilePathCopyButton.tsx, apps/web/src/components/diffs/diffHeaderClick.ts, apps/web/src/fileContextMenu.ts

- **File tree** [common] — An optional resizable side pane. Its open state is in localStorage `<app>.diffFileTreeOpen` (default off); its width is in `<app>:diff-file-tree-width` (default 40% of the pane; resize label "Resize Changes files"). Header: "Files" with a count, plus "Collapse all folders" / "Expand all folders". The tree's aria label is "{section} files". Single-child folders are merged into one row. Clicking a file scrolls the diff to it and expands it.
  - Driven: yes (19-diff-file-expanded-tree.png)
  - Source: apps/web/src/components/diffs/DiffFileTree.tsx, apps/web/src/components/diffs/diffFileTree.logic.ts, apps/web/src/components/DiffPanel.tsx

- **Hide test files** [common] — A flask-off toggle, shown only when the diff contains test files. Tooltip: "Hide test files", or when on "Show {count} hidden test file(s)". Stored in localStorage `<app>.diffHideTestFiles` (default false). A file you asked to reveal stays visible. If every file is a test file, the pane shows "{count} test file(s) hidden" and an inline "Show test files" button.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/diffs/useHideTestFiles.ts, apps/web/src/components/DiffPanel.tsx

- **Large diffs, lazy loading and limits** [common] — Git scopes first fetch file metadata only, then load patches for 4 files (`INITIAL_FILE_COUNT`). More load as you scroll, 600px before they come into view, with skeleton headers (status label "Loading diff…").
  - Server caps: 120,000 bytes for a review patch, 1 MiB for a single file's diff, 16 MiB for metadata, and untracked files capped at 5,000 files and 256 MiB.
  - A partial file shows an info icon labelled "Partial diff preview" with tooltip "This file is too large to show in full. Counts include all changes."
  - A file that failed to load shows a retry button, "Retry loading diff".
  - Banners: "This preview exceeds the size limit. Changes shown are incomplete." and, when exact totals are known, "... Totals include all changes."
  - Untracked-file banners: "Showing tracked changes. Checking untracked files..." and "Showing tracked changes. Untracked changes could not be loaded. Refresh to retry."
  - Expanding context in a file that changed since load: "This file changed since the diff was loaded. Refresh the diff to expand it."
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/diffs/useReviewFilePatches.ts, apps/web/src/components/diffs/DiffFileStatus.tsx, apps/server/src/vcs/GitVcsDriverCore.ts, apps/web/src/lib/diffFileContents.ts

- **Diff pane empty, loading and error states** [core] — Messages:
  - No thread: "Select a thread to inspect turn diffs."
  - Not a repo and no repository changes: "Turn diffs are unavailable because this project is not a git repository."
  - A turn is selected but none exist: "No completed turns yet."
  - No file access: "This connection cannot read local diffs." (while checking: "Checking file access...")
  - Empty result: "No net changes in this selection." or "No patch available for this selection."
  - Unparseable patch: "Unsupported diff format. Showing raw patch." or "Failed to parse patch. Showing raw patch." The raw text is then shown in a pre block, max 72vh.
  - Loading labels (skeleton): "Loading tool call diff...", "Loading checkpoint diff...", "Loading uncommitted changes...", "Loading commit...", "Loading changes..." (the last one is inferred from a cut-off string).
  - Errors appear in red above the content.
  - Driven: yes (22-worktree-thread-starting.png). "No net changes in this selection." seen
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/components/DiffPanelShell.tsx, apps/web/src/lib/diffRendering.ts

- **Tool-call diff** [common] — The "Open diff" button on a file-change row shows that single tool call's recorded patch in the pane (scope label "Tool call"). Absolute paths are made relative to the workspace. Codex's raw add/delete contents and bare hunks are turned into normal patches. If the provider recorded file contents but no patch, the pane says "The provider recorded file content without a diff." with labelled blocks ("Empty content." when blank). If files are missing from the recorded patch: "This tool call changed {recorded} files. The recorded patch omits {omitted} of them." Works for side chat and subagent threads too.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/lib/toolCallDiff.ts, apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/components/chat/useRightPanelActions.ts

- **Image previews in diffs** [niche] — Changed image files with no text hunks, in the Uncommitted or Changes scope, show the current working-tree image inline. Not for commits, deleted files or turn diffs.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/DiffPanel.tsx

- **Find in diff** [common] — Click into the diff and press `mod+f` to search all loaded files. Matching files unfold; Enter and Shift+Enter move between matches (user docs). Search is part of the diff viewer library; matches are highlighted in orange (#ff9632 at reduced opacity). The app's `chat.find` (`mod+f`, scoped to the timeline) and `preview.find` are separate commands. The diff viewer also lists Space and Shift+Space as keyboard shortcuts.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: docs/user/diffs.md, apps/web/src/components/diffs/StyledDiffCodeView.tsx, packages/shared/src/keybindings.ts

- **Live refresh** [common] — The pane stays mounted while hidden and runs no queries while hidden. Showing it re-checks the diff unless it was read within the minimum refresh interval. Git diffs also refetch when the workspace or Git status changes. Turn diffs are cached per turn.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/hooks/useLiveRefresh.ts, apps/web/src/components/DiffPanel.browser.test.tsx

- **No revert-file or discard-hunk actions** [niche] — The Diff pane has no per-file revert, hunk discard or staging. The only way to undo files is rewind ("Revert files too"). Commit and stage actions live in Git actions (another area).
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/DiffPanel.tsx

- **File links in assistant messages open the turn diff** [common] — A file link in an assistant message offers "Open diff" (context-menu id `open-in-diff`) when exactly one recent turn changed that file. A bare file name matches only if one changed file ends with it and the turn's file list was not truncated. The search never falls back past an ambiguous or incomplete turn. The pane opens on that turn and scrolls to the file.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/ChatMarkdown.tsx, apps/web/src/components/chat/MarkdownFileLink.tsx

- **Local commit links open in the Diff pane** [niche] — Clicking a code-host commit link for the thread's repository (when "Open pull requests in [the reference app]" is on) checks the commit locally and opens it in the Commits scope. If the commit is not in the workspace, the app opens the PR or shows an info toast "This commit is not in the thread's workspace" with an "Open link" action. `Cmd/Ctrl+Click` always opens the browser.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/lib/openPullRequestLink.ts, docs/user/source-control.md

- **Diff stat label** [core] — "+N" in the addition color and "-N" in the deletion color, monospace, aria "{additions} additions, {deletions} deletions". The compact form shows exact numbers below 1,000, then "1.2k", "12k", "2.3m", "1.2b". Thread-detail rows use exact counts below 100,000, then the compact form. Layout is "aligned" (two 4ch columns) or "inline".
  - Driven: yes (08-thread-details-git-actions.png, 15-diff-panel-uncommitted.png)
  - Source: apps/web/src/components/chat/DiffStatLabel.tsx

- **Thread details "Changes" row** [common] — In thread details, a "Changes" row (item id `changes`, visible by default) shows the base ("Uncommitted" or "vs {ref}") and "+x -y" totals. It reads the same branch diff as the pane. A tooltip shows the change breakdown. Clicking opens the Diff pane on the default scope. Each repository row shows its branch (or "Detached HEAD" / "Not a Git repository"), an optional PR number, and a "+x -y" stat (aria "Repository {name}").
  - A thread details row: "Changes", then a base label ("Uncommitted" or "vs {ref}"), then +N / -N. Its aria-label is "{n} additions, {n} deletions". A tooltip shows a per-file-kind breakdown grid. Clicking opens the diff panel.
  - Totals prefer the diff panel's branch-range preview, with the same whitespace setting and remembered base. Otherwise they use branch totals when non-zero, else the working tree.
  - Shown when the "Changes" item is on (default on), even if Git actions are hidden.
  - Observed (08): tooltip breakdown "Docs +2 -0" / "Total +2 -0". In a worktree the row read "Changes vs main"; with a remote "Changes vs origin/main".
  - Driven: yes (08-thread-details-git-actions.png, 24-worktree-thread-details.png, 33-git-actions-with-remote.png)
  - Source: apps/web/src/components/GitActionsControl.tsx, apps/web/src/components/chat/ThreadRepositorySections.tsx, apps/web/src/components/chat/threadDetailsItems.ts, apps/web/src/components/GitActionsControl.logic.ts

- **Tool-row file change counts** [common] — An expanded file-change row lists the files, shows "+x -y" (classes `text-diff-addition` and `text-diff-deletion`) and an outline "Open diff" button.
  - In v0.1.17 the timeline has no "N files changed" summary card per turn and the sidebar rows show no diff stats. `apps/web/src/lib/turnDiffTree.ts` (a per-folder tree with summed stats, compacted single-child folders, natural sort) is used only by its test.
  - Driven: yes (27-turn-work-expanded.png)
  - Source: apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/lib/turnDiffTree.ts

- **Inline review comments: create** [core] — With the pane free of other drafts, select lines or click the gutter button to start a comment. A draft box opens under the selection.
  - Placeholder: "Add a comment…". Aria: "Comment on lines {range}".
  - Hint: "⌘ + Enter to send" on Mac, "Ctrl + Enter to send" elsewhere.
  - Buttons: "Cancel", "Quote" (adds the selected code to the prompt with no text needed), "Comment" (needs text).
  - Escape cancels. Dictation is supported when an environment is connected.
  - Range labels: "+12", "-3 to -5", "12 to 15", "line", "N lines".
  - Line selection is turned off while a draft is open. Drafts survive hiding the pane.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/diffs/AnnotatableCodeView.tsx, apps/web/src/components/diffs/DiffCommentAnnotation.tsx, apps/web/src/components/diffs/commentSubmitShortcut.ts

- **Inline review comments: queued in composer** [core] — A submitted comment becomes a composer context chip labelled "{basename} L12 to L15" (with " (before)" for deleted lines). It also shows inline in the diff with a message icon and a trash button, "Delete comment".
  - Text is capped at 16,000 characters and the quoted excerpt at 32,000; longer content gets "\n… truncated …".
  - When the diff refreshes, queued comments move to follow the lines they quote.
  - Each comment records the section: "Turn N", "Tool call", "Changes", "Uncommitted" or a commit.
  - Comments come back into the composer on rewind.
  - The agent receives a `<review_comment sectionId sectionTitle filePath startIndex endIndex rangeLabel>` block with the text and a fenced diff.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/reviewCommentContext.ts, packages/shared/src/reviewCommentFormat.ts, packages/contracts/src/composerContext.ts, apps/web/src/lib/composerContextRecords.ts

- **Review comment card in sent messages** [common] — A sent message shows each comment as a card: the workspace-relative file path, "{section} · {range}", the comment text as markdown, and the quoted lines as a unified mini diff. File comments (not diffs) show a fenced code block instead. Section names include "File comment", "File excerpt", "Review guide" and "PR #N review".
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/components/chat/UserMessageReviewCommentCard.tsx

- **Proactive panels** [common] — Setting off by default. When on, the right panel opens by itself:
  - active subagents first;
  - then linked pull requests;
  - otherwise the Diff pane (default scope) when a just-completed turn changed at least 3 files or at least 50 lines. Interrupted or failed turns do not count.
  - A panel you opened or closed yourself since then wins. Opening waits while the thread detail, capabilities or checkpoint are still loading.
  - Following a newly linked PR in an already-open PR panel happens even with the setting off.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/web/src/hooks/useProactivePanels.ts, apps/web/src/components/ChatView.logic.ts (resolveProactiveTurnDiffAction)

- **Settings → Diffs & pull requests page** [common] — Route `/settings/diffs`, nav label "Diffs & pull requests". Section "Diffs":
  - "Diff layout": "Show diffs stacked or side by side. The toggle in the diff toolbar changes this too." Options "Stacked" / "Split". Reset: "Reset diff layout to default".
  - "Hide whitespace changes": "Set whether the diff panel ignores whitespace-only edits by default." Switch aria "Hide whitespace changes by default".
  - "Default diff file state": "Start with files expanded or collapsed when opening diffs or a pull request's Code tab." Options "Expanded" / "Collapsed".
  - "Diff colors": "Choose colors for additions and deletions, including change counts." Options "Red & green (default)" / "Blue & orange".
  - Section "Pull requests":
    - "Open subagents, pull requests, and changes panels proactively": "Open active subagents and linked pull requests first. Otherwise, open Changes for edits to at least 3 files or 50 lines."
    - "Open pull requests in [the reference app]": "Clicking a pull request link opens it in [the reference app]. Turn off to open pull request links like any other link, on your git host."
  - Every row has a reset button and can be found in settings search.
  - Observed defaults: Diff layout "Stacked", Hide whitespace changes on, Default diff file state "Collapsed", Diff colors "Red & green", proactive panels off, open PRs in the app on.
  - Driven: yes (56-settings-diffs.png, 56-settings-diffs-2.png)
  - Source: apps/web/src/components/settings/SettingsPanels.tsx (DiffsSettingsPanel, DiffColorsSettingsRow), apps/web/src/components/settings/IntegrationsSettings.tsx, apps/web/src/components/settings/settingsSearch.ts

- **Mobile review sheet** [niche] — The mobile app has a "Review changes" sheet instead of the Diff pane. It offers "Uncommitted", "Changes", "Latest turn", "Turn N" and "All repositories" / "Repository" pickers, "Show/Hide changed files", "Show/Hide test files", and "Refresh current diff". You tap one line, then another to select a range ("Tap another line to select a range"). Comment actions: "Comment on selection", "Quote selection in composer", placeholder "Leave a comment...". Empty states: "No review diffs", "This diff is empty.", "Only test files changed", "This thread has no ready turn diffs and the worktree diff is empty.". Mobile has no rewind.
  - Driven: no (described from code; this path was not reached with the throwaway repo)
  - Source: apps/mobile/src/features/review/ReviewSheet.tsx, apps/mobile/src/features/review/review-section-menu.ts, apps/mobile/src/state/reviewTurnDiffs.ts

## Pull requests: list, detail and review

- **Pull requests page (route and layout)** [core] — Route `/pull-requests`, on web and desktop. You open it from the sidebar navigation entry or from the command palette item "Open pull requests" (search terms include review, merge, branch). The palette restores your last saved list preferences. The page has a list column with the heading "Pull requests" and an inline right panel of PR tabs. The panel is a resizable split whose default width is half the window. If you scroll the list, the header condenses into a breadcrumb with compact filter menus (aria "Filter by state", "Filter by involvement", and "Filter by host" when there are more than 2 host options) and a collapsible search icon "Search pull requests". Cmd/Ctrl+F focuses the visible search field unless a dialog or menu is open. The refresh button is "Refresh pull requests". With no PR selected, the right-panel toggle tooltip says "Select a pull request first". Panel shortcuts work here: `rightPanel.close`, `rightPanel.toggle` and `rightPanel.toggleMaximized`. A closed panel opens straight into maximized. Showing a guide also maximizes the panel. The panel supports tab close, close others, close to the right, close all and reorder.
  - URL search params: `selectedUrl` (≤4096 chars), `involvement` (all|reviewing|authored, default all), `state` (open|closed|merged|all, default open), `sort`, `repository` (≤200), `number`, `projectId`, `environmentId`, `host`, `selectedProjectId`, `selectedHost`, `selectedEnvironmentId`, `q`, `draft` (only|hide), `review` (approved|changes-requested|review-required|none), `checks` (passing|failing), `author`, `labels` (max 10 unique, case-insensitive; text fields cut to 200 chars on grapheme boundaries).
  - Observed (41): empty state "No pull requests" / "Pull requests from every project in this workspace appear here." with "Check again". After a GitHub project was added, rows appeared under "Others 99" (43).
  - Driven: yes (41-pull-requests-page.png, 43-pr-list.png)
  - Source: apps/web/src/routes/_chat.pull-requests.tsx, apps/web/src/components/pullRequest/PullRequestsPage.tsx, apps/web/src/components/pullRequest/PullRequestsColumn.tsx

- **List search and query qualifiers** [core] — The search field has placeholder "Search pull requests, or label:bug" and is debounced 250 ms. Pressing Enter on a PR URL or reference opens that PR directly. Otherwise the text is searched on every host. Supported qualifiers:
  - `label:` (comma lists; `-label:` excludes)
  - `author:`
  - `draft:true|false`
  - `is:draft` (`-is:draft` hides drafts)
  - `review:approved|changes_requested|required|none`
  - `checks:`/`status:` with success/passing/failure/failing
  - `type:pr` is ignored.

  GitHub-only qualifiers are dropped silently so a pasted GitHub query still works: archived, assignee, base, head, repo, sort, state, involves, review-requested, and others. Each qualifier takes at most 10 values of 200 chars each. Typed qualifiers override the Filters menu values. Picking a menu value removes the matching typed qualifier. Rows found because the description matched show "Matched in the description". While the host search runs, a ghost list shows "Searching every host for “{query}”". The query is shown cut at 48 chars.
  - Driven: yes (41-pull-requests-page.png). Placeholder only; qualifiers not typed
  - Source: packages/client-runtime/src/pullRequestQuery.ts, apps/web/src/components/pullRequest/pullRequestList.logic.ts, apps/web/src/components/pullRequest/PullRequestListEmptyState.tsx

- **State, involvement, provider and sort controls** [core] — State options: "All", "Open", "Closed", "Merged" (default Open). Involvement options: "All", "Reviewing", "Authored" (default All). The provider menu (aria "Filter by provider") has the trigger "All" and lists each host. A host that cannot be read shows "This host could not be read." or the host's own detail. The Sort menu (aria "Sort pull requests", trigger "Sort") offers:
  - "Merge readiness" (ready, the default)
  - "Blocked on me"
  - "Recently updated"
  - "Newest shown"
  - "Oldest shown"
  - "Largest shown"
  - "Smallest shown"

  List preferences persist per device in localStorage (key `<prefix>.pullRequests.preferences`).
  - Observed sort menu (42): "Merge readiness", "Blocked on me", "Recently updated", "Newest shown", "Oldest shown", "Largest shown", "Smallest shown". Provider menu default "All". Scrolled header condenses to "Pull requests / Open / All".
  - Driven: yes (42-pr-sort-menu.png, 42-pr-provider-menu.png, 43-pr-list.png)
  - Source: apps/web/src/components/pullRequest/pullRequestListOptions.ts, apps/web/src/components/pullRequest/pullRequestListPreferences.ts, apps/web/src/components/pullRequest/PullRequestCompactFilterMenu.tsx

- **Filters menu** [common] — The "Filters" menu has these sections:
  - Draft: "Drafts only" / "Hide drafts".
  - Review decision: "Approved", "Changes requested", "Review required", "No reviews".
  - Checks: "Passing", "Failing".
  - Author: searchable, placeholder "Search authors", default "Anyone". Errors: "No authors found", "Couldn't search authors on the host". Options show "{count} merges loaded".
  - Labels: multi-select, "Search labels". Errors: "No labels found", "Couldn't search labels on the host". The trigger shows "{count} selected".
  - Server: "All servers" plus each environment.
  - Project: "All projects", in sidebar group order.
  - Host.

  Option search is debounced 250 ms. The server returns at most 100 filter options.
  - Observed defaults (42): State Open, Involvement All, Author Anyone, Labels Any, Draft All, Review All, Checks All, Project All projects.
  - Driven: yes (42-pr-filters-menu.png)
  - Source: apps/web/src/components/pullRequest/PullRequestListFilters.tsx, apps/server/src/pullRequest/PullRequestService.ts

- **Saved views** [common] — A Views menu, shared with the Issues page. "Save current view" stores the current involvement, state, environment, project, host, q, draft, review, checks, author, labels and sort. Views are stored per device in localStorage (key `<prefix>.pullRequests.savedViews`). The name placeholder is "PRs Requesting My Review". The same text is suggested as the name when involvement is Reviewing. A view counts as active when its normalized preferences match the current ones (label order ignored). Applying a view replaces the list scope but keeps the selected PR.
  - Driven: yes (42-pr-views-menu.png). No view saved
  - Source: apps/web/src/components/pullRequest/pullRequestSavedViews.ts, apps/web/src/components/SavedViewsMenu.tsx

- **Grouped list and list rows** [core] — With involvement All, rows are grouped under "Authored", "Review requested" and "Others". Each group header shows a count. With other involvement values the list is flat. The first 24 rows paint first and the rest are deferred. Each row shows:
  - the state icon and title
  - repo/project, a provider icon when there are several hosts, and an environment label when there are several servers
  - labels and a stack popover badge
  - the updated time and a diff stat
  - a status phrase: "Checks failing", "Checks running", "Checks passing", "Review required", "Ready to merge", "Your review", or a conflict tooltip "Conflicts with {base}".

  Hovering a row prefetches its detail. The page size is 99 rows, growing by 99 up to 500 per read. Footer states: "Updating pull requests", "Loading more", the button "Load more pull requests", and the cap message "Narrow your search to find more pull requests.". A read error with rows already shown gives a warning strip "{env}: {error} Showing the last pull requests loaded." with "Open settings" (auth failures) and "Retry".
  - Observed (43): rows show title, "#n", author, repository, relative time, "+1 -0" and review state such as "Approved"; footer "Load more pull requests".
  - Driven: yes (43-pr-list.png)
  - Source: apps/web/src/components/pullRequest/PullRequestListGroups.tsx, apps/web/src/components/pullRequest/PullRequestRow.tsx, apps/web/src/components/pullRequest/pullRequestList.logic.ts

- **List empty, loading and unavailable states** [core]
  - Loading: a ghost list of 7 rows, "Loading pull requests…".
  - Servers too old: "Pull requests unavailable" / "Update your <app> servers to browse pull requests.".
  - Load error: "Could not load pull requests", with the error text and buttons "Open settings" (links to Settings → Source control for that machine on auth failures), "Retry", and optionally "Open on {host}".
  - No projects: "No projects in this workspace" / "Add a project, and the pull requests from its repository appear here." with an "Add project" button that opens the palette's add-project flow.
  - No matches for a query: "Nothing matches “{q}”" / "The hosts were searched for it. Try fewer words, or search by number, author or branch." with "Clear search" and "Check again" ("Checking...").
  - Filtered empty: "Nothing under these filters" / "Widen the state, involvement or project filter to see more.".
  - Unfiltered empty: "No pull requests" / "Pull requests from every project in this workspace appear here.". Both may show "Load more pull requests" and "Check again".
  - Driven: yes (41-pull-requests-page.png)
  - Source: apps/web/src/components/pullRequest/PullRequestListEmptyState.tsx, apps/web/src/components/pullRequest/PullRequestsUnavailableState.tsx, apps/web/src/components/pullRequest/PullRequestGhosts.tsx

- **Speed actions (hold Shift)** [common] — Holding Shift alone (no Cmd, Ctrl or Alt) shows quick-action buttons on each row, in a group labelled "Quick actions for pull request #{n}". Buttons depend on state:
  - open, not draft: "Close", "Merge"
  - draft: "Close", "Ready for review"
  - closed: "Reopen"
  - merged: none

  Only actions the host offers are shown. Tooltips are "Merge immediately", "Ready for review immediately", "Reopen immediately", and for Close "Close immediately, or drag across rows to close several". Accessible names are "Close #{n}", "Merge #{n}", "Ready for review #{n}", "Reopen #{n}". These run with no confirmation. Merge uses the first allowed method in this order: project default, then last-selected method, then host allowed list. If no method is allowed it fails with "No merge method is available for this repository.". On a stacked PR, Merge is aria-disabled with the tooltip "Open this pull request to merge its stack". Buttons are disabled without write permission. Web and desktop only.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestSpeedActions.tsx, apps/web/src/components/pullRequest/pullRequestList.logic.ts

- **Shift-drag to close several PRs** [niche] — While holding Shift, press on a row's Close button and drag at least 6 px vertically to sweep rows. Swept rows are only open PRs in the same group that the host can close and that have no pending action. Releasing the pointer closes them all as a batch. A toast reports "Closed {closed} of {total} pull requests" or "Closed {n} pull requests". Escape cancels. Moving the pointer outside the list horizontally cancels and closes nothing. The sweep also cancels when the filter, query or sort changes. The user docs describe this as GitHub-list only on web/desktop. In code the rule is whether the host offers close.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestsPage.tsx, apps/web/src/components/pullRequest/usePullRequestActions.ts, docs/user/source-control.md

- **PR detail panel shell and header** [core] — Tabs (aria "Pull request tabs"), in this order: "Summary", "Guide", "Timeline", "Code", "Artifacts". Default is Summary.
  - Guide appears only when review guides are enabled.
  - Code appears only if the host offers diffs.
  - Artifacts appears only if the host offers artifacts (GitHub).

  An unavailable tab falls back to Summary. A link with an anchor (comment, commit, file) opens the matching tab. Header parts:
  - crumbs: "Back to pull requests" or "Back to this thread's pull requests", "Open pull request #{n} on host", "Open {repo} repository"
  - a "Private" badge
  - the title, editable by those allowed: "Edit title", Save/Cancel; error "The host refused the new title."
  - base/head branch, with "Copy pull request branch" → "Branch name copied"
  - a "Copy checkout command" button → "Checkout command copied"
  - counts: "{n} changed files", "{n} comments", "{n} commits", "{n} approvals"
  - a checks summary "Checks: {summary}"
  - a collapse control "Collapse pull request panel"

  A reference that is not found shows "Pull request #{n} not found" / "It may be an issue rather than a pull request, or this account can't see it.". The panel caches the last 20 PR details per device for instant reopen. Terms switch to "merge request"/"MR" on GitLab-like hosts and "change request" on others.
  - Observed (44): "Approve", "Check out ▾", "⋯"; "gh pr checkout 11883" copy chip; "master ← master"; "1 file +1 -0"; tabs Summary, Timeline, Code, Artifacts (Guide hidden while review guides are off).
  - Driven: yes (44-pr-detail-summary.png)
  - Source: apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx, apps/web/src/components/pullRequest/PullRequestDetailCrumbs.tsx, apps/web/src/components/pullRequest/PullRequestDetailLayout.tsx, apps/web/src/components/pullRequest/PullRequestTitleEditor.tsx

- **Primary header action, merge button and inline confirms** [core] — The header shows one main control, depending on PR state:
  - "Resolve conflicts" ("Preparing..."). Opens a checkout thread with a resolve task.
  - "Ready for review" for drafts.
  - "Auto-merge" when checks are still running ("Enabling...", "Confirm auto-merge?").
  - A merge button labelled with the selected method: "Merge", "Squash and merge", "Rebase and merge", "Fast-forward merge". States "Merging...", "Confirm merge?".
  - A Merged/Closed badge.

  When auto-merge is armed, a badge with the method label ("Auto-merge (squash and merge)" and so on) has the tooltip "{label}: the host will merge this on its own once its requirements are met". When a merge is blocked, the button is aria-disabled and the tooltip gives the reason.

  Inline confirm: the first click arms the button and changes its label to "Confirm …?". A second click on the same element runs the action. Arming lapses after 3000 ms, on Escape, on a click outside, or on window blur.

  Merges are pinned to the head SHA on screen. When the host has a newer head, a warning shows "New commits were pushed. A merge or review still applies to {sha7}." with a "Load new commits" button that re-reads from the host and moves the pin.
  - Driven: yes (44-pr-detail-summary.png). Seen, not clicked (public repository, no merge rights)
  - Source: apps/web/src/components/pullRequest/PullRequestDetailActions.tsx, apps/web/src/components/pullRequest/useInlineActionConfirm.ts, apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx

- **Approve button and approve fork workflows** [common] — Header button "Approve" → "Confirm approve?" → "Approving...". It submits an approve review with an empty body, pinned to the expected head SHA. Toasts: "Review submitted", or "The review could not be submitted". Afterwards a badge shows "You approved". If pending line comments or a review summary exist, the button becomes "Finish review", which opens the review composer. For users without write access, an advisory says "Without write access, your approval is visible but doesn't count toward required reviews.". On GitHub, when fork workflow runs need approval, a warning button "Approve workflows to run" → "Confirm approve?" → "Approving..." appears. Success toast: "Workflows approved". Failure: "Could not approve workflows" with the hint "The host refused it. Check that you have Actions write access and that these workflow runs are still awaiting approval.".
  - Driven: yes (44-pr-detail-summary.png). Seen, not clicked
  - Source: apps/web/src/components/pullRequest/PullRequestDetailActions.tsx, apps/web/src/components/pullRequest/pullRequestPresentation.tsx

- **Actions (⋯) menu** [core] — The trigger is "More pull request actions" ("Refreshing pull request" while refreshing). Items, in order:
  - Thread link items (see Thread links).
  - "Refresh".
  - "Ask a question" ("Opening..."), with the subtext "Adds the pull request to this thread's composer." or "Opens a thread that knows which pull request you mean.".
  - "Explain this PR" with the subtext "A walk through the diff and what to read closely.".
  - "Fix findings in a thread" or "Fix findings in this thread" ("Preparing...").
  - "Write guide", "Rewrite guide" or "Writing guide..." (only when guides are enabled).
  - An environment radio picker, when PR sharing allows acting from another machine.
  - "Allow edits from maintainers" checkbox (fork PRs), with the hint "Maintainers can push to this branch. If your fork has workflows, this can also give access to its secrets." and "Saving…". Error: "Could not save maintainer access".
  - For open PRs: "Ready for review" or "Convert to draft"; "Merge now" → "Confirm merge?"; "Enable auto-merge" → "Confirm auto-merge?", or "Disable auto-merge" / "Remove from queue" (merge queue) when armed; a merge-method radio group listing only allowed methods (the choice is remembered on this device as the last-selected method).
  - "Open on {host}".
  - "Copy link", showing the shortcut for `thread.copyReference`.
  - "Copy PR number", showing the shortcut for `pullRequest.copyNumber`.
  - Destructive state items: "Close pull request" → "Confirm close?"; "Reopen pull request" (closed); "Revert changes" → "Confirm revert?" (merged, GitHub).
  - "Delete branch" ("Deleting branch...") with the head branch name as subtext, or "Reconnect to delete this branch" when disconnected. It needs a confirm dialog: "Delete branch {branch}?" / "This deletes {branch} from {repo}. Local branches and worktrees are not changed.". Success toast: "Branch deleted".
  - Observed (46): Link to thread, Refresh, Ask a question, Explain this PR, Fix findings in a thread, Open on GitHub, Copy link ⇧⌘C, Copy PR number ⇧⌘K.
  - Driven: yes (46-pr-more-actions.png)
  - Source: apps/web/src/components/pullRequest/PullRequestActionsMenu.tsx, apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx

- **Action toasts and failure hints** [common] — Success toasts:
  - "Merge requested"
  - "Marked ready for review"
  - "Converted to draft"
  - "Pull request closed" / "Pull request reopened"
  - "Branch updated with the base branch"
  - "Auto-merge enabled" / "Auto-merge disabled"
  - "Revert pull request opened"
  - "Branch deleted"
  - "Workflows approved"

  Failure toasts:
  - "Could not merge this pull request", with the hint "The host refused the merge. Check that you have write access, that the checks it requires have passed, and that the branch is not conflicting."
  - "Could not mark this ready for review" / "Could not convert this to a draft"
  - "Could not close this pull request" ("…or that you opened it.")
  - "Could not reopen this pull request" ("…and that the branch still exists.")
  - "Could not update this branch"
  - "Could not enable auto-merge" ("Check that auto-merge is enabled for this repository and that you have write access.")
  - "Could not disable auto-merge"
  - "Could not open a revert pull request" ("…that this pull request was merged on the host.")
  - "Could not delete this branch"

  Host support: auto-merge on GitHub, GitLab and Azure DevOps. Revert PRs and workflow approval on GitHub. Bitbucket cannot reopen declined PRs. Azure DevOps comments must be edited on the host.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/usePullRequestActions.ts, docs/user/source-control.md

- **Base branch freshness / update branch** [common] — Status lines: "Changes can be cleanly merged.", "This branch is out-of-date with {base} by {n} commits.", or "Conflicts with {base}". Buttons: "Update branch" (merge method) and "Update with rebase". Which appear depends on the update methods the host offers (merge|rebase). A stacked PR shows "Stacked pull request" / "Stacked on {base}".
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestBaseBranch.tsx

- **Checks popover** [common] — The trigger is "Checks: {summary}" or "Open checks: {summary}". Summaries:
  - "{passed} of {total} passing" / "All checks passed"
  - "{failed} of {total} failing"
  - "{pending} of {total} running"
  - "{n} of {total} awaiting action"
  - "{n} workflows awaiting approval"
  - "No checks reported"

  Check statuses: Passed, Failed, Cancelled, Running, Skipped, Neutral. Failing and running checks are listed first. Completed ones collapse behind "Show all" / "Show less". Each check has a "Details" link. Other strings: "Loading checks…" and a stale note "Check details are out of date. Refresh the pull request to update them.". On failing checks, a "Fix" action hands off to an agent.
  - Driven: yes (44-pr-detail-summary.png). Only the "No checks reported" state
  - Source: apps/web/src/components/pullRequest/PullRequestChecksPopover.tsx, apps/web/src/components/pullRequest/pullRequestPresentation.tsx, apps/web/src/components/pullRequest/pullRequestDetail.logic.ts

- **Summary tab** [core] — Sections:
  - "Reviewers" (picker).
  - "Labels" (picker).
  - "Description", rendered Markdown. Empty shows "_No description provided._". "Edit description" opens a Markdown editor (placeholder "Describe this pull request", Save/Cancel, "Nothing to preview.").
  - Checks summary.
  - "Comments ({n})", with sort "Newest first"/"Oldest first" (aria "Show oldest comments first" / "Show newest comments first").

  The "Filter comments" menu has toggles "Bot comments" and "Resolved or dismissed", both off by default and stored per device. The button shows "{n} hidden". Paging: "Show only 10 recent conversations", "Show {shown} older conversations ({n} hidden)". Empty and filter states: "No comments yet.", "The only comment is hidden by the filter.", "All {n} comments are hidden by the filter.". A partial thread says "This conversation is only partially loaded. {n} comments are loaded; open it on the host to read the rest.". Per-comment actions: "Open comment on host", "Edit comment", "Add to chat", "Fix in a thread", replies, "Show full comment" / "Show less". A dismissed review shows "Review dismissed".
  - Observed (44): "No checks reported", Reviewers, Labels "None", Description "No description provided.", Checks, "Comments (4)" with "Filter" and "Newest first", "Fix in a thread" on a review comment.
  - Driven: yes (44-pr-detail-summary.png)
  - Source: apps/web/src/components/pullRequest/PullRequestSummaryTab.tsx, apps/web/src/components/pullRequest/PullRequestCommentBody.tsx, apps/web/src/components/pullRequest/PullRequestMarkdownEditor.tsx

- **Reviewer picker and label picker** [common] — Reviewers: "Request a review", searching "Search people with access". Already-requested people are marked "Already asked". Empty and error states:
  - "Nobody else has access to this repository."
  - "Nobody with access matches that."
  - "The people with access could not be read."
  - "This repository has more people with access than are listed here. Search to find them."
  - "Only the people already listed are matched: the host search failed. {error}"

  Without write access the tooltip is "Asking someone to review needs write access on this repository". The server refusal text is "You need write access on this repository to ask for a review.". Errors: "Could not ask {logins} for a review", "Could not take back the review request to {logins}".

  Labels: "Change labels", searching "Search labels". States:
  - "This repository has no labels."
  - "No label matches that."
  - "The labels could not be read."
  - "This repository has more labels than are listed here. Apply the rest on the host."

  Without triage access the tooltip is "Changing labels needs triage access on this repository". Errors: "Could not put {names} on", "Could not take {names} off". At most 25 labels or reviewers change per write.
  - Driven: yes (44-pr-detail-summary.png). Sections only; pickers not opened
  - Source: apps/web/src/components/pullRequest/PullRequestReviewerPicker.tsx, apps/web/src/components/pullRequest/PullRequestLabelPicker.tsx, packages/contracts/src/pullRequest.ts

- **Reactions** [niche] — The "Add a reaction" picker offers 8 reactions in fixed order: 👍 👎 😄 🎉 😕 ❤️ 🚀 👀. Clicking toggles your reaction. Tooltips name up to 3 actors and then "+N". Failure: "The reaction could not be saved". Shown only where the host offers reactions.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestReactions.tsx, packages/client-runtime/src/pullRequestReactions.ts

- **Timeline tab** [common] — Activity in chronological order, with sort "Newest first"/"Oldest first" (aria "Show oldest activity first" / "Show newest activity first"). Events include:
  - "Pull request opened" / "merged" / "closed"
  - commits: "View commit {sha}", "Untitled commit"
  - reviews: "reviewed", "Approved, before the latest commits", "Changes requested, before the latest commits", "Review dismissed, before the latest commits"
  - comments, grouped as "{n} comments" / "{n} authors" / "{n} replies"

  Actions: "Add to chat", "Open activity on host", "Edit comment". Empty: "No activity yet.". A link to a missing item says "The linked item is not in the loaded activity.". Load failure: "Could not load pull request activity" with "Retry".
  - Driven: yes (47-pr-timeline.png)
  - Source: apps/web/src/components/pullRequest/PullRequestTimelineTab.tsx, apps/web/src/components/pullRequest/PullRequestActivityUnavailableState.tsx

- **Code tab (diff review)** [core] — Shows "Pull request #{n} files" with a resizable file tree ("Hide file tree"/"Show file tree", remembered per device). Diff scope: "All commits" or a single commit ("Diff scope: {scope}", 10 commits per page with "Show more ({n} left)"). The "Diff options" menu has:
  - "Show/Hide whitespace changes"
  - "Diff layout": "Stacked diff view" / "Split diff view"
  - "Enable/Disable line wrapping"
  - "Expand all files" / "Collapse all files"
  - "Hide test files" / "Show test files" (with "{n} test files hidden")

  Files load progressively ("Loading more files...", "Load more files"). Per-file states:
  - "No text diff for this file."
  - "Diff too large to display." with "Load diff"
  - "Couldn't load this diff." with "Retry"

  Whole-change states: "This pull request has no file changes." and "This commit has no file changes.". The note "The host withheld part of this diff: a binary file, or a change too large to inline." may appear. Selected lines offer "Add to review" and "Add to agent". Review threads show inline, with "Resolve"/"Unresolve", "Reply to this conversation", "Load more comments" and "Fix in a thread". Threads not on the current diff are grouped under "Conversations not on the current diff". Line comments can only be written on All commits: "A comment is anchored to the whole change, so switch to All commits to write one.". Cmd/Ctrl+F searches loaded files. Diff load errors: "{host} rate limit reached" and "The environment couldn't load this pull request's diff. Try again, or view the changes on {host}." with "Try again", "Open on {host}" and "Technical details".
  - Observed (48, 52, 53): "All commits" scope menu listing each commit ("my-first-contribution 71d5da0"), "1 file · 0 / 1 viewed", a "Viewed" checkbox per file, inline review thread "Open · 1 comment" with "Fix in a thread" and "Reply".
  - Driven: yes (48-pr-code-tab.png, 52-pr-code-expanded.png, 53-pr-code-scope.png)
  - Source: apps/web/src/components/pullRequest/PullRequestCodeTab.tsx, apps/web/src/components/pullRequest/PullRequestDiffUnavailableState.tsx, apps/web/src/components/pullRequest/pullRequestDiffError.ts

- **Files viewed** [common] — Each file header has a "Viewed" checkbox. A viewed file collapses. If someone pushes to it later, the box turns to "Changed" with the tooltip "This file has been pushed to since you marked it viewed.". Shift-click extends the selection from the last toggled file. GitHub stores viewed state natively. Other hosts store it on the <app> server, with the note "viewed in <app>" and "These ticks are kept here, not on the host" (long form: "This host keeps no shared record of which files you have read, so these ticks are kept by this environment…"). Error cases:
  - "Your ticks could not be read"
  - "Could not update viewed files"
  - "This count covers only part of the change" (the host caps ticks per read)

  The server tracks at most 1000 file revision paths.
  - Driven: yes (48-pr-code-tab.png). Checkbox seen, not toggled
  - Source: apps/web/src/components/pullRequest/PullRequestCodeTab.tsx, apps/web/src/components/pullRequest/usePullRequestFilesViewed.ts, apps/server/src/pullRequest/pullRequestViewedFiles.ts

- **Review composer and review form** [core] — The PR composer (aria "Pull request composer") has the mode toggle "Composer mode": "Review pull request" (shown as "Review ({n})" when line comments are pending) or "Comment on pull request". Pending line comments are drafts kept on this device until submitted ("Pending. Sent when you submit the review"). Controls: "Discard pending line comments", "Close composer", "Discard this comment". The review summary placeholder varies:
  - "Summarize your review (optional)"
  - "Summarize your review (required to request changes)"
  - "Summarize your review or add line comments"

  The verdict select (aria "Review verdict") offers "Comment", "Approve", "Request changes". The submit button is "Submit review" ("Submitting..."). The submit shortcut follows the app's send-key setting, and dictation is supported. Errors: "The host refused the review. Your draft is still here to try again." and "Comments must be anchored to a line within the diff.". The comment form has placeholder "Leave a comment", "Posting...", and on open PRs "Close with comment" → "Confirm close?" ("Closing..."). On closed PRs it offers "Reopen with comment" ("Reopening..."). Failure: "Could not post the comment". The Markdown textarea completes `@user` mentions and `#` references (8 suggestions, 200 ms debounce): "Mention a user", "Reference an issue or change request", "No matching users", "Searching users...", "More people match than the host returned. Keep typing to narrow it down.".
  - Observed (50, 51): tabs "Comment" and "Review"; placeholders "Leave a comment" and "Summarize your review or add line comments"; verdict select default "Comment"; button "Submit review".
  - Driven: yes (50-pr-comment-composer.png, 51-pr-review-composer.png). Nothing submitted
  - Source: apps/web/src/components/pullRequest/PullRequestComposer.tsx, apps/web/src/components/pullRequest/PullRequestReviewForm.tsx, apps/web/src/components/pullRequest/PullRequestCommentForm.tsx, apps/web/src/components/pullRequest/pullRequestReviewStore.ts

- **Artifacts tab** [niche] — GitHub only. It lists artifacts for the current revision with "Previous"/"Next" paging. Each artifact can show "Source" or "Preview". HTML previews render in a sandboxed iframe under a strict CSP: no network, inline scripts only. States: "No artifacts for this revision", "Could not load artifacts", "Preview unavailable".
  - Observed (49): "No artifacts for this revision".
  - Driven: yes (49-pr-artifacts-tab.png)
  - Source: apps/web/src/components/pullRequest/PullRequestArtifactsTab.tsx, packages/shared/src/pullRequestArtifact.ts

- **Review guides (Guide tab)** [common] — Beta. Off by default. Turned on in Settings → Source control & issues → "Review guides (beta)" ("Add a Guide tab to pull requests. An agent explains the changes and points out decisions that need review."). Empty state: "No review guide yet" / "A guide is a tour of the change: stops through the code in reading order, with the calls only a maintainer can make." with "Write guide".
  - Running: "Writing a review guide" / "An agent is reading the change. A large one takes a few minutes. You can leave; you will be told when it is ready.", and the button shows "Reading the change...".
  - Failed: "Could not write a review guide" with "Check the review guide model in Settings → Source control & issues.", "Try again" and "Technical details".
  - Stale: "Written before the latest push." with "Rewrite".
  - Rewriting: "Rewriting this guide. You will be told when the new one is ready.".
  - Rewrite failed: "Could not rewrite this guide. Check the review guide model in Settings → Source control.".

  The tour has a rail "Review tour" with "{read} of {total} read" and "Look closely" marks. Each stop shows "Stop {i} of {n}", "Previous stop"/"Next stop", "Next: {title}", and "Finish review" at the end. It also has "Notes on this stop" (kinds: "A tradeoff to weigh", "A contract to check", "A product call", "A risk to judge", "An accessibility call"), "Questions to consider", "Ask about this stop", "Files in this stop" and "Also in this stop". Excerpts are capped at 25 lines and offer "Open in Code", "Add a comment…", "Ask the agent about these lines…", "Add to review" and "Ask agent". Missing pieces show "This file is not in the loaded diff." and "This change has no files to tour.".

  The app polls a running guide every 5 s. When the run ends, it shows a toast or desktop notification "Review guide ready" / "Review guide failed" with an "Open guide" action. On the server a run times out after 5 min and works in a temporary read-only checkout.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestGuideTab.tsx, apps/web/src/components/pullRequest/guide/GuideStop.tsx, apps/web/src/components/pullRequest/guide/PullRequestGuideRunCoordinator.tsx, apps/server/src/pullRequest/PullRequestReviewGuideService.ts

- **Agent handoffs from a PR (Ask, Explain, Fix, Resolve)** [common] — These actions either write a task into the current thread's composer or open a new thread on a prepared checkout.
  - Composer path: toast "Added to the composer" / "The task is in the composer. Read it over, then send.".
  - Ask: "Asked in a thread" / "The pull request is in the composer. Type your question, then send.".
  - New-thread path: a loading toast "Preparing the pull request checkout..." (closing it cancels), then "Checkout ready" / "The task is in the composer. Read it over, then send.".
  - Errors: "Could not open a thread for the checkout" / "Try again from the project, or open a thread first."; "Could not prepare the pull request checkout" (hint "Check that the branch still exists and is not checked out elsewhere, then try again.").

  Fix prompts carry at most 20 findings of up to 1000 chars each and tell the agent to treat URLs and branch names as untrusted.
  - Driven: yes (46-pr-more-actions.png, 52-pr-code-expanded.png). Menu items and "Fix in a thread" seen, not run
  - Source: apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx, apps/web/src/components/pullRequest/pullRequestDetail.logic.ts, apps/web/src/components/pullRequest/usePullRequestActions.ts

## Pull requests: checkout, linking, watching, stacks and merge settings

- **Check out a PR from the detail header** [common] — The "Check out" menu (tooltip "Check out this pull request", "Checking out...") has two items:
  - "In a separate worktree" — "Its own folder and thread. Nothing you have open moves."
  - "In this repository" — "Switches the branch you are working in."

  It also has an environment picker when sharing allows. Success toasts: "Checked out" / "The pull request is in its own worktree, with a thread open on it.", or "Checked out here" / "This repository is on the pull request's branch, with a thread open on it.". If the checkout cannot be confirmed at the PR head, a warning toast says "Checked out, but not confirmed on the latest commit" / "This checkout could not be confirmed at the pull request's latest commit, so its code may differ. Local commits or uncommitted work keep a checkout where it is.".
  - Observed (45): "In a separate worktree" / "Its own folder and thread. Nothing you have open moves." and "In this repository" / "Switches the branch you are working in."
  - Driven: yes (45-pr-checkout-menu.png). Not run
  - Source: apps/web/src/components/pullRequest/PullRequestDetailActions.tsx, apps/web/src/components/pullRequest/pullRequestCheckoutToast.ts

- **Checkout PR into a thread dialog (Work on PR)** [common] — Open it by typing a PR URL, checkout command, `123` or `#123` into the branch picker and choosing the item "Checkout pull request". The dialog:
  - Title: "Checkout pull request" with the provider icon. Description: "Resolve a {provider} pull request, then create the draft thread in the main repo or in a dedicated worktree.".
  - Field label "pull request", placeholder "PR URL, checkout command, or #42". Input is debounced 450 ms and shows "Resolving pull request...".
  - Preview card: title, "#{n} · {head} to {base}", and state open/closed/merged.
  - Validation: "Paste a pull request URL, checkout command, or enter 123 / #123." and "Use a pull request URL, checkout command, 123, or #123.". Failure: "Failed to prepare pull request thread.".
  - Buttons: "Cancel", "Local" ("Preparing local..."), "Worktree" ("Preparing worktree...", the default on Enter).

  The prepared branch or worktree attaches to the project's draft thread, reusing an open draft for that project. The first send links the PR to the thread. The off-head warning toast applies here too. URLs from another forge's public host resolve on that forge. Mobile has a "Work on PR" button.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/PullRequestThreadDialog.tsx, apps/web/src/components/chat/usePullRequestDraftThread.ts, apps/web/src/components/BranchToolbarBranchSelector.tsx

- **Create PR from a thread (Git actions)** [core] — The Git actions control offers "Commit, push & create PR", "Push & create PR" and "Create PR". On the default branch it asks first: "Commit, push & create PR from default ref?" / "This action will commit, push, and create a pull request on "{branch}". You can continue on this ref or create a feature ref and run the same action there.". Disabled reasons:
  - "Detached HEAD: check out a branch before creating a pull request."
  - "Add an "origin" remote before creating a pull request."
  - "No local commits to include in a pull request."
  - "Branch is behind upstream. Pull/rebase before creating a pull request."
  - "Create pull request is currently unavailable."

  Success toast: "Created PR". A created or already-open PR is auto-linked to the thread. So are PRs opened by `gh pr create` / `glab mr create` run in the thread. The writing style setting shapes titles and bodies.
  - Driven: yes (37-create-pr-attempt.png, 38-create-pr-result.png)
  - Source: apps/web/src/components/GitActionsControl.logic.ts, apps/web/src/components/GitActionsControl.tsx, apps/server/src/git/linkCreatedPullRequest.ts

- **Link PR to thread dialog** [common] — Opened from the palette ("Link pull request to thread") or from the Linked items footer. Title "Link pull request". Description and empty validation text: "Paste a pull request URL or enter 123 / #123.". Placeholder "Pull request URL or #42". The preview, debounced 300 ms, shows the title, `host/repo #n`, "{author} wants to merge into {base}" and the state. Invalid input: "Use a pull request URL, 123, or #123.". Buttons "Cancel" and "Link" ("Linking..."). Failure: "Could not link the pull request.". Hidden when the environment does not support linking.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/LinkPullRequestDialog.tsx, packages/client-runtime/src/pullRequestLinkInput.ts

- **Thread links from a PR (linked threads)** [common] — In the PR menu and header: "Linked threads", "Linked from {n} threads", "Link pull request to a thread", "Link to thread" (picker), "Link to this thread", "Unlink from this thread". Errors: "Could not link the pull request", "Could not unlink the pull request". Right-clicking a PR link in chat gives "Link to thread" / "Unlink from thread", which overrides automatic links.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestThreadLinks.tsx, apps/web/src/hooks/usePullRequestLinking.ts

- **Linked items panel (ThreadPullRequestsPanel)** [core] — A right-panel tab, also reachable from the palette with "Show linked items". Sections "Issues" (aria "Linked issues") and "Pull requests".
  - Each row shows: state, checks glyph, review glyph, "#n", repository, the source label ("Linked by you", "Created from this thread", "Linked by the agent", "Found in the stack", "Dismissed"), and "linked {time}". A pending row shows "Waiting for host state".
  - Stacks are chained by base branch: "{host} stack of {size}: merging a layer lands the ones below it." or "{size} pull requests chained by base branch.".
  - Row menu "Actions for #{n}": "Copy link", "Open", "Watch for changes" / "Stop watching", "Unlink from thread" (or "Dismiss from thread" for stack-found links).
  - Watching shows an eye icon (aria "Watching") with the tooltip "Watching: the agent wakes when checks finish, someone comments, or the branch conflicts".
  - Sort menu: Merge readiness, Blocked on me, Recently updated (default), Number. Stored per device.
  - Footer: "{n} linked · {n} open · synced {time}" and the button "Link pull request".
  - Empty: "No linked pull requests" / "Pull requests the agent opens from this thread land here. Link one yourself from a URL or a number.".
  - Unavailable: "Linked items unavailable" / "The thread's environment is not available.".
  - Driven: no (only its "Linked items" entry in the add-panel menu, 21-add-panel-surface.png; the thread had no links)
  - Source: apps/web/src/components/pullRequest/ThreadPullRequestsPanel.tsx, apps/web/src/components/CommandPalette.tsx

- **Thread details PR rows** [core] — These rows sit in the thread details card. The tooltip shows title, state, "{base} ← {head}", a checks summary, "Merge conflicts with {base}" and a file and line breakdown. Aria: "Pull request #{n}, {state}: {title}". The trailing action depends on state:
  - "Resolve". Tooltip "Check the branch out and resolve the conflicts in a new thread" or "Resolve the conflicts in this thread".
  - "Ready" ("Marking..."). Tooltip "Mark this pull request as ready for review".
  - "Fix". Tooltip "Fix the failing checks in a new thread" / "…in this thread"; spinner "Preparing fix".
  - "Merge" ("Merging..."). Tooltip "Merge this pull request (squash)". It opens a dialog "Merge pull request?" / "This merges #{n} using {method}." with Cancel and Merge. The merge is pinned to the head shown when the dialog opened.

  A watched PR shows an eye control "Stop watching #{n}" with the tooltip "Watching: the agent wakes when checks finish, someone comments, or the branch conflicts. Click to stop.". An open row refreshes detail every 10 min, and checks refresh live while checks run.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/chat/ThreadDetailsPrRow.tsx, apps/web/src/components/chat/ThreadDetailsPrRows.tsx

- **Watching PRs (babysit) — UI** [core] — Thread details show the section "Watching {n} pull requests". Up to 3 rows show, then "Show {n} more" / "Show less". Rows are sorted by author priority. Each shows title, repo when several, diff stat, "Conflicts with {base}" or the review decision, and a checks count popover. Clicking opens the PR. Users start a watch with "Watch for changes" in Linked items, or by asking the agent to watch or babysit. They stop it with the eye icon or "Stop watching". A watched thread stays in Working while checks run, or until merge or close when the watch is `until: "merged"`. It never auto-settles.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/chat/WatchedPullRequests.tsx, docs/user/source-control.md

- **Watching PRs — server wake and stop rules** [core] — The server sweeps all watched PRs every 2 min. Hosts with separate check results but no live updates (such as Forgejo) also poll running checks every 30 s. Up to 4 group reads run at once. Quiet PRs are re-read every 10 min, or every 30 min when fingerprints are unchanged. The push grace is 30 s.

  The agent is woken on:
  - newly failed checks ("Checks failed on {sha7}:"), listing up to 10 items with "and N more"
  - all required checks passed ("All {n} required checks passed on {sha7}.")
  - all checks finished with failures
  - checks awaiting maintainer approval
  - new comments or reviews from others (snippets of 200 chars; CodeRabbit "review triggered" acks are ignored)
  - no checks after 15 min, on hosts that always report checks
  - new conflict ("The branch now conflicts with {base}.")
  - rebase required
  - removal from the merge queue without merging
  - merge or close ("Pull request #{n} ({url}) was merged into {base} by {login} as {sha7}, so <app> stopped watching it." or "…was closed without merging…")

  Wakes for several PRs combine into one message. Notification outcome is failed, completed or updated.

  A watch stops on:
  - merge or close
  - thread Stop
  - settle or archive
  - thread handoff or move
  - the thread being a subagent ("This thread is a subagent, so it cannot watch pull requests…")
  - 10 consecutive comment-only wakes ("<app> stopped watching after 10 comment-only updates in a row.")
  - 8 consecutive read failures, or a host not set up on the server
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/server/src/orchestration-v2/pullRequestWatch.ts, apps/server/src/orchestration-v2/PullRequestWatchReactor.ts, apps/server/src/pullRequest/PullRequestWatchService.ts

- **Linked PR sync and auto-link/settle (server)** [common] — Open PRs matching an unsettled thread's branch are linked automatically. The sync reactor re-reads open linked PRs every sweep. PRs not updated for 30 min are read every 5 min. Unsupported or failing hosts are read every 15 min. Failed reads back off from 60 s, doubling. Closed PRs stop being read after 24 h, and merged PRs are final. A PR with no known link is rechecked every 30 min to 24 h, at most 4 per sweep. Merging or closing a PR can settle the thread when the user opened, checked out or linked it there. The same applies to other PRs in its stack. Settling only happens once no linked PR is still open (settings "Auto-settle merged threads" and "Keep threads with a PR"). Up to 64 threads are backfilled, with 5 attempts.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/server/src/orchestration-v2/PullRequestSyncReactor.ts, apps/server/src/orchestration-v2/ThreadPullRequestService.ts, apps/server/src/orchestration-v2/noPullRequestRechecks.ts, docs/user/thread-sidebar.md

- **Stacks (stack popover and stack menu)** [common] — A row badge and a header button show "{position}/{size}" (aria "Stack {n}, layer {position} of {size}", tooltip "View stack #{n}, layer {p} of {size}"). The popover lists layers and states "Loading stack…", "This pull request is no longer in a stack.", "May be stale", "Refreshing…", "Retry stack refresh", "Checking stack membership…", "Couldn't check stack membership" with "Retry stack lookup", and "Stack data may be stale. We couldn’t refresh it." / "Refreshing stack… Showing saved data.". Picking a layer opens that PR. Stacks are native on GitHub; elsewhere they are derived from base-branch chains.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestStackPopover.tsx, apps/web/src/components/pullRequest/PullRequestStackHeader.tsx, apps/web/src/components/pullRequest/PullRequestStackLayers.tsx

- **Merge stack, Auto-merge stack, Rebase stack** [common] — Stack menu items:
  - "Merge stack ({n})" — the layers at or below this one that are not merged.
  - "Auto-merge stack ({n})" — leads the header button when checks are still running.
  - "Cancel stack auto-merge".
  - "Rebase stack".

  The header button is "Merge stack" or "Auto-merge stack", tooltip "Merge stack through #{n} into {base} ({count} pull requests)". When stale, it is disabled with "Checking the stack with the host…". Merge is disabled if any layer being merged is closed, a draft or has an unknown head: "Every layer being merged must be open and ready for review.". Confirm dialogs list the layers:
  - "Merge {n} pull requests?" — "Merge #{n} and its unmerged layers below into {base} using {method}. {host} checks their rules before merging or queueing them and rebases the remaining stack after merging."
  - "Auto-merge {n} pull requests?" — "…once every one of them meets the requirements on {host}. This may happen immediately."
  - "Rebase {n} pull requests?" — "Rebase the remote branches from bottom to top onto {base}. This rewrites branch history and may restart checks. If a layer fails, earlier updates remain."

  The local checkout is not touched. Toasts: "Merging stack..." / "Enabling stack auto-merge..." / "Rebasing stack...", then "Stack merge request completed" ("{host} merged the stack or added it to its merge queue."), "Stack auto-merge enabled", "Stack rebased". Errors: "Could not merge the stack", "Could not enable stack auto-merge", "Could not rebase the stack" ("A rebase stops at the first commit that does not apply cleanly."), "Could not cancel stack auto-merge". Each action sends the expected head SHAs of all layers.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestStackMenu.tsx, docs/user/source-control.md

- **PR link previews and link handling** [common] — Hovering a PR link (350 ms delay, 120 ms close) shows a card: repo #n, state, title, author ("Name (@login)" or "ghost"), "opened {time}", and the linked comment ("{author} commented") or commit. On error the raw URL shows as a tooltip. When "Open pull requests in <app>" is on, clicking a PR link opens it in the in-app panel: the thread's right panel when in a thread, otherwise the Pull requests page. Cmd/Ctrl/Shift/Alt-click or middle-click opens the host page externally. Right-click on desktop gives "Copy link" and "Open on {host}". Errors: "Could not copy the link", "Could not open the link".
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/pullRequest/PullRequestLinkPreview.tsx, apps/web/src/lib/openPullRequestLink.ts, apps/web/src/components/pullRequest/pullRequestLinkContextMenu.ts

- **Copy URL / number keybindings** [common] — `mod+shift+c` → `thread.copyReference` ("Copy Link: Right Panel or Thread"). It copies the open PR's URL, or a thread link when no PR is open. `mod+shift+k` → `pullRequest.copyNumber` ("Pull Request: Copy Number"). It copies `#{number}` of the open PR. Both have `when: "!terminalFocus"`. Both are shown in the ⋯ menu and work on the Pull requests page and in thread right panels. Errors: "Failed to copy PR link", "Failed to copy PR number", "Clipboard API is unavailable while copying pull request reference.".
  - Driven: yes (46-pr-more-actions.png). Shortcuts shown in the menu
  - Source: packages/shared/src/keybindings.ts, apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx, apps/web/src/components/settings/KeybindingsSettings.logic.ts

- **Pull request sharing across environments** [niche] — Settings → Environments (Connections), section "Pull request sharing". On mobile it is "Pull request routing". It only shows with 2 or more environments. Each environment has a select with "Off", "Read PRs" or "Read and act". The summary line reads "{machines} read and act · {machines} read PRs", or "Off". Explainer text: "Machines you trust here can read PR data through each other's source control access. Enable both machines. Read and act may use broader permissions than the machine that owns them. This applies only to this device.". Save failure: "Could not save pull request routing permission". Off by default. Credentials stay on their machines. When allowed, the ⋯ and Check out menus show an environment picker for where to act.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/web/src/components/settings/PullRequestRoutingSettings.tsx, docs/user/source-control.md

- **Remove agent credits when merging** [niche] — A project-overridable setting, default off. Description: "Remove recognized agent credit lines from merge and squash messages on hosts that support it, keeping human co-authors. Includes auto-merge. Excludes merge queues, stack merges, and existing commits.". Reset tooltip: "Keep agent credits". It strips `Co-authored-by:` trailers for known agent emails (Anthropic, OpenAI, Cursor, Copilot noreply addresses) and "Generated with/by {Claude Code|Codex|Cursor|Copilot|opencode|Grok|Antigravity}" footers, including Markdown-linked forms. Code fences are left alone.
  - Switch with that title. Description: "Remove recognized agent credit lines from merge and squash messages on hosts that support it, keeping human co-authors. Includes auto-merge. Excludes merge queues, stack merges, and existing commits." The reset button has tooltip "Keep agent credits". Default false. It can be set per project.
  - Driven: yes (54-settings-source-control.png)
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx, packages/source-control-core/src/server/mergeMessage.ts

- **Default merge method setting** [common] — A project-overridable setting, "Default merge method". Options: "Last selected" (null, the default), "Merge", "Squash and merge", "Rebase and merge". Description: "Pull requests start with this method. Last selected reuses whatever you chose most recently on this device." (project scope: "Pull requests in this project start with this method."). Resolution order: project default, then legacy per-project client overrides, then last selected, then the first method the host allows. Fast-forward exists as a host method but is not offered in the setting.
  - Select with options "Last selected" (null), "Merge", "Squash and merge", "Rebase and merge". Description: "Pull requests start with this method. Last selected reuses whatever you chose most recently on this device." The reset button has tooltip "Reset to last selected". It can be set per project.
  - Driven: yes (54-settings-source-control.png). Default observed: "Last selected"
  - Source: apps/web/src/components/settings/ProjectDefaultsSettings.tsx, apps/web/src/components/pullRequest/usePullRequestActions.ts, apps/web/src/components/pullRequest/pullRequestDetail.logic.ts

- **Open pull requests in-app setting** [common] — Settings → Diffs & pull requests → "Open pull requests in <app>", default on. Description: "Clicking a pull request link opens it in <app>. Turn off to open pull request links like any other link, on your git host.". It also governs local commit links. A related setting, "Open subagents, pull requests, and changes panels proactively", opens panels when turns finish.
  - Driven: yes (56-settings-diffs-2.png)
  - Source: apps/web/src/components/settings/IntegrationsSettings.tsx, docs/user/diffs.md

- **Agent PR MCP tools** [core] — Tools for agents:
  - `link_pull_request` — link a PR to this thread.
  - `link_pull_requests` — several URLs; non-PR URLs are returned as `invalidUrls`.
  - `unlink_pull_request` — remove a link.
  - `unlink_pull_requests` — unlink by state.
  - `list_thread_pull_requests` — with stack chains, paged.
  - `watch_pull_request` — `until`: "checks" (default for new watches) or "merged". Hidden from subagents. Returns "already merged/closed" or snooze notes.
  - `unwatch_pull_request`.
  - `write_pull_request_guides` — up to 20 PRs. Fails if guides are off.
  - `read_pull_request_guide`.
  - `pull_request_read` — include body, checks, threads, comments, diff, artifacts.
  - `pull_request_list` — limit 1–100, query ≤200.
  - `pull_request_create` — head, title, body, base, draft, private, labels ≤25, stack.
  - `pull_request_update` — title, body, ready, state, add/remove labels, request reviewers, up to 25 each.
  - `pull_request_respond`.
  - `pull_request_review` — approve needs expectedHeadSha; ≤50 line comments.
  - `pull_request_merge` — expectedHeadSha required; method, auto, stack.
  - `ci_logs` — tailLines 1–2000, default 200.
  - `ci_rerun`.

  Forge tools are hidden without a forge. Notable errors: "This thread's branch has no known PR. Pass number, or open one with pull_request_create." and "No project in this environment is a checkout of {repo}…". When an agent below Full access opens a PR and the push would run local git hooks, the user is prompted first.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/server/src/mcp/toolkits/pullRequests/tools.ts, apps/server/src/mcp/toolkits/pullRequests/handlers.ts, docs/user/permission-modes.md

- **Composer `#` PR references and prompt links** [niche] — On web and desktop, typing `#` in the thread composer lists recent PRs in the repo, with linked PRs first. Typing digits matches by number and typing words searches text. The chosen PR becomes a chip. Prompt links accept a `pr` param (`owner/name/123` on GitHub, or a PR URL).
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: packages/shared/src/composerPullRequestMatches.ts, docs/user/composer.md, docs/user/prompt-links.md

- **Mobile pull requests** [niche] — Mobile apps have a Pull requests screen, filters, saved views, review sheet, merge controls, a guide screen, and "Work on PR" (start a worktree thread). Cached lists, details, guides and diffs stay readable offline. The routing setting is called "Pull request routing".
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/mobile/src/features/pull-requests/PullRequestControls.tsx, apps/mobile/src/features/connection/PullRequestRoutingSettings.tsx, docs/user/source-control.md

- **Server caching and limits** [niche] — Cache lifetimes: list 30 s, detail 60 s (merged PRs 10 min), checks 15 s, diff 60 s, commit diff 10 min, list stats 60 s, files viewed 15 s, viewer 10 min. Stale-read window is 10 min. The diff cache budget is 32 MiB. Repository list limit is 99, with 12 repositories read concurrently. Up to 500 stats refs. The read cache keeps entries 60 s on disk, deleted after 1 day. Reported states are deduped for 5 min. Optimistic list overrides are trusted for 60 s.
  - Driven: no (described from code; it needs a writable PR or a write action the spec run avoided)
  - Source: apps/server/src/pullRequest/PullRequestService.ts, apps/server/src/pullRequest/PullRequestReadCache.ts, apps/web/src/components/pullRequest/pullRequestList.logic.ts

## Git hosts, accounts and source control settings

- **Source control & issues settings page** [core] — This is the settings route `/settings/source-control`. The nav item reads "Source control & issues". From top to bottom it shows: "Repositories" (repository defaults), "Version Control", "Source control providers", "Issue trackers", then "Commits & pull requests". With no connected environment, the "Server environment" section says "Connect an environment to inspect its version control tools and hosting integrations." While the first scan runs, two skeleton sections show ("Version Control", "Source control providers"). With several environments connected and no single one picked, section titles get " · <environment label>". Settings search entries: "Source control" (terms include "Version Control", "Server environment"), "Issue trackers", "Automatically pull", "Remove agent credits when merging", "Default merge method", plus the writing and review-guide rows. A search hit on a host's id (`source-control-host-<kind>`) opens that host's row. Web and desktop. Mobile has its own provider, sign-in and issue-tracker sections with matching copy ("Scan again", "Saved. Enter a new token to replace it").
  - Observed (54): scope bar "Applying settings for All projects across All environments"; sections Repositories, Version Control, Source control providers, Issue trackers, Commits & pull requests, with an "Advanced" disclosure holding "Follow pull request templates" (on) and "Source control writer model" (off).
  - Driven: yes (54-settings-source-control.png, 54-settings-source-control-2.png, 54-settings-source-control-3.png, 54-settings-source-control-4.png, 54-settings-source-control-5.png)
  - Source: apps/web/src/routes/_chat.settings.source-control.tsx, apps/web/src/components/settings/SourceControlSettings.tsx, apps/web/src/components/settings/settingsSearch.ts, apps/mobile/src/features/settings/components/SourceControlProvidersSection.tsx

- **Rescan / server discovery** [core] — A header icon button rescans. aria-label "Rescan server environment"; tooltip "Rescan Git and hosting integrations". It spins while pending. Discovery runs every hosting CLI on the server. It refreshes when the window regains focus (live refresh with no timer, `intervalMs: null`) and after any credential save, sign-in or sign-out. If nothing is found, an empty state shows "Nothing detected yet" with "Install Git on the server, add optional hosting integrations or credentials your workspace needs, then rescan." and a "Scan" button. If the scan fails, the title is "Could not scan the server environment" with the error text.
  - Driven: yes (54-settings-source-control.png). Icon seen, not clicked
  - Source: apps/web/src/components/settings/SourceControlSettings.tsx, apps/server/src/sourceControl/SourceControlDiscovery.ts, packages/contracts/src/sourceControl.ts

- **Version Control rows (Git, Jujutsu)** [common] — One row per VCS, each with an icon, a status dot, and the version in monospace. Git is implemented. Jujutsu ("jj") gets a "Coming Soon" warning badge, is drawn at 80% opacity, and reads "Support for Jujutsu is coming soon." A missing tool reads "Not available on this server: <install hint>". Git's hint: "Install Git from https://git-scm.com/downloads or with your package manager." Jujutsu's: "Install Jujutsu with `brew install jj` or from https://github.com/jj-vcs/jj." Each implemented VCS has a disabled switch with aria "<label> availability" that only reports availability. Dot colours: green when available, amber when missing, grey when not implemented.
  - Observed: "Git git version 2.56.1 / Available" with a switch on; "Jujutsu jj 0.48.0" tagged "Coming Soon", "Support for Jujutsu is coming soon."
  - Driven: yes (54-settings-source-control-2.png)
  - Source: apps/web/src/components/settings/SourceControlSettings.tsx, apps/server/src/sourceControl/SourceControlDiscovery.ts

- **Source control provider rows and statuses** [core] — One row per host the server knows. Hosts are listed in registry order: GitHub, Cursor Origin, GitLab, GitCafe, TanStack Source, Forgejo, Bitbucket, Azure DevOps. The status dot is green only when the host is available and authenticated. A "Not authenticated" secondary badge appears when unauthenticated. The summary line is one of:
  - "Authenticated as <account>". The account is blurred until clicked; tooltips "Click to reveal account" / "Click to hide account".
  - "Authenticated · <detail>"
  - "Available. <install hint>" (a token host without a CLI)
  - "Every <label> host is turned off."
  - "<label> is not authenticated on this server. Sign in or configure credentials using the `<executable>` tool on the server host to enable change request features."
  - "Could not verify <label>. <detail or hint>"
  - "Not available on this server: <hint>"
  
  Hosts with settings have a chevron, aria "Toggle <label> details", that expands an inline panel.
  - Observed copy: GitHub "gh version 2.108.0 (2026-12-16)" / "Authenticated as <account>"; Cursor Origin, GitLab, GitCafe, TanStack Source and Forgejo / Gitea "Not available on this server: Install …" with the install command; Bitbucket "Not authenticated" / "Available. Add a Bitbucket token in Settings → Source control & issues."; Azure DevOps "azure-cli: 2.94.1" / "Not authenticated" / "Azure DevOps is not authenticated on this server. Sign in or configure credentials using the az tool on the server host to enable change request features."
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png)
  - Source: apps/web/src/components/settings/SourceControlSettings.tsx, packages/contracts/src/sourceControl.ts

- **Offer host when adding or publishing (enable/disable hosts)** [core] — Each provider row has a switch. aria "Offer <label> when adding or publishing a project"; tooltip "Offer when adding or publishing a project". It writes `offeredSourceControlProviders[kind]`. Default: only the default host (GitHub, first in the registry) is offered. Every other host is off until turned on. The switch is disabled when the connection lacks settings-write permission. Hosts that are off are hidden from the Add Project host list, the New project publish option and the Publish Repository provider cards. If the Publish dialog is already open, a host turned off there is deselected.
  - Driven: yes (54-settings-source-control-2.png). Switches seen, not toggled
  - Source: apps/web/src/components/settings/SourceControlSettings.tsx, packages/client-runtime/src/operations/projects.ts (isSourceControlProviderOffered), packages/contracts/src/settings.ts

- **Turn a host off / on (per hostname)** [common] — Hosts with CLI credentials (GitHub `gh`, TanStack Source `src`) list each hostname that has logins (for example github.com or a GHES host). Each hostname gets a switch, aria "Use <label> on <host>", stored as `sourceControlHosts[kind].hosts[host].enabled` (default true). A host that is off makes the server refuse it: "GitHub host <host> is turned off in Settings → Source control & issues." When every gh host is off, the row summary says "Every GitHub host gh is signed in to is turned off in Settings → Source control & issues."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/SourceControlAccountSettings.tsx, packages/source-control-core/src/shared/definition.ts (HostAccountChoice), packages/source-control-github/src/server/GitHubCredentials.ts

- **Default GitHub account per host** [common] — Intro text: "Choose which `gh` login each GitHub host uses, or turn a host off." An eye button (aria "Reveal GitHub accounts" / "Hide GitHub accounts") unblurs logins, which are redacted by default. With one login the row shows "Signed in as <login>". With more than one there is a select, labelled "Default account" (or "Account" on hosts without account rules). Its first entry is "Active gh account (<login>)" and the rest are the logins (screen-reader label "Account N"). The choice is saved as `hosts[host].account`. If the pinned login is no longer signed in, the row warns "The chosen login is no longer signed in, so the active gh login is used." with a "Use active login" button. A broken login reads "<login> can't be used: <error>" or "<login> can't be used: gh reports this login as invalid." When a token variable is set: "<VAR> is set on the server, so it overrides the account chosen here until it is unset." With no logins: "Sign in with `gh auth login` on the server host, then rescan to choose accounts here."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/SourceControlAccountSettings.tsx, apps/web/src/components/settings/SourceControlAccountSettings.logic.ts, docs/user/source-control.md

- **Per-owner and per-repository GitHub account overrides** [common] — This appears for hosts with `accountRules` (GitHub only) when a host has 2 or more logins or saved overrides. An "Overrides" header has an "Add override" menu with groups "Repository owners" and "Repositories". The candidates come from this environment's projects. The menu is disabled with fewer than 2 logins. Each override row shows a users icon (owner) or book icon (repository), the name, and "All of this owner's repositories" for owners. It has an account select and an X button (aria "Remove override for <name>"). A stale override warns "This login is no longer signed in, so <name> uses the default account." Empty text: "Every repository uses the default account. Add an override to use another login for one owner or repository."
  - Resolution order: repository rule → owner rule → host account → active gh login. A login gh no longer holds falls through to the next. A saved token or GH_TOKEN beats all of these. Rule keys are lowercased.
  - The chosen login's token is passed to agents (Codex, Claude, and others) as GH_TOKEN on github.com and GHE.com. Claude picks up a change on its next turn; other agents only after a session restart.
  - In project-scope settings, a row titled "GitHub account" (or "GitHub account · <environment>") reads "The login pull requests in <owner/repo> are read and written as. Default follows the <owner> owner in Source control settings." Its select's first entry is "Default (<login>)", and a stale rule shows "Clear override". It only appears when the host has 2+ logins or a rule exists.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/SourceControlAccountSettings.tsx, packages/source-control-core/src/shared/definition.ts (hostAccountsFor), apps/web/src/components/settings/SourceControlAccountSettings.logic.test.ts

- **Host tokens (GitHub, TanStack Source)** [common] — A form inside the host panel. Text: "A token saved here is used before `GH_TOKEN` and the `gh` login, so GitHub works without the GitHub CLI. Give it read and write access to pull requests and contents." TanStack Source asks for "read and write access to repositories, issues and pull requests". There is a "Create a token" link: GitHub `https://<host>/settings/personal-access-tokens/new`, TanStack `https://<host>/settings/tokens`. Fields: "Host" (placeholder is the public host; trimmed and lowercased) and "Token" (a secret input that can also take a secret-provider reference). Footer: "No token saved; the server uses GH_TOKEN or the gh login." or "Saved for <hosts>." Buttons "Remove" and "Save". Save is disabled when host or token is empty. The form is locked while saving. Stored at `sourceControlHosts[kind].tokens[host]`.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/SourceControlTokenSettings.tsx, packages/source-control-github/src/shared/definition.ts, packages/source-control-tanstack-source/src/shared/definition.ts

- **Sign in with the GitHub app (device flow)** [common] — This card only shows when the server reports `appSignIn: true` for GitHub. It shows the app name (the reference app's "… for GitHub" app) with an app icon.
  - Signed out: subtitle "A far higher GitHub API rate limit than a personal token or gh login." and a "Sign in with GitHub" button ("Try again" after a failure).
  - Waiting: subtitle "Approve the app on GitHub to finish signing in.". The device code is shown one cell per character, with a copy button (aria "Copy code"), a "Copy code & open GitHub" button, "Waiting for approval · code expires at <time>", and a "Cancel" button.
  - Signed in: "Signed in as <account>" (redacted; tooltips "Show account" / "Hide account"), or "Signed in, but the token saved below is used while it can be read." Footer: "Reaches repositories in accounts and organizations that installed the app." with links "Install on an organization" and "Manage on GitHub" (github.com/settings/apps/authorizations), plus a "Sign out" button.
  - Below the card a divider reads "Or use your own credentials". Failure reasons: unsupported, not-started, cancelled, denied, expired, failed. The session is stored in `signIns[host]` and beats everything except a saved token. Copy feedback lasts 1.5 s.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/SourceControlAppSignInSettings.tsx, packages/source-control-github/src/server/GitHubAppSignIn.ts, packages/contracts/src/sourceControl.ts

- **Generic host settings form (Bitbucket, GitCafe) and Bitbucket token help** [common] — Hosts without CLI credentials show a schema-driven form that saves each field on change, plus a "Remove" button that clears every saved field.
  - Bitbucket fields:
    - "Access token": "Scoped to one repository, project, or workspace. Create it in that item's Bitbucket settings."
    - "Atlassian account email": "With an API token instead of an access token."; placeholder "you@example.com".
    - "API token": "Reaches every repository your Atlassian account can."; link "Create an API token". It opens Atlassian's page with the Bitbucket app, all scopes and a 30-day expiry preselected.
  - Bitbucket scopes: read:user, read:workspace, read:repository, write:repository, admin:repository (publishing only), read:pullrequest, write:pullrequest, read:pipeline, write:pipeline. A saved access token beats the API token. Publishing needs a workspace access token with repository:admin. Env fallbacks: `<APP>_BITBUCKET_ACCESS_TOKEN`, `<APP>_BITBUCKET_EMAIL`, `<APP>_BITBUCKET_API_TOKEN`. Unconfigured hint: "Add a Bitbucket token in Settings → Source control & issues."
  - GitCafe field "Token": "A git.cafe token, used before CAFE_TOKEN and the cafe login, so GitCafe works without the CLI signed in."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/SourceControlHostSettings.tsx, packages/source-control-bitbucket/src/shared/definition.ts, packages/source-control-gitcafe/src/shared/definition.ts, docs/user/source-control.md

- **Capability model (source-control-core)** [niche] — Each host has a shared definition and server capabilities.
  - Shared definition fields: label, pickerLabel, `changeRequest` terminology (PR, or MR for GitLab), repositoryPathHint, publicHost, publishDescription, publishHost(), newRepositoryOwner(), `defaultCloneTransport` (https|ssh), changeRequestActions, checkoutCommand, close/create command regexes, referenceAutolinks, hardLineBreaks, omitsReviewVerdicts, changeRequestListScope (host|repository), issueScope, recognizeRemote.
  - Change request actions: merge, ready, draft, close, reopen, delete-branch, update-branch, enable-auto-merge, disable-auto-merge, revert, approve-workflows.
  - Server PR capabilities: diff, comment, actions, mergeMethods (merge/squash/rebase/fast-forward), deleteBranch, updateMethods, search, reactions, viewedFiles ("host"|"environment"), review, reviewers, edit, artifacts, stacks, stackActions, stackAutoMerge, labels, mentions, referenceSigils, checksAlwaysReport, withheldFileDiff.
  - Issue capabilities: create, edit, comment, labels, assignees, reactions, templates, linkedPullRequests, events, search, internalComments.
  - Unknown hosts fall back to GitHub's presentation. Hosts claim URLs in this order: GitCafe, TanStack Source, Cursor Origin, Azure DevOps, GitLab.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: packages/source-control-core/src/shared/definition.ts, packages/contracts/src/pullRequest.ts, packages/contracts/src/issue.ts, packages/source-control-definitions/src/registry.ts

- **GitHub host** [core] — CLI `gh` (2.81.0+). Token env GH_TOKEN (Enterprise: GH_ENTERPRISE_TOKEN + GH_HOST). Optional app sign-in. Supports account rules. Terminology "PR". Path hint "owner/repo". Public host github.com. Clone over HTTPS by default. All 11 actions. Merge methods merge/squash/rebase. Update methods merge/rebase. deleteBranch, search, reactions, mentions, `#` references, viewed files synced to the host, edit including maintainer edits, artifacts, stacks, labels, checksAlwaysReport, withheldFileDiff. PRs are listed per host. Hard line breaks. Issues: every capability except internal comments. Checkout command `gh pr checkout N`. Install hint: "Install the GitHub command-line tool (`gh`) via https://cli.github.com/ or your package manager (for example `brew install gh`)."
  - Driven: yes (54-settings-source-control-2.png, 43-pr-list.png). Signed in through gh; the account panel was not opened
  - Source: packages/source-control-github/src/shared/definition.ts, packages/source-control-github/src/server/GitHubPullRequestProvider.ts, packages/source-control-github/src/server/GitHubIssueTracker.ts, packages/source-control-github/src/server/GitHubSourceControlProvider.ts

- **GitLab host** [common] — CLI `glab` (`glab auth login`). "MR" / "merge request". Path hint "group/project". gitlab.com. Clone over SSH by default. Actions: merge, ready, draft, close, reopen, update-branch, enable/disable-auto-merge, revert, delete-branch. Merge methods merge/squash/rebase. Update method rebase. Search, reactions, mentions, `#` and `!` references, viewed files stored on the server, maintainer edits, labels, withheldFileDiff. omitsReviewVerdicts. Publish host comes from the checkout (`sourceControl.publishHost`). Issues: every capability.
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png). Status row only; the CLI was not installed or not signed in
  - Source: packages/source-control-gitlab/src/shared/definition.ts, packages/source-control-gitlab/src/server/GitLabPullRequestProvider.ts, packages/source-control-gitlab/src/server/GitLabIssueTracker.ts

- **Forgejo / Gitea host** [common] — Picker label "Forgejo / Gitea" (search keywords gitea, gt, codeberg). CLI `fj` 0.6+ is preferred; `gt` 2.0+ is the fallback. Public host codeberg.org. Publish description "Your signed-in server". Clone over HTTPS by default. Actions: merge, close, reopen, update-branch, enable/disable-auto-merge. Merge methods merge/squash/rebase/fast-forward. Update methods merge/rebase. Reactions, mentions, labels, viewed files on the server, no search. Checkout is a plain `git fetch … && git checkout -B pulls/N FETCH_HEAD`. Issues: every capability. Install hint names `fj --host <server-url> auth add-token` and `gt auth login --host <server-url>`.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: packages/source-control-forgejo/src/shared/definition.ts, packages/source-control-forgejo/src/server/ForgejoPullRequestProvider.ts, packages/source-control-forgejo/src/server/ForgejoSourceControlProvider.ts

- **Bitbucket host** [common] — Token-only, no CLI. Path hint "workspace/repository". bitbucket.org. Clone over SSH by default. Actions: merge and close only (declined PRs cannot be reopened). Merge methods merge/squash/rebase. Search, comments, edit. No reactions or mentions. Viewed files on the server. No new-project publish target (`newRepositoryOwner` is null). No issue tracker. The checkout suggestion is a `git clone --single-branch` into `<app>-pr-N`.
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png). Status row only; the CLI was not installed or not signed in
  - Source: packages/source-control-bitbucket/src/shared/definition.ts, packages/source-control-bitbucket/src/server/BitbucketPullRequestProvider.ts

- **Azure DevOps host** [common] — CLI `az` plus the azure-devops extension. Hint: "Install the Azure command-line tools (`az`), then enable Azure DevOps support with `az extension add --name azure-devops`." Path hint "project/repository". No public host. Publish description dev.azure.com. Clone over SSH by default. Actions: merge, ready, draft, close, reopen, enable/disable-auto-merge. Merge methods merge/squash. Comment false (comments are edited on the host). No search. Issues are work items scoped per Azure project: create, edit, comment, labels, assignees, reactions on comments only, no templates.
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png). Status row only; the CLI was not installed or not signed in
  - Source: packages/source-control-azure-devops/src/shared/definition.ts, packages/source-control-azure-devops/src/server/AzureDevOpsPullRequestProvider.ts, packages/source-control-azure-devops/src/server/AzureDevOpsIssueTracker.ts

- **GitCafe host** [niche] — Hosts git.cafe and staging.git.cafe. CLI `cafe` (`bun install -g @gitcafe/cli`, `cafe auth login --host https://git.cafe/api`), token in Settings, or CAFE_TOKEN. Clone over SSH by default. Actions: ready, draft, close, reopen, merge, update-branch. Merge methods merge/squash/rebase. Update method rebase. Search, stacks, reactions, mentions, labels. No line comments. Issues are read and search only: every write capability is false.
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png). Status row only; the CLI was not installed or not signed in
  - Source: packages/source-control-gitcafe/src/shared/definition.ts, packages/source-control-gitcafe/src/server/GitCafePullRequestProvider.ts, packages/source-control-gitcafe/src/server/GitCafeIssueTracker.ts

- **Cursor Origin host** [niche] — CLI `origin` (installed via curl from downloads.cursor.com; then `origin auth login`). Git host origin.cursor.com. Web pages live under cursor.com/codebase. Clone over HTTPS. Actions: merge, ready, draft, close, reopen. Merge methods merge/squash. Comments and edit; no search, no reactions. No issue tracker. Checkout command `origin pr checkout N`.
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png). Status row only; the CLI was not installed or not signed in
  - Source: packages/source-control-cursor-origin/src/shared/definition.ts, packages/source-control-cursor-origin/src/server/OriginPullRequestProvider.ts

- **TanStack Source host** [niche] — Private beta: only servers with its flag on offer it. Host source.tanstack.com. CLI `src` (`src auth login --web`), SRC_TOKEN, or a token in Settings. Supports CLI credentials and per-host enable. Clone over HTTPS. Actions: merge, ready, draft, close, reopen, update-branch, enable/disable-auto-merge, revert. Merge methods merge/squash. Update methods merge/rebase. Search, stacks, labels; no reactions. Issues: create, edit, comment, labels, assignees, linked PRs, events, search; no reactions or templates.
  - Driven: yes (54-settings-source-control-2.png, 54-settings-source-control-3.png). Status row only; the CLI was not installed or not signed in
  - Source: packages/source-control-tanstack-source/src/shared/definition.ts, packages/source-control-tanstack-source/src/server/TanStackSourcePullRequestProvider.ts, packages/source-control-tanstack-source/src/server/TanStackSourceIssueTracker.ts

- **Commits & pull requests writing style** [common] — Select "Commit and pull request writing" with three options:
  - "Repository conventions" (default): "Commit messages and pull request titles and descriptions match each project's history."
  - "Conventional Commits": "Conventional Commit prefixes, with short pull request titles and descriptions."
  - "Custom instructions": "Your instructions shape commit messages and pull request titles and descriptions." It shows a textarea with placeholder "Keep commit subjects under 60 characters. Keep pull request descriptions short and plain.", saved on blur.
  
  With mixed targets there are "Write custom instructions for all" and "Apply instructions to all" buttons. Under Advanced:
  - "Follow pull request templates" (default on): "Use the repository's pull request template when it has one."
  - Writer model switch, aria "Use a separate source control writer model": "Model for commit messages, pull request text, and branch or bookmark names. When disabled, use the text generation model configured for this environment."
  
  Error toasts: "Writer model not saved", "Source control writer model not saved".
  - Settings → Source control & issues → section "Commits & pull requests", row "Commit and pull request writing". It can be overridden per project. Select options:
  - "Repository conventions" (default): "Commit messages and pull request titles and descriptions match each project's history." The server adds the last 20 non-merge commit subjects and AGENTS.md (≤20,000 bytes) to the prompt. It also adds CLAUDE.md when the writer model is Claude and the file differs from AGENTS.md.
  - "Conventional Commits": "Conventional Commit prefixes, with short pull request titles and descriptions."
  - "Custom instructions": "Your instructions shape commit messages and pull request titles and descriptions." Textarea placeholder "Keep commit subjects under 60 characters. Keep pull request descriptions short and plain.", saved on blur.

  When targets differ the control shows "Mixed", with "Write custom instructions for all" and "Apply instructions to all". Reset: "Reset commit and pull request writing to default".
  
  Under Advanced:
  - "Follow pull request templates" (default on): "Use the repository's pull request template when it has one."
  - "Source control writer model" (toggle, off follows the text generation model): "Model for commit messages, pull request text, and branch or bookmark names. When disabled, use the text generation model configured for this environment." Related texts: "Connect an environment to choose its source control writer model.", "No text generation providers available.", and the toasts "Source control writer model not saved" / "Writer model not saved".
  - Driven: yes (54-settings-source-control-5.png)
  - Source: apps/web/src/components/settings/SourceControlWritingSettings.tsx, packages/contracts/src/settings.ts, apps/server/src/git/GitManager.ts

- **Review guides toggle** [common] — Switch "Review guides" (beta, default off): "Add a Guide tab to pull requests. An agent explains the changes and points out decisions that need review." When it is on, two more rows appear:
  - Review guide model switch, aria "Use a separate review guide model": "Must be a coding agent: it reads the pull request over many steps. Off uses the writer model, or Codex or Claude if that model is a text generator." With no environment: "Connect an environment to choose its review guide model." Error toast "Review guide model not saved".
  - "Review guide instructions" textarea: "Your preferences for review guides: what to show first, dwell on, or skip. The guide's format and coverage stay the same." Placeholder "Show service interfaces before implementations. Skip test files unless they change behavior. Keep summaries to two sentences." Can be overridden per project.
  - Driven: yes (54-settings-source-control-5.png). Off; not turned on
  - Source: apps/web/src/components/settings/SourceControlWritingSettings.tsx, docs/user/source-control.md

- **Source control app access notice and toast** [niche] — Shown when the server is signed in with the GitHub app but the app is not installed on a repository's owner (`sourceControl.appAccess` returns covered | not-covered | signed-out).
  - The pull request detail panel shows a note: "<app name> isn't installed on <owner>, so requests here use your own GitHub login and its lower rate limit." with link "Install on <owner>".
  - After a clone or publish, an info toast: "Give <app name> access to <owner>" / "It isn't installed there, so GitHub requests for <owner/repo> use your own login and its lower rate limit." with an "Install" button.
  - Nothing renders for servers without the app.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/SourceControlAppAccessNotice.tsx, apps/web/src/components/sourceControlAppAccessToast.ts, apps/web/src/components/pullRequest/PullRequestDetailPanel.tsx

- **Fork PR badge** [niche] — A branch's PR badge also finds PRs opened from a fork. The server decides the branch is cross-repository when its upstream remote's owner/name differs from origin's, or when a non-origin remote is not the PR target. It then searches with an `owner:branch` selector. If the upstream is not set, the badge is missing. The documented fix is `git branch --set-upstream-to=<remote>/<branch>`. When a fork PR is checked out, a remote named after the head owner (or "fork") is added. No separate badge component was found in the web code.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/server/src/git/GitManager.ts, docs/user/source-control.md

- **GitHub star prompt** [niche] — Shown after more than 5 sent prompts (count stored in local storage). It shows at most once per session, and only after 30 s of no input while the window has focus. It is skipped if the server's GitHub account already starred the reference app's own repository (`sourceControl.starred`).
  - Toast "Enjoying <app>?" / "Give us a star on GitHub to let us know!" with buttons "Star on GitHub" and "Dismiss".
  - Starring shows "Starring…" and stars through the server's GitHub account (`sourceControl.star`). Success becomes "Thanks for the star!" / "It really helps <app> grow." for 5 s, with confetti. Otherwise it opens the repo in the browser, or the button becomes "Open GitHub".
  - Any close dismisses it for good. The dismissal is synced across local storage, client settings and every server (`githubStarPromptDismissed`).
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/GitHubStarPrompt.tsx, packages/client-runtime/src/githubStarPrompt.ts

## Projects from git: clone, new project and publish

- **Clone into host folders (ghq layout)** [common] — Lives in Settings → Threads, section "New projects" (on mobile, under Source control). Row "Add project starts in": "Leave empty to use "~/" when the Add Project browser opens.", placeholder "~/". A bare relative value is resolved under home. Switch "Clone into host folders": "Clones go to github.com/owner/repo under the folder above, like ghq." Default off. When on, the clone destination is `<addProjectBaseDirectory>/<host>/<owner>/<repo>` instead of `<base>/<repo>`. The clone folder name stays pinned to the end of the path while the user browses for a destination.
  - Observed (59): Settings → Threads → "New projects": "Add project starts in" (placeholder "~/", "Leave empty to use \"~/\" when the Add Project browser opens.") and "Clone into host folders" (off) "Clones go to github.com/owner/repo under the folder above, like ghq."
  - Driven: yes (59-settings-threads.png)
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, packages/client-runtime/src/operations/projects.ts (getCloneDirectoryPath), packages/contracts/src/settings.ts

- **Add Project: host picker** [core] — Opened from command palette "Add project" (palette is `mod+k`, command `commandPalette.toggle`). The user picks an environment, then sees a "Sources" group:
  - "New project" — "Start a new Git repository from a name". Shown only if the server reports a new-projects root.
  - "Local folder" — "Browse a folder on disk".
  - "Git URL" — "Clone from a remote URL".
  - One "<Host> repository" item per offered host, described "Clone <Host> <path hint>" (for example "Clone GitHub owner/repo").
  
  Offered hosts are sorted ready first, then alphabetically. A host that is not ready is disabled and shows a "Setup Required" button. Its tooltip is the host's auth detail, or the install hint, or "Provider status unavailable. Open Source Control settings and rescan." Clicking it opens settings. Fallback tooltip: "Open Settings -> Source control & issues to configure this provider." A disconnected environment gives the toast "Environment unavailable" / "<env> is not connected."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/CommandPalette.logic.ts, packages/client-runtime/src/operations/projects.ts

- **Add Project: repository entry and URL paste** [core] — Step "repository". Placeholder "Enter Git clone URL", or "Enter GitHub repository (owner/repo)" (the host label and path hint vary).
  - For "Git URL", the submit button reads "Continue". The pasted input is normalized:
    - A bare `owner/name` shorthand becomes the default host's clone URL (`https://github.com/owner/name.git`).
    - A browser page URL inside a repository (/tree, /blob, /pull) is rewritten to the repository URL.
    - A path ending `.git` is left alone.
  - For a host, the button reads "Lookup" and calls `sourceControl.lookupRepository`. Failure toast: "Repository lookup failed".
  - A GitHub input of only `owner/` gives the toast "Repository name incomplete" / "Enter the full owner/repository name."
  - The clone URL follows the host's default transport (HTTPS for GitHub, Forgejo, Origin and TanStack; SSH for GitLab, GitCafe, Bitbucket and Azure).
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/CommandPalette.tsx, packages/client-runtime/src/operations/projects.ts (normalizePastedCloneUrl, githubIncompleteOwnerRepositoryMessage, getDefaultCloneUrl)

- **Add Project: clone destination step** [core] — The query becomes the default destination path. The folder list is labelled "Select where to clone". The submit button reads "Clone", or "Create & Clone" when the folder does not exist yet. Enter submits; Cmd/Ctrl+Enter submits when a browse row is highlighted. Errors:
  - "Clone unavailable" / "This connection needs permission to write source control and add projects."
  - "Clone failed" / "Windows-style paths are only supported on Windows."
  - "Clone failed" / "Relative paths require an active project."
  - "Destination path already exists and is not empty."
  - "Destination path already exists and is not a directory."
  
  On success the palette closes and the project opens. The client waits up to 3 s for the project to sync (6 s when a draft is waiting). If opening fails: "Failed to open project".
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/CommandPalette.tsx, apps/server/src/sourceControl/SourceControlRepositoryService.ts

- **SSH/HTTPS fallback on clone** [common] — With protocol "auto":
  - SSH that fails (auth rejected or unverified host key) is retried over HTTPS. If that also fails, the message adds "… Cloning over HTTPS instead also failed: <detail>".
  - A GitHub HTTPS auth failure is retried over SSH. If that also fails, the message adds "… Cloning over SSH instead also failed: <detail> Run `gh auth setup-git` on the server or add an SSH key to your GitHub account, then retry."
  - An explicit protocol, or credentials embedded in the URL, never fall back.
  - The SSH fallback disables GUI askpass.
  - Direct `sourceControl.cloneRepository` calls time out after 120 s ("The clone timed out after …"). Background project clones have no timeout.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/server/src/sourceControl/SourceControlRepositoryService.ts, packages/contracts/src/sourceControl.ts

- **Background clone progress (ProjectCloneToastCoordinator)** [core] — The clone runs in the background and the project exists right away. Stages: "Connecting", "Counting objects", "Receiving objects", "Resolving deltas", "Checking out files". Progress reads "<stage> · <percent>% · <git detail>", or "· Stalled" after 20 s without git output. Detail is capped at 200 chars and errors at 1000.
  - Running: a loading toast "Cloning <owner/repo>" with a "Cancel" button and no timeout.
  - Done: success toast "Cloned <name>" showing the destination path, 8 s, with an "Open project" button.
  - Failed: error toast "Failed to clone <name>" showing the git error or "The clone failed.", with "Retry" and "Remove project".
  - Cancelled: info toast "Cancelled cloning <name>" with "Retry" and "Remove project".
  - Action failures: "Failed to cancel clone", "Failed to retry clone".
  - Toasts are hidden while the user is viewing that project's draft, because the composer banner shows instead. Finished clones are dropped from the server list after 30 s.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/ProjectCloneToastCoordinator.tsx, packages/client-runtime/src/contractLabels.ts, apps/server/src/project/ProjectCloneTracker.ts, packages/contracts/src/projectClone.ts

- **Clone banner and send block in the composer** [common] — While the project clones, the composer banner shows "Cloning <name>" with progress and "Cancel". Sending is blocked with reason "Cloning repository". After a failure or cancel, the banner shows "Failed to clone <name>" (with the error) or "Cancelled cloning <name>" ("Retry to bring in the repository."), with "Remove project" and "Retry". Sending is blocked with "Repository not cloned". The user can draft the first prompt during the clone. The branch selector refreshes refs when the clone finishes.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/chat/useProjectCloneBanner.tsx, apps/web/src/components/ChatView.tsx, apps/web/src/components/BranchToolbarBranchSelector.tsx

- **New project (git init, README, first commit)** [core] — Started from palette "New project" or the Sources item. Input placeholder "Project name" (1–200 chars). A path preview is shown. If there are several environments, an "Environments" group appears. An item "Add existing project" — "Open a folder or clone a repository" leads back to Sources. The submit button reads "Create & Add", shortcut Enter (Cmd/Ctrl+Enter when a row is highlighted).
  - The server creates `<app home>/projects/<slug>`. Slug: Latin diacritics folded, lowercase, non-alphanumerics become "-", at most 64 chars; empty becomes "project"; Windows reserved names get "-project". Name collisions try `-2` up to 100 attempts, then fail with "Every folder name for "<slug>" is taken."
  - It runs `git init --initial-branch=<init.defaultBranch or main>` and writes README.md (icon image, `# <name>`, a "Created in `[the reference app](…)`" line). It writes assets/icon.svg, a 64×64 tile with initials. Then it force-adds both files and commits "Initial commit".
  - Toasts: "Created <name>" (path). If the commit fails: warning "Created <name> without a first commit" / "<error> The project is in <path>". With no git identity the error is "Git has no name or email on this machine. Set user.name and user.email, then commit." Other errors: "Could not create the project", "Failed to open project" / "… It will appear in the sidebar once this client catches up."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/hooks/useNewProject.ts, apps/server/src/project/ManagedProjectFolders.ts, packages/shared/src/path.ts, packages/contracts/src/project.ts

- **New project: optional private repository** [common] — In the "Options" group a checkbox item reads "Create private repository on GitHub" ("Create private repository" plus a host picker when several hosts qualify). Its description is `<owner>/<folder>` or "Your GitHub account". Default unchecked. Targets are offered hosts that are ready and have a `newRepositoryOwner`: GitHub, Cursor Origin, GitLab, TanStack Source, plus GitCafe and Forgejo when signed in. Bitbucket and Azure are never targets. After creation the client publishes with visibility private. Toasts: success "Published to <Host>" (nameWithOwner); failure "Could not create the <Host> repository" / "<error> Use Publish Repository in the Git menu to try again."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/hooks/useNewProject.ts, packages/client-runtime/src/operations/projects.ts (getNewProjectPublishTargets)

- **Publish Repository** [core] — Shown when a repo has no upstream and no primary remote. The Git actions primary button reads "Publish repository" and the menu item "Publish repository...". (Git actions are hidden by default and turned on in Appearance → Thread details.) A non-repo folder shows "Initialize Git" ("Initializing..."; failure "Git initialization failed").
  - Wizard title "Publish repository", description "Pick where to host it, then point us at a repo to push to." Steps: "Provider", "Repository", "Summary".
  - Provider: cards for offered hosts, ready ones first. Hosts that are not ready show "Setup Required".
  - Repository: the input is prefixed with "<publishHost>/" and prefilled "<account>/"; placeholder is the path hint. The host comes from the definition or from `sourceControl.publishHost` (GitLab/Forgejo).
  - "Visibility": "Private" ("Only invited people", default) or "Public" ("Anyone on the web").
  - "Advanced": "Remote" (default origin) and "Protocol" SSH (default) or HTTPS.
  - Buttons Cancel/Back/Next/"Publish" ("Publishing..."); status "Publishing repository to <Host>...". Errors show under "Publish failed".
  - Summary: "Repository published" / "<branch> is now live on <Host>.", or "Repository created" / "Remote "<remote>" is set up. Make a commit and push it to share your code.", plus "Open on <Host>" and "Done".
  - If the push fails after the repo was created: "Created <repo> and added it as remote "<remote>", but the push failed because SSH authentication was rejected. Add an SSH key to your account, or switch the remote to HTTPS with "git remote set-url …", then push again." (Also variants for an untrusted host key and generic failures.)
  - Opened from the "Publish repository" quick action or the "Publish repository..." menu item when there is no primary remote.
  - Dialog "Publish repository", subtitle "Pick where to host it, then point us at a repo to push to.". Steps: "Provider", "Repository", "Summary".
  - Provider cards list offered hosts, ready ones first, then sorted by label. A host that is not ready shows a "Setup Required" button, which opens Settings → Source control. Its tooltip is the host's install hint, "Provider status unavailable. Open Settings -> Source control & issues and rescan.", or "{provider} is not authenticated. Open Settings -> Source control & issues for setup guidance.".
  - "Repository" field: host prefix plus an owner/name input, prefilled "{account}/". Enter submits. Owner and name must both be non-empty.
  - "Visibility": "Private" ("Only invited people", default) or "Public" ("Anyone on the web").
  - "Advanced": "Remote" (default "origin") and "Protocol" SSH or HTTPS (default SSH).
  - Pending: "Publishing repository to {provider}..." and a "Publishing..." button. Error box: "Publish failed".
  - Summary: "Repository published" with "{branch} is now live on {provider}.", or "Repository created" with 'Remote "{remote}" is set up. Make a commit and push it to share your code.'. It shows nameWithOwner and an "Open on {provider}" button. "Publish result unavailable." if missing.
  - Footer: "Cancel" / "Back" / "Next" / "Publish" / "Done".
  - After a successful publish the app suggests host app access for the new remote.
  - Driven: yes (10-publish-repository-dialog.png, 11-publish-repository-step2.png, 12-publish-repository-advanced.png). Not completed
  - Source: apps/web/src/components/GitActionsControl.tsx, apps/web/src/components/GitActionsControl.logic.ts, apps/web/src/state/sourceControlActions.ts, apps/server/src/sourceControl/SourceControlRepositoryService.ts

- **Add project to another machine** [niche] — Branch toolbar / environment selector item "Add to another machine". Dialog "Add to another machine" / "Clone <repo> and bring the local files git does not track." It has a target machine select, a "Clone over" SSH/HTTPS toggle, a folder field ("Folder on <machine>"), and an optional "Copy ignored files" list (search "Search ignored files"; files over 1 MB are flagged "Over 1 MB"). Note: "Files are copied after the clone finishes. Folders git ignores whole, like node_modules, are left out." Button "Clone to <machine>". Errors: "Choose a folder on the other machine.", "Could not start the clone." It honours the ghq layout setting.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/AddProjectToMachineDialog.tsx, apps/web/src/components/BranchToolbar.tsx

## Issue trackers and the Issues page

- **Issue trackers settings (Linear, Jira)** [core] — Section "Issue trackers" on the Source control page. It is hidden when the server reports no trackers. Loading shows skeletons. A load error shows "Could not load issue trackers" with "Retry".
  - Each tracker row has an icon, a status dot (green when connected with an account), the display name and workspace, and a "Credential rejected" badge when the saved key fails.
  - Summary lines:
    - "Not connected. Add your personal API key to list its issues." (Linear) / "…your API token…" (Jira)
    - "The saved credential was rejected."
    - "Connected as <account> · no projects linked yet. Link one to a Linear team to list its issues." (Jira: "…to a Jira project…")
    - "Connected as <account> · N project(s) linked"
  - Expanding the row shows the credential fields:
    - Linear "Personal API key" (help link linear.app/settings/account/security).
    - Jira "Site" (placeholder "yourteam.atlassian.net"), "Account email" ("you@example.com") and "API token" (id.atlassian.com/manage-profile/security/api-tokens).
  - Description "Stored on the server." with a "Create one" link. A disconnect X has aria "Disconnect <tracker>". Validation: "Enter the <field> first." Fallback error: "The request failed."
  - Observed: "Linear" / "Not connected. Add your personal API key to list its issues."; "Jira" / "Not connected. Add your API token to list its issues."; each row expands with a chevron.
  - Driven: yes (54-settings-source-control-4.png). Not connected
  - Source: apps/web/src/components/settings/IssueTrackerSettings.tsx, packages/client-runtime/src/state/issueTrackers.ts, packages/issue-tracker-linear/src/server/LinearIssueTracker.ts, packages/issue-tracker-jira/src/server/JiraIssueTracker.ts

- **Issue tracker project binding and multiple accounts** [common] — When connected, a "Projects" row reads "Pick one or more <tracker> <team|project>s for each project. Their issues list beside the repository's own, and agents file new issues in the first one unless asked for another." Each project has a multi-select with checkboxes listing "<name> (<key>)". It shows "Not bound" when empty. aria "<tracker> <scope> for <project>". The first pick is the primary scope; the rest are additional scopes (at most 250). A project bound through another account shows as unbound here.
  - If the server has the `issueTrackerAccounts` capability, an "Another account" row ("Connect a second <tracker> workspace or user.") has an "Add account" button. Each added account then gets its own row ("For the new <tracker> account.").
  - Git-host issues need no binding: they come from the project's remote, plus a same-host fork used as origin.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/settings/IssueTrackerSettings.tsx, packages/client-runtime/src/state/issueTrackers.ts, packages/source-control-core/src/shared/definition.ts (issueBindings)

- **Linear and Jira tracker capabilities** [common] — Linear (scope noun "team"): every capability. Open maps to the team's default state; closed maps to its first completed state, or its first canceled state for a canceled close. Jira Cloud (scope noun "project", any *.atlassian.net site): create, edit, comment, labels, assignees, events, search, internal comments; no reactions, templates or linked PRs. Issues move along workflow transitions and new issues are filed as Task. On Jira Service Management, comments default to an internal note.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: packages/issue-tracker-linear/src/server/LinearIssueTracker.ts, packages/issue-tracker-jira/src/server/JiraIssueTracker.ts, docs/user/source-control.md

- **Issues page: list** [core] — Route `/issues`, title "Issues". Opened from the sidebar utility row (which can be hidden under Settings → General → Navigation entries) or palette "Open issues". Both appear only when some environment has the `issues` capability.
  - Rows are grouped per tracker. The group header shows the provider icon and name, "· <host>", and "· N project(s)".
  - Page size 50 per read. "Load more" per tracker group ("Loading…"; "Retry" on failure). Search is debounced 300 ms. The list refreshes on focus.
  - Empty and error states:
    - "Issues unavailable" / "Update this environment's <app> server to browse issues."
    - "Every project is hidden" + "Show all projects"
    - "No trackers to read" / "Add a project whose remote is on a supported tracker."
    - "This tracker cannot be read right now." / "Issues cannot be browsed for this host yet."
    - "Nothing matches that." / "No issues under these filters."
    - Partial errors: "<error> Showing the issues that loaded." + "Retry"
  - A "Refresh issues" button is in the toolbar. Mobile has an equivalent Issues screen.
  - Observed (57): header "Issues"; search "Search issues"; buttons "Sort", "Filters", "Views ▾", provider "All", a refresh icon; group header "GitHub · github.com · 1 project"; rows with an open-state icon, title, "#n", author, comment count and relative time; footer "Load more".
  - Driven: yes (57-issues-page.png)
  - Source: apps/web/src/components/issue/IssuesPage.tsx, apps/web/src/routes/_chat.issues.tsx, apps/web/src/components/sidebar/SidebarChrome.tsx, apps/mobile/src/features/issues/IssuesScreen.tsx

- **Issues page: filters and sort** [core] — "Search issues" field. A "Sort" menu: "Recently updated" (default) or "Newest". A "Filters" menu with:
  - "State": "Open" (default), "Closed", "All".
  - "Involvement": "Everyone" (default), "Assigned to me", "Opened by me", "Mentioning me".
  - "Projects": "All projects" or "N hidden"; "Search projects", "Show all", "No matching projects."
  - "Labels": "Search labels", "No labels found", "The labels could not be read", "More labels exist than are listed here."
  - "Assignee": "Anyone", "Search people", "The people could not be read".
  
  A "Filter by tracker" menu ("All" plus "<Provider> (<host>)") appears with more than one host; hosts that cannot be read are disabled. Preferences persist in local storage under key `<app>.issues.preferences` and in the URL (who, status, hideProjects, host, q, label, assignee, order). Text limit 200 chars, at most 20 labels, at most 1000 hidden projects.
  - Driven: yes (57-issues-page.png). Controls seen; menus not opened
  - Source: apps/web/src/components/issue/IssuesPage.tsx, apps/web/src/components/issue/IssueListFilterPickers.tsx, apps/web/src/components/issue/issueListPreferences.ts

- **Issues saved views** [common] — A Saved views menu shared with the pull requests page. It saves the current filter set. Suggested name and placeholder: "Issues Assigned to Me". Views are stored per device under `<app>.issues.savedViews`. Applying a view replaces the list filters and leaves the open issue alone.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/issue/issueSavedViews.ts, apps/web/src/components/issue/IssuesPage.tsx

- **Issue detail panel** [core] — Clicking a row opens the issue in a right-panel tab. The selection lives in the URL; Back hides the panel. Panel width is stored under `<app>:issue-panel-width`, default half the window. Shortcuts: `mod+alt+b` (`rightPanel.toggle`, unavailable label "Select an issue first"), `mod+w` (`rightPanel.close`), `mod+shift+c` (`thread.copyReference`, copies the issue link).
  - Header: scope and key, an "Open <key> on <Provider>" link, "Refresh issue". The title is editable ("Edit title", Save/Cancel). Meta line: "<author> opened <time>", "closed <time>", and "Read-only" for issues outside every project's scope.
  - "Description" ("Edit description"; placeholder text "_No description provided._").
  - "Labels" and "Assignees" pickers ("Change labels"/"Change assignees"; "This tracker has no labels.", "Nobody can be assigned here."). When disallowed: "Changing labels needs triage access on this tracker."
  - "Linked pull requests" rows, with "Closes this issue". Clicking one opens the PR tab.
  - "Activity (N)" with "Load older comments", "Comments could not be loaded.", "Nothing has happened here yet.", and "Internal note" tags. Reactions bar.
  - Errors: "Could not load this issue" (with "Open on <Provider>"), "Could not refresh this issue", "The issue could not be updated", "Could not change labels" / "The tracker refused it.". A loading ghost is shown first.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/issue/IssueDetailPanel.tsx, apps/web/src/components/issue/IssueDetailGhost.tsx, apps/web/src/components/issue/IssueDetailPanel.browser.test.tsx

- **Issue state transitions** [common] — A state button (aria "Issue state, <state>") opens a menu of the tracker's other named states, such as Jira workflow transitions or Linear states. If there are none, it is a static label. Failure toast: "The state could not be changed" / "The tracker refused it."
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/issue/IssueDetailPanel.tsx, apps/web/src/components/issue/issuePresentation.tsx

- **Issue comments** [core] — A floating composer with aria "Add a comment" and placeholder "Leave a comment" (or the reason it is blocked, for example "You cannot comment here."). Cmd/Ctrl+Enter posts. The send button aria is "Comment" ("Posting comment" while it posts). Dictation controls are included. On trackers with internal comments (Jira Service Management) an audience toggle offers "Internal note" (default) or "Reply to customer". The draft and audience are kept per issue until posted. Failure: "The comment could not be posted".
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/issue/IssueCommentComposer.tsx

- **Link to this thread / linked items** [core] — Next to the issue when it sits beside a thread. A link button shows tooltip "Link to this thread" / "Unlink from this thread". With no thread, "Link to thread" opens the "Link issue to a thread" picker. A counter button reads "Linked from N thread(s)" ("?" when it is unknown). Clicking it searches the command palette by issue URL. Failures: "Could not link the issue" / "Could not unlink the issue" / "The server refused it." Links record source "manual" or "agent" (`thread.issue.link` / `thread.issue.unlink`). Linked issues show in the thread's Linked items. Issue URLs in chat get a hover preview card showing scope, key, state, title and author.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/web/src/components/issue/IssueThreadLinks.tsx, apps/web/src/components/issue/IssueLinkPreview.tsx, packages/contracts/src/orchestrationV2.ts, packages/contracts/src/issue.ts

- **Agent issue MCP tools** [common] — Tools:
  - `list_issues` (state defaults to open; query up to 200 chars; limit 1–100; cursors)
  - `read_issue` (by url or key)
  - `create_issue` (scope defaults to the project's first bound scope; title up to 1024; body up to 65,536; labels up to 50; assignees up to 25)
  - `comment_on_issue` (audience defaults to internal; "Never resend a refused internal note as public.")
  - `set_issue_state`
  - `link_issue` ("Link every issue you work on or file.")
  - `unlink_issue`
  - `list_thread_issues`
  
  Project tools: `<app>_project_clone` ("Clone a repository (`destinationPath` new or empty)") and `<app>_project_create`. With no workspaceRoot, `<app>_project_create` makes a git repo with README, icon and first commit. Remote issue writes need the source-control:write scope.
  - Driven: no (described from code; it needs another host account, a tracker key, or a clone the spec run avoided)
  - Source: apps/server/src/mcp/toolkits/issues/tools.ts, apps/server/src/mcp/toolkits/project/tools.ts

## Reference: setting keys, RPC methods and agent tools

### Worktrees

**Setting keys**
- `defaultThreadEnvMode`: null (inherit; then `<cli>.json`, then `"local"`) | `"local"` | `"worktree"`. Project-overridable.
- `newWorktreesStartFromOrigin`: boolean, default `true`. Project-overridable.
- `worktreeSubmodules`: null (inherit; then `<cli>.json`, then `"recursive"`) | `"recursive"` | `"top-level"` | `"none"`.
- `branchNamingMode`: `"static"` (default) | `"semantic"` | `"custom"`.
- `branchNamePrefix`: string, default `"<cli>"`; empty means no prefix.
- `branchNameInstructions`: string, default `""`.
- `worktreesDirectory`: string, default `""` (= `<home>/.<cli>/worktrees`). Absolute or `~`; not a filesystem root. Environment only.
- `previousWorktreesDirectories`: string[], server-maintained, default `[]`.
- `fastWorktreeCheckout`: boolean, default `false` (macOS, Labs).
- `storageCleanup.worktreeKeepWhen`: `"uncommitted-changes"` (default) | `"any-local-files"` | `"tracked-changes"`.
- `storageCleanup.worktreeAfterDays`: null (default) | 1–3650.
- `storageCleanup.worktreeSettledAfterDays`: null (default) | 0–3650.
- `storageCleanup.worktreeOnMerge`: boolean, default false.
- `storageCleanup.worktreeOnDelete`: boolean, default false.
- `storageCleanup.worktreeUnchanged`: boolean, default false.
- `worktreeCleanup`: null (inherit) | `{mode:"off"}` | `{mode:"custom", rules:{same fields}}`. Per-project override.
- `persistComposerContextStrip`: device setting, "Composer context".
- `<cli>.json` keys: `defaultThreadEnvMode`, `worktreeSubmodules`, `worktreeSparsePatternsPath`, `ignoreRepositories`, `worktreeLayout {create, remove}`, `scripts[].runOnWorktreeCreate`, `scripts[].async` (default true), `scripts[].runOnSettle`, `scripts[].stopOnSettle`.
- Managed policy: capability `worktreeLayoutCommands: false`; `worktreeCleanup` is locked together with `storageCleanup.*`.
- Keybindings: `composer.workspace` = `mod+shift+x`; `composer.previousWorktree` = `mod+shift+l`; `composer.branch` = `mod+shift+g`; `chat.newWithoutProject` = `mod+alt+n` (all `!terminalFocus`).

**RPC methods**
- `orchestration.launchThread` — starts a thread with `workspaceStrategy` `root` / `existing_worktree` / `worktree {baseRef, branch?, startFromOrigin?, repositories?}`.
- `orchestration.dispatchCommand` — carries `prepared-run.retry` (retry worktree preparation) and `thread.metadata.update` (branch/worktreePath binding).
- `orchestration.getWorktreeThreadIds` — lists the threads bound to a worktree (used for orphan checks on delete).
- `subscribeWorktreeSetup` — streams `WorktreeSetupSnapshot` or null for a thread (`includeProjectCheck` optional).
- `worktreeSetup.cancel` — cancels running setup before the agent starts; returns `{cancelled}`.
- `vcs.createWorktree` — creates a worktree in the managed folder (`path` must be null).
- `vcs.removeWorktree` — removes a worktree (`force` option); used after thread delete.
- `vcs.listRefs` / `vcs.switchRef` / `vcs.createRef` / `vcs.refreshStatus` — base-branch picker and branch switching; switch and create go through the shared-checkout guard.
- `workspace.taskFolder` — reads a thread's multi-repo task folder.
- `workspace.addTaskFolderRepository` — adds a worktree of another tracked repo to a running thread.
- `workspace.layoutCommands` — reads the `worktreeLayout` commands and their approval state.
- `workspace.approveLayoutCommands` — approves (exact text) or revokes (`command: null`) layout commands.
- `threads.moveWorkspace` — moves a thread to a project, scratch, directory, or repaired project directory.
- `projects.createFromThread` / `projects.ensureScratch` — turns a scratch thread into a project, or ensures the No-project scratch project exists.
- `server.runStorageCleanup` — runs cleanup now ("Delete now") and returns a `StorageCleanupReport`.
- `server.getStorageCleanupReport` — returns the last cleanup report or null.
- MCP tools (agents): `<cli>_worktree_handoff`, `<cli>_worktree_status`, `<cli>_worktree_list`.

### Branches and Git actions

**Setting keys**
- threadDetailsItems (client): Record<id, boolean>, sparse overrides. gitActions default false; changes default true; branch default true; repositories defaults to the saved gitActions value, else true.
- threadDetailsOrder (client): string[], default [] (default order). Block ids include "branch", "git", "repositories".
- sourceControlWritingStyle (server, project-overridable): { mode: "repo_conventions" | "conventional_commits" | "custom" (default "repo_conventions"), customInstructions: string (default ""), followChangeRequestTemplates: boolean (default true) }. A legacy plain string is read as custom, or as repo_conventions when empty.
- sourceControlWriterModelSelection (server, project-overridable): ModelSelection or null (default null = follow textGenerationModelSelection).
- textGenerationModelSelection (server): default Codex instance with the default text model and reasoning effort.
- defaultAutoPull (server, project-overridable): boolean, default false. projectAutoPullOverrides: Record<ProjectId, boolean>, default {} (legacy).
- automaticGitFetchInterval (server): duration in ms, default 30 s (0 = off; auto pull then falls back to 30 s pacing but only runs at startup).
- newWorktreesStartFromOrigin (server): boolean, default true.
- offeredSourceControlProviders (server): Record<kind, boolean>, default {} (only the default host offered).
- branchNamingMode "static" | "semantic" | "custom" (default "static"), branchNamePrefix (default the app's short name), branchNameInstructions (default ""): worktree branch names.
- pullRequestMergeMethod: merge method or null (default null). removeAgentCreditsOnMerge: boolean, default false.
- diffIgnoreWhitespace (client): affects the Changes row totals.
- Keybinding: composer.branch = mod+shift+g (when !terminalFocus). Neighbors: composer.workspace mod+shift+x, composer.previousWorktree mod+shift+l, pullRequest.copyNumber mod+shift+k.

**RPC methods**
- git.runStackedAction: streams progress events and the final result for commit, push, create_pr, commit_push, commit_push_pr. Input carries actionId, cwd, commitMessage (≤10,000), featureBranch, expectedBranch, filePaths, threadId, projectId.
- vcs.pull: fast-forward pull of the current branch; returns pulled or skipped_up_to_date with the upstream ref.
- vcs.refreshStatus: forces a status refresh (localOnly, omitResult options).
- subscribeVcsStatus: status stream (snapshot, localUpdated, remoteUpdated); includeRemote and omitWorkingTreeFiles options.
- subscribeVcsBranch / vcs.refreshBranch: lightweight branch-name and isRepo stream and its refresh.
- vcs.listRefs: paginated refs (query, cursor, limit ≤200, refKind all/local/remote, includeMatchingRemoteRefs).
- vcs.createRef: creates a branch, optionally switching to it (busy-checkout guarded).
- vcs.switchRef: checks out a local or remote ref (busy-checkout guarded); returns the resulting refName.
- vcs.init: initializes a repository ("Initialize Git").
- vcs.createWorktree / vcs.removeWorktree: worktree management used by branch and worktree selection.
- git.resolvePullRequest / git.preparePullRequestThread: resolve a PR reference and check it out locally or in a worktree for a thread.
- sourceControl.publishRepository / sourceControl.publishHost: create the remote repository, add the remote and push; resolve the host prefix for the wizard.
- server.discoverSourceControl: host availability and authentication for publish readiness.
- pullRequests.runAction: host-side PR actions, including merge and update-branch (merge or rebase).
- review.getDiffPreview: branch-range totals for the Changes row.
- workspace.listFolders / workspace.addTaskFolderRepository: list and add repositories for "Other repositories...".

### Checkpoints and diffs

**Setting keys**
- `diffLayout`: "stacked" (default) | "split". Client setting; also changed by the pane toggle.
- `diffIgnoreWhitespace`: boolean, default true. The pane toggle overrides it for the session only.
- `diffFilesCollapsed`: boolean, default true. Applies to the Diff pane and the PR Code tab; tool-call diffs ignore it.
- `diffColorScheme`: "red-green" (default) | "blue-orange".
- `wordWrap`: boolean, default true (Appearance). The pane's wrap toggle overrides it while the pane is mounted.
- `proactivePanelsEnabled`: boolean, default false.
- `pullRequestLinksOpenInApp`: boolean, default true. Also governs local commit links.
- `threadDetailsItems.changes`: thread-details "Changes" row, visible by default.
- localStorage (not settings): `<app>:diff-panel-state:v1` (per-thread scope, default scope "branch", base refs, repository); `<app>.diffFileTreeOpen` (false); `<app>.diffHideTestFiles` (false); `<app>:diff-file-tree-width` (default fraction 0.4).
- Keybindings: `diff.toggle` = `mod+d` (when `!terminalFocus`); `rightPanel.toggle` = `mod+alt+b`; `rightPanel.toggleMaximized` = `mod+alt+e`; `chat.find` = `mod+f` (when not in the terminal or preview).

**RPC methods**
- `orchestration.getTurnDiff`: patch for a turn range (`fromTurnCount`..`toTurnCount`, `ignoreWhitespace`). Returns the thread-folder `diff` plus per-repository `repositories[]`.
- `orchestration.getFullThreadDiff`: patch from thread start to `toTurnCount`; the web uses it when `fromTurnCount` is 0.
- `orchestration.dispatchCommand` with `checkpoint.rollback {threadId, scopeId, checkpointId, restoreFiles?}`: rewind ("Edit from here"). `checkpoint.rollback.fail` records a failure for the client.
- `orchestration.dispatchCommand` with `thread.fork`: "Fork from this response".
- `orchestration.getTurnItem`: loads a file-change item's recorded patch for the tool-call diff.
- `review.getDiffPreview`: Uncommitted, Changes and commit diff metadata and patches (`sourceKind`, `baseRef`, `commitSha`, `metadataOnly`, `file`, `ignoreWhitespace`).
- `review.getDiffFileContents`: old and new full file contents for expanding context in a Git-scope diff.
- `review.getBranchCommits`: newest commits for the Commits submenu (max 100, `truncated` flag).
- `vcs` status and list-refs queries: Git status and the base-ref picker (local and remote refs, 100 each).
- `pullRequests.diffFileContents`: the PR Code tab equivalent; it shares `diffFilesCollapsed`.

### Pull requests

**Setting keys**
- `pullRequestLinksOpenInApp` (client): boolean, default `true`.
- `pullRequestMergeMethod` (server, project-overridable): `null` (= Last selected) | "merge" | "squash" | "rebase" | "fast-forward" (the UI offers merge/squash/rebase). Default `null`.
- `pullRequestMergeMethodOverrides` (client, legacy): record of project key → merge method. Default `{}`.
- `removeAgentCreditsOnMerge` (server, project-overridable): boolean, default `false`.
- `reviewGuidesEnabled` (server): boolean, default `false`.
- `reviewGuideModelSelection` (server, project-overridable): ModelSelection | null, default `null` (falls back to the writer model, or Codex/Claude). It must be a coding agent.
- `reviewGuideInstructions` (server, project-overridable): trimmed string, default `""`.
- `sidebarAutoSettleOnMerge` ("Auto-settle merged threads"): boolean, default `true`.
- `sidebarAutoSettleKeepPullRequests` ("Keep threads with a PR"): boolean, default `false`.
- Pull request routing permission per environment (device-local catalog): "off" (default) | "read" | "read-write".
- Keybindings: `thread.copyReference` = `mod+shift+c` (!terminalFocus); `pullRequest.copyNumber` = `mod+shift+k` (!terminalFocus).
- Device-local stores (localStorage): list preferences, saved views, review drafts, comment filter `{bots:false, resolved:false}`, linked-PR sort (default "updated"), file tree open state, panel width, recent details (20).

**RPC methods**
- `pullRequests.list` — list PRs across projects and hosts with filters and paging.
- `pullRequests.listStats` — per-row stats (diff size, comments) for visible rows.
- `pullRequests.filterOptions` — author and label options for the Filters menu.
- `pullRequests.summary` — compact shared PR summary (state, checks, review).
- `pullRequests.routing` — which environments can read or act for a PR (sharing).
- `pullRequests.routingIdentity` — account identity used to match routing peers.
- `pullRequests.stack` — stack layers for a PR.
- `pullRequests.linkedThreads` — threads linked to a PR.
- `pullRequests.detail` — full PR detail with capabilities.
- `pullRequests.preview` — link-preview card data.
- `pullRequests.checks` — check runs.
- `pullRequests.activity` — timeline, comments and review threads.
- `pullRequests.artifacts` — GitHub artifacts per revision (paged, optional HTML).
- `pullRequests.reviewGuide` — stored guide and run state.
- `pullRequests.generateReviewGuide` — start or join a guide run.
- `pullRequests.threadComments` — more comments in one review thread.
- `pullRequests.diffFileContents` — expand unchanged context or load a withheld file.
- `pullRequests.filesViewed` / `pullRequests.setFilesViewed` — read and write viewed ticks.
- `pullRequests.changeBreakdown` — code/tests/docs/generated/mocks line breakdown.
- `pullRequests.runAction` — merge, ready, draft, close, reopen, delete-branch, update-branch, enable/disable-auto-merge, revert, approve-workflows (including stack variants).
- `pullRequests.update` — edit title, body or maintainer edits.
- `pullRequests.comment` / `pullRequests.updateComment` — post or edit a comment.
- `pullRequests.submitReview` — submit a review with verdict and line comments (head-pinned).
- `pullRequests.replyToThread` / `pullRequests.setThreadResolution` — reply to, resolve or unresolve a review thread.
- `pullRequests.setReaction` — toggle a reaction.
- `pullRequests.invalidate` — force a re-read from the host.
- `pullRequests.reportState` — client-reported state to update linked snapshots.
- `pullRequests.subscribeRefreshes` / `pullRequests.subscribeLinkedThreadRefreshes` — push refresh signals.
- `pullRequests.reviewerCandidates` / `pullRequests.requestReviewers` — reviewer picker.
- `pullRequests.labelCandidates` / `pullRequests.setLabels` — label picker.
- `git.resolvePullRequest` — resolve a URL, checkout command or #n in the checkout dialog.
- `git.preparePullRequestThread` — check out a PR locally or in a new worktree for a thread.
- `git.runStackedAction` — commit / push / create PR from Git actions.
- Orchestration commands: `thread.pull-request.link`, `thread.pull-request.unlink`, `thread.pull-request.watch`, `thread.pull-request.sync`, `thread.pull-request-link.sync`. Events: `thread.pull-request-synced`, `thread.pull-request-link-updated`.

### Hosts, projects and issue trackers

**Setting keys**

**Server-scoped unless noted:**
- `offeredSourceControlProviders`: Record<kind, boolean>, default `{}`. Unset means off, except the default host (github), which is on.
- `sourceControlHosts`: Record<kind, object>, default `{}`.
  - GitHub and TanStack Source: `{ hosts: { <host>: { account?, enabled (default true), owners?: {owner: login}, repositories?: {"owner/name": login} } }, tokens: { <host>: secret }, signIns: { <host>: session } }`.
  - Bitbucket: `{ accessToken, email, apiToken }`.
  - GitCafe: `{ token }`.
- `defaultAutoPull`: boolean, default false. Per-project override.
- `removeAgentCreditsOnMerge`: boolean, default false.
- `pullRequestMergeMethod`: null | "merge" | "squash" | "rebase", default null ("Last selected").
- `sourceControlWritingStyle`: `{ mode: "repo_conventions" (default) | "conventional_commits" | "custom", customInstructions: "" , followChangeRequestTemplates: true }`. A legacy string value decodes to custom.
- `sourceControlWriterModelSelection`: ModelSelection | null, default null.
- `reviewGuidesEnabled`: boolean, default false.
- `reviewGuideModelSelection`: ModelSelection | null, default null.
- `reviewGuideInstructions`: string, default "".
- `addProjectBaseDirectory`: string, default "" (means "~/").
- `ghqCloneLayout`: boolean, default false.
- `githubStarPromptDismissed`: boolean, default false. Server setting, mirrored in client settings.
- Issue-tracker credentials and bindings are stored server-side through `issueTrackers.connect` / `bindProject`, not in user settings. At most 250 additional scopes per binding.
- Client local storage (not settings): `<app>.issues.preferences`, `<app>.issues.savedViews`, `<app>:issue-panel-width`, `<app>:github-star-prompt:sent`, `<app>:github-star-prompt:dismissed`.

**RPC methods**

- `server.discoverSourceControl` — scan VCS tools and hosting CLIs; returns versions, auth status, accounts and appSignIn.
- `server.updateSettings` — saves offered hosts, host accounts, tokens, sign-out (empty signIns), and all keys above.
- `sourceControl.lookupRepository` — resolve `owner/repo` on a host to its HTTPS and SSH URLs.
- `sourceControl.cloneRepository` — one-shot clone (120 s timeout, SSH/HTTPS fallback).
- `sourceControl.publishRepository` — create a remote repo (private/public), add the remote, push; status pushed | remote_added.
- `sourceControl.publishHost` — host a checkout would publish to, for hosts without a fixed host.
- `sourceControl.signInStart` / `sourceControl.signInWait` / `sourceControl.signInCancel` — GitHub app device-code sign-in.
- `sourceControl.appAccess` — whether the app sign-in reaches a repository (covered | not-covered | signed-out).
- `sourceControl.starred` / `sourceControl.star` — check and star a repo as the server's forge account (star prompt).
- `projectClone.start` / `projectClone.cancel` / `projectClone.retry` / `subscribeProjectClones` — background clone with progress snapshots.
- `projects.createNew` — new named project (git init, README, icon, first commit; returns `commitError`).
- `vcs.init` — initialize Git in an existing folder.
- `issues.list` / `issues.summaries` / `issues.detail` / `issues.comments` / `issues.templates` / `issues.candidates` — read issues, labels, people and templates.
- `issues.create` / `issues.comment` / `issues.update` / `issues.setState` / `issues.react` — write issues.
- `issues.linkedThreads` — threads that link an issue.
- `issueTrackers.list` / `issueTrackers.connect` / `issueTrackers.bindProject` — standalone tracker connections, accounts and project scope bindings.
- Orchestration commands `thread.issue.link` / `thread.issue.unlink` — thread ↔ issue links (source manual | agent).

## Not covered

These are in scope but were not verified in the running app. Their blocks above come from the source.

- Real write actions on a host. To avoid acting as the signed-in account, the spec run did not merge, approve, comment, submit a review, close, convert to draft, request reviewers, change labels or react on a pull request. Inline confirms, toasts and failure hints for these are from code.
- PR creation that succeeds. The only remote was a local bare repository, so Create PR failed with the "No unknown source control provider is registered." toast. The success toast, auto-linking of the new PR and the default-branch confirmation were not seen.
- PR checkout into a worktree or into the local checkout, from the detail header, the branch picker or the Work on PR dialog.
- Linking PRs or issues to threads, the Linked items panel with content, and the thread-details PR rows and their conflict and update-branch states.
- PR watching (babysit): the 2-minute sweep, wakes on CI, comments and conflicts, and the stop rules.
- Stacks: the stack popover, Merge stack, Auto-merge stack and Rebase stack.
- Review guides (the Guide tab and its tour), because the beta setting was left off.
- Merge conflicts during pull, update-branch or stack rebase, and the conflict prompts handed to an agent.
- Pull (fast-forward), behind and ahead counts, Automatically pull runs, and the branch mismatch banner with "Restore branch".
- Branch checkout from the picker (local, remote, another worktree), dirty-tree failures and the shared-checkout busy guard.
- Hosts other than GitHub: GitLab, Forgejo / Gitea, Bitbucket, Azure DevOps, GitCafe, Cursor Origin, TanStack Source. Only their status rows were seen. Host tokens, the per-owner account rules, the GitHub app device-flow sign-in and the app access notice were not opened, because they show or change account data.
- Linear and Jira: connecting, project binding, the issue detail panel, state transitions, comments and agent issue tools.
- Add Project: the host picker, clone by URL, SSH/HTTPS fallback, background clone progress, the clone banner, New project and its private-repository option. Publish repository was opened through step 2 and the advanced section but not completed.
- Multi-repository projects (task folders): repository pickers, per-repository checkpoints, "Revert repositories too" and the skipped-repository toast.
- Project setup scripts (runOnWorktreeCreate), custom worktreeLayout commands and their approval dialog, sparse checkout, submodule modes other than the default, and Fast worktree checkout in use.
- Worktree cleanup runs: "Delete now", the last-run report, deletion on thread delete, archive behaviour and recreation of a missing worktree.
- Moving a thread's workspace, "Previous worktree", multiple-model sends forcing worktrees, and scratch (no project) threads.
- Agent MCP tools for worktrees, pull requests and issues, and the push-hooks approval for agent PR creation.
- Fork from this response, provider-native revert, and the rewind error paths. One rewind with "Revert files too" was driven.
- Diff pane: inline review comments, find in diff, hide test files, image previews, large-diff limits, tool-call diffs and local commit links.
- Mobile: the review sheet, the Git sheets, the branches and worktrees sheet, and the mobile pull requests screens.
- Cross-environment PR sharing, link previews on hover, `#` PR references in the composer, and the GitHub star prompt.

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Status caching** [niche] — Local status results are cached for 1 s. The branch PR lookup is cached 60 s, or 5 min when there is no PR, with exponential backoff on host failures. (from the 2026-12-17 map; apps/server/src/git/GitManager.ts)
- **PR base resolution** [common] — The PR base is the configured merge base, then the recorded branch base, upstream, host default branch, remote HEAD, then main. (from the 2026-12-17 map; GitManager.resolvePrBase)
- **Draft and label fallbacks at create** [niche] — When a host cannot open a draft, the PR is converted to draft after opening and the result says why. Labels are applied at create; a failure is reported (labelsAdded false) without failing the action. (from the 2026-12-17 map; GitManager.draftOpened)
- **Private PRs** [niche] — TanStack Source only: the branch is pushed to a private companion repository so only writers see it. (from the 2026-12-17 map; SourceControlProvider.privateChangeRequestRemote, GitManager.openPrivatePullRequest)
- **PR checkout bookkeeping** [niche] — Local checkout sets the upstream to the PR head remote. The branch is marked `branch.<b>.pull-request` so later threads on it tie back to the PR. On a detached HEAD the PR is found by its head commit (`refs/pull/N/head`). (from the 2026-12-17 map; GitManager.ensurePullRequestHeadRemote, checkedOutPullRequest, commitPullRequest)
- **Live PR event streams** [niche] — GitHub and TanStack Source push PR changes over event streams; other hosts poll with watch fingerprints. (from the 2026-12-17 map; gitHubPullRequestEvents.ts, tanStackSourceEvents.ts)
- **Merge commands run by agents** [niche] — Besides create commands, merge commands such as `gh pr merge` and `glab mr merge`, and `src pr create`, are recognised in agent shells to refresh or link PRs. (from the 2026-12-17 map; definition.changeRequestCloseCommand/CreateCommand)
- **Native GitHub stack internals** [niche] — A PR can be linked into a stack from its base chain, and layers are cascade-rebased after squash merges. (from the 2026-12-17 map; githubStackLink.ts, githubStackRebase.ts)
- **Private media proxy** [niche] — Images and videos behind host auth (GitHub uploads, TanStack Source) are proxied through the server. (from the 2026-12-17 map; gitHubMediaFetch.ts, tanStackSourceMediaFetch.ts)
- **Source control rate limiter** [niche] — One limiter per credential, with separate reserves for background and interactive requests, and retry hints. Remote recognition handles SSH aliases and self-hosted servers. (from the 2026-12-17 map; source-control-core/src/server/SourceControlRateLimit.ts, GitHubQuota.ts, GitHubRequestPolicy.ts, discovery.ts)
- **Local branch cleanup** [niche] — Discarding a task worktree deletes its local branch. Jira bodies are converted from Atlassian Document Format. (from the 2026-12-17 map; GitWorkflowService.deleteLocalBranch, packages/issue-tracker-jira adf.ts)
