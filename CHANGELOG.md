Changelog
=========

## [0.1.0](https://github.com/terror/mikage/releases/tag/0.1.0) - 2026-12-20

### Threads

- Run Claude Code, Codex, pi, Antigravity, Cursor, Kiro, OpenCode and other ACP
  harnesses, each thread in its own git worktree
- Start threads in a project from any branch or commit, or without a project
- Queue and steer prompts, stop and retry runs, and attach files and images
- Approve, deny and answer agent requests from the transcript
- Pick each harness's model, reasoning and mode, and sign in to harnesses from
  the app
- Title threads from their first prompt and summarize finished stretches of work
- Checkpoint runs and rewind a thread to any of them
- Fork a thread from a response into its own worktree
- Let agents delegate to and message their parent and child threads over MCP

### Review

- Review a thread's changes, whole or per turn, in the diff panel
- Commit and push with generated commit messages, and open pull requests through
  `gh`
- Run a shell in the thread's worktree from the terminal drawer

### Organize

- See working and waiting threads in the sidebar and the inbox, with desktop
  notifications
- Pin, rename, archive, snooze and delete threads, with undo
- Scope the sidebar to a project, and remove projects
- Find threads, projects and actions from the command palette, and text in a
  thread with ⌘F
- Schedule prompts with automations, each run in its own thread

### Platform

- Record everything in an event log that survives restarts and upgrades
- Drive everything from the `mikage` CLI: `run`, `thread`, `automation` and
  `config`
- Add and configure harnesses from the app, the CLI and agents, or in
  `harnesses.toml`
- Ship the desktop app as a macOS disk image and Linux binaries
