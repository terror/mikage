# Feature map: git, worktrees and source control

Source: 
Scope: apps/server/src/git, packages/source-control-*, packages/issue-tracker-*, packages/secret-provider-*
(plus the contracts/RPC/MCP surfaces that expose them: packages/contracts/src/{git,pullRequest,issue,secretRequest}.ts, apps/server/src/ws.ts, apps/server/src/mcp/toolkits/{pullRequests,issues,worktree}).

Centrality key: [core] = in the main daily loop; [common] = regular use; [niche] = edge/host-specific.

Architecture in one paragraph: every git host is a plugin package exposing a shared `SourceControlDefinition` (client+server: URL parsing, terminology "pull request"/"merge request", icon, checkout command, supported actions) plus a server driver that provides three ports: `SourceControlProvider` (repo-level: list/create/checkout change requests, default branch, clone URLs, create repo), `PullRequestProvider` (rich review surface: ~45 operations) and `IssueTracker`. `GitManager` (5k lines) orchestrates local git + provider for status, commit/push/PR flows and PR checkout. Hosts: GitHub (gh CLI + REST/GraphQL), GitLab (glab), Azure DevOps (az), Forgejo/Codeberg (fj/gt), Bitbucket (API token), GitCafe (API/cafe), TanStack Source (src CLI/API), Cursor Origin (origin CLI). Standalone trackers: Linear, Jira. Secret provider: 1Password.

## 1. Local git status and branches

- **Live git status** [core] - see branch, dirty files/insertions/deletions, ahead/behind upstream, ahead-of-default, and the branch's PR badge. Local and remote status are split and cached (1 s result cache, PR lookup 60 s / 5 min no-PR, exponential backoff on host failures); a status stream (`VcsStatusSubscriptionInput`) pushes updates; passive observers get cached remote state. Files: apps/server/src/git/GitManager.ts (status/localStatus/remoteStatus/branchPullRequest), apps/server/src/git/GitWorkflowService.ts, packages/contracts/src/git.ts.
- **Branch picker / list refs** [core] - search local and remote branches with paging, see which are current/default/checked out in a worktree. `vcs.listRefs` (query, cursor, refKind local/remote/all). Files: GitWorkflowService.ts (listRefs), contracts/git.ts (VcsRef, VcsListRefsInput).
- **Create / switch branch** [core] - create a branch (optionally switching to it) or check out another ref. `vcs.createRef`, `vcs.switchRef`; the base is recorded in git config and shared with hosts that track it (`recordBranchBase`). Files: GitWorkflowService.ts, GitManager.ts (shareBranchBase).
- **Shared-checkout guard** [common] - refuses to switch branches in a checkout where another thread is mid-run, telling the user which threads are busy and suggesting a worktree. Files: apps/server/src/git/sharedCheckoutGuard.ts.
- **Rename branch** [common] - thread/task branches are renamed (e.g. from a temp name) with collision handling. GitWorkflowService.renameBranch, used by workspace/TaskFolders and ThreadLaunchService.
- **Pull current branch** [common] - one-click pull; reports pulled vs already up to date. `vcs.pull`. GitWorkflowService.pullCurrentBranch.
- **Auto-pull default branch** [niche] - background pull of the default branch when the checkout is clean and still on it (skips on local changes / branch moved). GitWorkflowService.autoPullDefaultBranch, used by VcsStatusBroadcaster.
- **Init repository** [niche] - turn a folder into a git repo. `vcs.init`.
- **Delete local branch** [niche] - used when discarding task worktrees. GitWorkflowService.deleteLocalBranch.
- **Remote helpers** [infra] - parse remote names/refs, pick primary remote, fetch a remote/branch. apps/server/src/git/remoteRefs.ts.

## 2. Worktrees

- **Create worktree for a thread** [core] - run a thread on its own branch in a separate worktree, from a chosen base ref (fetched from the right remote first). `vcs.createWorktree` (refName, newRefName, baseRefName, path). Files: GitManager.createWorktree, GitWorkflowService (resolveWorktreeBaseRemote, fetchWorktreeBaseCommit).
- **Submodules in worktrees** [niche] - new worktrees get submodules checked out. GitManager.updateWorktreeSubmodules.
- **Remove / prune worktrees** [common] - delete a thread's worktree (optionally force) and prune stale entries; restore a missing one. `vcs.removeWorktree`; GitWorkflowService.removeWorktree/pruneWorktrees.
- **Worktree MCP tools for agents** [common] - agents can list worktrees, read status, and hand off work: `worktree_list`, `worktree_status`, `worktree_handoff`. apps/server/src/mcp/toolkits/worktree.

## 3. Commit / push / open PR ("stacked git action")

- **One-button git action** [core] - commit, push, create PR, commit+push, or commit+push+PR in one step (`git.runStackedAction`). Progress events stream per phase (branch, commit, push, pr) including git hook start/output/finish; result toast with "Open PR" or follow-up action CTA. Can restrict to selected files and refuse if the branch moved (`expectedBranch`). Files: GitManager.ts (runStackedAction, runCommitStep, runPrStep, buildCompletionToast), contracts/git.ts (GitStackedAction, GitActionProgressEvent).
- **AI commit messages** [core] - empty message -> model writes subject/body from staged summary+patch. Style modes: repo conventions (last 20 subjects + AGENTS.md / CLAUDE.md), Conventional Commits, or custom instructions. Custom message also accepted. GitManager.ts (resolveCommitAndBranchSuggestion, resolveStylePolicy).
- **Auto feature branch** [core] - when committing on the default branch, creates a model-named feature branch (deduped) before committing. GitManager.ts (runFeatureBranchStep).
- **AI PR title/body** [core] - model writes PR content from the branch range, optionally following the repo's PR template (GitHub/GitLab/Azure/Forgejo template detectors). GitManager.ts (runPrStep), packages/source-control-*/src/server/*ChangeRequestTemplate.ts.
- **PR base resolution** [common] - base = configured merge base, recorded branch base, upstream, host default branch, remote HEAD, then main. GitManager.resolvePrBase.
- **Open existing instead of duplicate** [common] - if a PR for the branch is already open, returns it (`opened_existing`).
- **Draft PRs** [common] - open as draft; falls back to converting after open and reports why it could not be a draft. GitManager.draftOpened.
- **Labels at create** [niche] - apply labels; reports labelsAdded=false without failing.
- **Private PRs** [niche] - TanStack Source only: push the branch to a private companion repo so only writers see it. SourceControlProvider.privateChangeRequestRemote, GitManager.openPrivatePullRequest.
- **Push hook approval** [niche] - pushes that would run unapproved repo hooks fail with `GitPushHooksUnapprovedError` (digest of commands) until approved. GitManager.requireApprovedPushHooks.
- **Fork / cross-repo heads** [niche] - head context detection for forks, owner:branch selectors, publishing remote discovery. GitManager.ts (resolveBranchHeadContext, findPublishedBranchRemote).
- **Auto-link created PR to thread** [core] - a PR created from a thread is linked to it (`thread.pull-request.link`, source "created"). apps/server/src/git/linkCreatedPullRequest.ts.
- **Refresh PRs after push** [common] - a push triggers project PR refresh. apps/server/src/git/refreshPushedPullRequests.ts.
- **Agent PR tools** [core] - MCP: `pull_request_create`, `pull_request_update`, `pull_request_merge`, `pull_request_review`, `pull_request_respond`, `pull_request_read/list`, `ci_logs`, `ci_rerun`, link/unlink/watch. apps/server/src/mcp/toolkits/pullRequests/tools.ts.

## 4. Checking out PRs into threads

- **Resolve PR reference** [common] - paste a URL/#number and get the PR (`git.resolvePullRequest`).
- **Open PR as thread (local or worktree)** [core] - `git.preparePullRequestThread` mode local (requires clean tree, provider checkout, sets upstream to PR head remote) or worktree (reuses existing worktree of the branch or creates one; runs project setup script). Reports if it could not reach the PR head. GitManager.preparePullRequestThread, ensurePullRequestHeadRemote, materializePullRequestHeadBranch.
- **Remember PR checkout** [niche] - marks branch.<b>.pull-request so later threads on that branch tie back to the PR. GitManager.checkedOutPullRequest.
- **Detached HEAD PR lookup** [niche] - find the PR whose head is at a commit (refs/pull/N/head). GitManager.commitPullRequest.

## 5. Pull request browsing and review (PullRequestProvider)

- **PR list / inbox** [core] - list PRs across projects/repos with state (open/closed/merged/all), involvement (authored/reviewing), filters (draft, review decision, checks passing/failing, labels incl. excluded, author), search, cursor paging; lazy stats (+/-). listChangeRequests/listChangeRequestsAcross/listChangeRequestStats; filter options via listRepositoryLabels/searchRepositoryAuthors. packages/source-control-core/src/server/PullRequestProvider.ts, contracts/pullRequest.ts.
- **PR detail and conversation** [core] - title/body/author/labels/mergeability/review decision/checks/merge queue, timeline activity, reactions, review threads. getChangeRequest, getChangeRequestActivity, getReviewThreadComments, getChangeRequestPreview/Summary.
- **Diff viewer** [core] - paged diff, file paths incl. renames, per-file contents, file line stats, change breakdown. getDiff, getDiffFilePaths, getDiffFileContents, getFileStats; packages/source-control-core/src/server/diffFileRevisions.ts.
- **Viewed files** [common] - mark files viewed; stored on host (GitHub) or locally per environment with revision invalidation (others). getFilesViewed/setFilesViewed/getFileRevisions.
- **Submit review** [core] - comment/approve/request-changes with inline and range comments, pinned to head SHA. submitReview.
- **Comment, edit comment, reply, resolve thread, react** [core] - comment, updateComment, replyToThread, setThreadResolution, setReaction (8 emoji).
- **Edit PR** [common] - update title/body/base. updateChangeRequest.
- **Reviewers and labels** [common] - request/unrequest reviewers (users/teams) with candidate search; set labels. listReviewerCandidates, setReviewerRequest, listLabelCandidates, setLabels.
- **Composer references** [niche] - autocomplete #issues/!MRs; host-specific autolinking of #123/SHAs/@mentions in rendered text. searchRepositoryReferences; packages/source-control-github/src/shared/referenceAutolinks.ts.
- **CI checks** [core] - checks rollup with dedupe across reruns, tail logs, rerun failed jobs, approve pending fork workflows. getChangeRequestChecks, getCheckLogs, rerunChecks; source-control-core/src/server/pullRequestChecks.ts; GitHub gitHubConditionalChecks.ts.
- **Artifacts** [niche] - GitHub-only bot report comments/artifacts. getChangeRequestArtifacts.
- **Private media** [niche] - images/videos behind host auth proxied through the server (GitHub uploads, TanStack). gitHubMediaFetch.ts, tanStackSourceMediaFetch.ts.
- **Live PR updates** [common] - GitHub/TanStack event streams, otherwise polling with watch fingerprints; agent `watch_pull_request` reopens a thread when checks change. changeRequestEvents, getChangeRequestWatchFingerprint; gitHubPullRequestEvents.ts, tanStackSourceEvents.ts.
- **Shell-command detection** [niche] - regexes recognise `gh pr merge`, `glab mr merge`, `src pr create` etc. run by agents to refresh/link PRs. definition.changeRequestCloseCommand/CreateCommand.

## 6. Merge and PR lifecycle actions

- **Merge** [core] - merge/squash/rebase/fast-forward per host capability, pinned to expected head SHA; agent co-author trailers and "Generated with Claude Code"-style footers stripped from merge messages. runAction("merge"); source-control-core/src/server/mergeMessage.ts.
- **Ready / draft / close / reopen** [common] - runAction.
- **Update branch** [common] - merge or rebase base into head. runAction("update-branch"), updateMethods.
- **Auto-merge on/off, merge queue status** [common] - enable/disable auto-merge; queue position/state shown.
- **Delete head branch, revert** [niche] - runAction("delete-branch" | "revert").
- Host action matrix: GitHub all 11; GitLab all but approve-workflows; TanStack merge/ready/draft/close/reopen/update/auto-merge/revert; Azure merge/ready/draft/close/reopen/auto-merge; Forgejo merge/close/reopen/update/auto-merge; GitCafe ready/draft/close/reopen/merge/update; Origin merge/ready/draft/close/reopen; Bitbucket merge/close.

## 7. Stacked PRs

- **Thread PR stacks** [common] - a thread can own several PRs; UI shows native or derived stack chains, badge with layer count. packages/source-control-core/src/shared/threadPullRequests.ts.
- **Native GitHub stacks** [niche] - link a PR into a stack from its base chain, merge/update/auto-merge a whole stack, cascade-rebase layers after squash merges. githubStackLink.ts, githubStackActions.ts, githubStackRebase.ts. Stack support also in GitCafe and TanStack (`stacks: true`).

## 8. Hosts, accounts and repositories

- **Host detection** [core] - each definition recognises remotes (incl. SSH aliases, GHE, self-hosted), probes CLI install/auth, gives install/login hints. source-control-core/src/server/discovery.ts, each definition.ts recognizeRemote.
- **Credentials** [core] - GitHub token sources: settings token, GitHub App, env (GH_TOKEN), gh CLI; multiple accounts per host; access hints on refusal. GitHubCredentials.ts, GitCafeCredentials.ts, TanStackSourceCredentials.ts.
- **GitHub App sign-in** [common] - device-style app sign-in with token refresh, installation coverage checks ("app not installed on this repo"). GitHubAppSignIn.ts, GitHubAppAccess.ts; RPC sourceControl.signInStart/Wait/Cancel, sourceControl.appAccess.
- **Clone repository** [common] - look up a repo and clone via https/ssh URLs. getRepositoryCloneUrls; RPC sourceControl.lookupRepository/cloneRepository.
- **Publish repository** [common] - create a new public/private repo on a host and push. createRepository, publishHost; RPC sourceControl.publishRepository.
- **Star repos** [niche] - sourceControl.star/starred.
- **Rate limits and quota** [infra] - shared per-credential limiter, background vs interactive reserves, retry hints. source-control-core/src/server/SourceControlRateLimit.ts, GitHubQuota.ts, GitHubRequestPolicy.ts.
- **Link previews** [niche] - resolve a host URL in chat to a title/body. SourceControlProvider.resolveLink.

## 9. Issues and issue linking

- **Issue list / detail** [common] - list with state, involvement, labels, assignee, sort, search, paging; detail with comments (paged), events, reactions, linked PRs, workflow states. IssueTracker.ts; contracts/issue.ts; RPC issues.*.
- **Create / edit / comment / set state / react** [common] - with templates and label/assignee candidates; Jira internal vs public comments. IssueTracker.create/update/comment/setState/setReaction/listTemplates/listCandidates.
- **Link issue to thread** [core] - thread.issue.link/unlink, issue-synced; "linked threads" for an issue; agent tools `link_issue`, `read_issue`, `create_issue`, `comment_on_issue`, `set_issue_state`. apps/server/src/mcp/toolkits/issues/tools.ts.
- **Standalone trackers (Linear, Jira)** [common] - connect with API token (+ Jira site), multiple accounts, probe lists teams/projects, bind a project to a team/project scope. packages/issue-tracker-linear, packages/issue-tracker-jira (adf.ts converts Atlassian Document Format), source-control-core/src/server/IssueTrackerHost.ts; RPC issueTrackers.connect/bindProject/list.
- Tracker capability matrix: GitHub, GitLab, Forgejo, Linear full; Azure (work items) no templates; TanStack no reactions/templates; Jira no reactions/templates/linked PRs, has internal comments; GitCafe read-only + search; Bitbucket/Origin none.

## 10. Secrets

- **Secret references in settings** [common] - any secret setting (provider API keys/env, cloud speech key) can be a reference like op://vault/item/field instead of a literal; read through the 1Password CLI (`op read`, batched `op inject` = one unlock), cached for the server's life, refreshed on demand. packages/secret-provider-core/src/server/SecretResolver.ts, packages/secret-provider-onepassword/src/{shared/definition.ts,server/driver.ts}, packages/secret-provider-definitions/src/registry.ts.
- **Check secret button** [niche] - reads one reference fresh, never returns the value, rebuilds providers using it. apps/server/src/secrets/SecretCheck.ts.
- **Agent secret requests** [common] - agent shows a secret card; user saves a value, fills fields, declines, or answers with a 1Password reference; values held behind one-use refs, never in transcripts. Pasted keys are moved to owner-only files. contracts/secretRequest.ts, apps/server/src/secrets/SecretRequests.ts; RPC secrets.answerRequest/storePasted.

## Most central vs niche

Central: live git status + PR badge, branch picker, worktree-per-thread, one-button commit/push/PR with AI commit messages and PR descriptions, auto-linking PRs to threads, PR list/detail/diff/review/comments, CI checks + logs, merge, GitHub credentials/app sign-in, issue linking to threads.
Niche: private PRs (TanStack only), native stacks (GitHub/GitCafe/TanStack), artifacts, push-hook approval, auto-pull default, star, merge queue, Jira internal comments, 1Password check button.
