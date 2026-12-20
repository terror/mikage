Changelog
=========

## [0.1.0](https://github.com/terror/mikage/releases/tag/0.1.0) - 2026-12-20

### Added

- Run Claude Code, Codex, pi, Cursor, OpenCode and other ACP harnesses, each
  thread in its own git worktree
- Record everything in an event log that survives restarts and upgrades
- Approve, deny and answer agent requests from the transcript
- Review a thread's changes in the diff panel, then commit and push them
- Checkpoint runs and rewind a thread to any of them
- Queue and steer prompts, and attach files and images
- Run a shell in the thread's worktree from the terminal drawer
- Schedule prompts with automations
- Let agents message their parent and child threads over MCP
- Drive everything from the `mikage` CLI: `thread`, `automation` and `config`
- Find threads, projects and actions from the command palette
