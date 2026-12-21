# Changelog

## [0.2.0](https://github.com/terror/mikage/releases/tag/0.2.0) - 2026-12-21

### Misc

- Split the desktop binary into mikage-desktop ([#10](https://github.com/terror/mikage/pull/10) by [terror](https://github.com/terror))
- Add a prior art section to the README ([#9](https://github.com/terror/mikage/pull/9) by [terror](https://github.com/terror))
- Install Zig for Linux builds ([#8](https://github.com/terror/mikage/pull/8) by [terror](https://github.com/terror))
- Merge each type's inherent impl blocks into one ([#7](https://github.com/terror/mikage/pull/7) by [terror](https://github.com/terror))
- Add a package table to the installation section ([#6](https://github.com/terror/mikage/pull/6) by [terror](https://github.com/terror))
- Run CI checks as workflow steps and drop MIKAGE_FORBIDDEN ([#5](https://github.com/terror/mikage/pull/5) by [terror](https://github.com/terror))
- Publish crates from the release workflow with trusted publishing ([2f5ce52](https://github.com/terror/mikage/commit/2f5ce52d7f88d94b5f7209ea69c34fbb4ba8b2bd) by [terror](https://github.com/terror))
- Build release archives with fat LTO again ([2dc70ec](https://github.com/terror/mikage/commit/2dc70ec82532ff12088f2a191fa794437af0c196) by [terror](https://github.com/terror))
- Pause the queue after sending in delete_thread so the sent run cannot start ([8765548](https://github.com/terror/mikage/commit/87655486854ffd1eda3db2986030509866db965f) by [terror](https://github.com/terror))
- Smoke test release binaries with --version ([e28f341](https://github.com/terror/mikage/commit/e28f341ef274fb6ce28a94446dc4546e8d0352ff) by [terror](https://github.com/terror))
- Bump actions/upload-pages-artifact from 4.0.0 to 5.0.0 ([#3](https://github.com/terror/mikage/pull/3) by [app/dependabot](https://github.com/app/dependabot))

## [0.1.0](https://github.com/terror/mikage/releases/tag/0.1.0) - 2026-12-21

### Added

- Run Claude Code, Codex, pi, Antigravity, Cursor, Kiro, OpenCode and other ACP harnesses, each thread in its own git worktree ([721c684](https://github.com/terror/mikage/commit/721c684e6941304b6c23edd27aa38a1c046e467d) by [terror](https://github.com/terror))
- Start threads in a project from any branch or commit, or without a project ([7700cbf](https://github.com/terror/mikage/commit/7700cbf01b2b372dc79cdcbc506c45ce700e8788) by [terror](https://github.com/terror))
- Queue and steer prompts, stop and retry runs, and attach files and images ([bdad3de](https://github.com/terror/mikage/commit/bdad3de741b5aeaa41b8dfa7f7626d6c1dee83a5) by [terror](https://github.com/terror))
- Approve, deny and answer agent requests from the transcript ([2e40264](https://github.com/terror/mikage/commit/2e40264f736708c14816a6a05b4d3f1b9cf5f490) by [terror](https://github.com/terror))
- Pick each harness's model, reasoning and mode ([16064fd](https://github.com/terror/mikage/commit/16064fdc95338c9ad4dbfd82e411959ebcbaf513) by [terror](https://github.com/terror))
- Sign in to harnesses from the app ([600d3dc](https://github.com/terror/mikage/commit/600d3dcb020f965d0e0ead82c008f07a681c38b6) by [terror](https://github.com/terror))
- Configure harnesses from the app, the CLI and agents, or in `harnesses.toml` ([3813427](https://github.com/terror/mikage/commit/381342771202efabd4b5cdd5883b3bbd50e42abf) by [terror](https://github.com/terror))
- Title threads from their first prompt ([b2c3efd](https://github.com/terror/mikage/commit/b2c3efd09a8381f4e1b9ed0fd52e957a94aa4326) by [terror](https://github.com/terror))
- Summarize finished stretches of work ([4b922f1](https://github.com/terror/mikage/commit/4b922f1dbf355dcc4215f9bfba71e8cedfb8edf3) by [terror](https://github.com/terror))
- Checkpoint runs and rewind a thread to any of them ([1d1a421](https://github.com/terror/mikage/commit/1d1a42170ce11bfd5cfaa4a47a4bced6095db342) by [terror](https://github.com/terror))
- Fork a thread from a response into its own worktree ([d279979](https://github.com/terror/mikage/commit/d2799799b96336db5c90a03b23e7ddb39be49aff) by [terror](https://github.com/terror))
- Let agents delegate to and message their parent and child threads over MCP ([381d9cb](https://github.com/terror/mikage/commit/381d9cb7d43d2fed891d8902fe5af276c0f145c0) by [terror](https://github.com/terror))
- Review a thread's changes, whole or per turn, in the diff panel ([587f003](https://github.com/terror/mikage/commit/587f0030259ac23ceb77a1a78770fea1578b10f4) by [terror](https://github.com/terror))
- Commit and push with generated commit messages, and open pull requests through `gh` ([42f79aa](https://github.com/terror/mikage/commit/42f79aaed3990b142fc142d094799eed734f8560) by [terror](https://github.com/terror))
- Run a shell in the thread's worktree from the terminal drawer ([0f3c298](https://github.com/terror/mikage/commit/0f3c29869b4931eade7df57e91c316649e858ec0) by [terror](https://github.com/terror))
- See working and waiting threads in the sidebar and the inbox, with desktop notifications ([ecdeca9](https://github.com/terror/mikage/commit/ecdeca9e6c465c958516a39e2d6a3f956b94a161) by [terror](https://github.com/terror))
- Pin, rename, archive, snooze and delete threads, with undo ([d54fca5](https://github.com/terror/mikage/commit/d54fca5994e9a362a8f1a0c84d4e2acd9c6549c6) by [terror](https://github.com/terror))
- Scope the sidebar to a project, and remove projects ([de973de](https://github.com/terror/mikage/commit/de973deca056712fe1e77bbe256f342be696920c) by [terror](https://github.com/terror))
- Find threads, projects and actions from the command palette ([f564b00](https://github.com/terror/mikage/commit/f564b00b29b19eee9c9927cd7634003cefc015a8) by [terror](https://github.com/terror))
- Find text in a thread with ⌘F ([b8aa369](https://github.com/terror/mikage/commit/b8aa3696c65863f84ef5425b4a25676c180d62cc) by [terror](https://github.com/terror))
- Schedule prompts with automations, each run in its own thread ([a952baf](https://github.com/terror/mikage/commit/a952bafbf5849fb2b82f394248eb0ea3e94f58f1) by [terror](https://github.com/terror))
- Record everything in an event log that survives restarts and upgrades ([3ddf7a5](https://github.com/terror/mikage/commit/3ddf7a58688c9fba8805da3a58c2aee749c2e99f) by [terror](https://github.com/terror))
- Drive everything from the `mikage` CLI: `run`, `thread`, `automation` and `config` ([85f4a6e](https://github.com/terror/mikage/commit/85f4a6eb75a8d7135285042ba8c6ec288142b0f5) by [terror](https://github.com/terror))
- Ship the desktop app as a macOS disk image and Linux binaries ([b71b075](https://github.com/terror/mikage/commit/b71b075092d82ac70d82835da0b2dadf4a35a66e) by [terror](https://github.com/terror))

### Fixed

- Fix a deadlock when diffing a worktree during a commit ([10d7fc7](https://github.com/terror/mikage/commit/10d7fc7ab2fa01ae50cb53c88c2e796e2133e553) by [terror](https://github.com/terror))
- Start the app's server with the login shell's PATH, so the app finds harnesses when launched from Finder ([c26ac91](https://github.com/terror/mikage/commit/c26ac915cb3fe91fc55c008503b34e778a969fd3) by [terror](https://github.com/terror))
- Bound each connection's queue and disconnect a client that falls behind ([24a15ad](https://github.com/terror/mikage/commit/24a15ad7a45deeb65ffc2bc2505d013c67706033) by [terror](https://github.com/terror))
- Serialize git worktree add and remove, and reuse a branch left by a failed add ([431a2f7](https://github.com/terror/mikage/commit/431a2f71fe2f08056397c85fe78094c7bd6d0420) by [terror](https://github.com/terror))
- Revoke the MCP token of a session whose start cannot be recorded ([0303cb3](https://github.com/terror/mikage/commit/0303cb3627582baf36472f565511a8661a93af9a) by [terror](https://github.com/terror))
- Write a secret only when the log accepts its change ([0fcd0e4](https://github.com/terror/mikage/commit/0fcd0e4978dce90112aa7f4f543b7236c69d6c85) by [terror](https://github.com/terror))
- Abandon a session start when its run is cancelled ([fe81eb9](https://github.com/terror/mikage/commit/fe81eb908e7061ef2646cf18a087edf370abac5d) by [terror](https://github.com/terror))
- Agree on one token when the server and CLI create it together ([4aaec2e](https://github.com/terror/mikage/commit/4aaec2e2b8bad35913ea2f87036ea159a580b2c3) by [terror](https://github.com/terror))
- Create the data directory with the token on first CLI use ([afce4f9](https://github.com/terror/mikage/commit/afce4f99a55c3511383bcd146af68754a4b88467) by [terror](https://github.com/terror))
- Resolve relative `--repository` and `--attach` against the CLI's directory ([512e95f](https://github.com/terror/mikage/commit/512e95f2b10a51d11edf810f5254342b70617147) by [terror](https://github.com/terror))
- Let Ctrl-C cancel `mikage run` at the approval prompt ([4ee9b80](https://github.com/terror/mikage/commit/4ee9b8014de8c53acf5ce6bd4fb64ac69961b6c1) by [terror](https://github.com/terror))
- Refuse empty prompts and delete the thread `mikage run` made when it cannot start ([abc8479](https://github.com/terror/mikage/commit/abc84797ef7050694a6cf9b16c5128580c2e1d3a) by [terror](https://github.com/terror))
- Refuse to open a repository with no commits ([ade3b43](https://github.com/terror/mikage/commit/ade3b435ac60193712ca3c727585cd685cc4f035) by [terror](https://github.com/terror))
- Reopen a settled thread on send ([675c178](https://github.com/terror/mikage/commit/675c1789704f3f3cbccccd52850394f0959235e8) by [terror](https://github.com/terror))
- Mark the open thread read when the app reconnects ([39a9b91](https://github.com/terror/mikage/commit/39a9b9105cd444be6590cdf4bdb50e1ffa1edbc4) by [terror](https://github.com/terror))
- Keep snoozed and archived threads out of the inbox cursor ([fe8cceb](https://github.com/terror/mikage/commit/fe8ccebcba93d1a2f48dabd877fcd6dd79378706) by [terror](https://github.com/terror))
- Show the branch picker on a detached HEAD ([89d9a14](https://github.com/terror/mikage/commit/89d9a144e9c4ea2b71d9a0768c7691f9dcd51867) by [terror](https://github.com/terror))

### Misc

- Store the event log in redb instead of SQLite ([3a30d92](https://github.com/terror/mikage/commit/3a30d927167cd3a15027fadeabc76d400a5c456f) by [terror](https://github.com/terror))
- Checkpoint, diff and inspect worktrees with gix instead of spawning git ([6ee8aad](https://github.com/terror/mikage/commit/6ee8aad0774c97ba27c858fa5e7af4fca50998cc) by [terror](https://github.com/terror))
- Emulate the terminal drawer with libghostty-vt ([f9b809a](https://github.com/terror/mikage/commit/f9b809af1b368e8f17d2bfe1e88b7dc535ecb283) by [terror](https://github.com/terror))
- Render prompts from minijinja templates ([39b0f6f](https://github.com/terror/mikage/commit/39b0f6f81691faaac4c605ad4a28db0b9afe71db) by [terror](https://github.com/terror))
- Add the release workflow, packaging and crate metadata ([efb8692](https://github.com/terror/mikage/commit/efb86922522524eb6ae91011443788ecf7df6931) by [terror](https://github.com/terror))
- Serve a live demo of the app on the site ([4e0d926](https://github.com/terror/mikage/commit/4e0d9265157adcc568aab8d60687886e4b8d8ba5) by [terror](https://github.com/terror))
- Add end-to-end tests that drive the server and CLI against a scripted agent ([e5ce29c](https://github.com/terror/mikage/commit/e5ce29c4996a81744387c8fecc52bddec2924176) by [terror](https://github.com/terror))
- Run mutation tests on the core packages in CI ([a429cab](https://github.com/terror/mikage/commit/a429cab02d89330d52bc774587a07e85d5340e3e) by [terror](https://github.com/terror))
- Bump softprops/action-gh-release from 3.0.3 to 3.0.6 ([#4](https://github.com/terror/mikage/pull/4) by [app/dependabot](https://github.com/app/dependabot))
- Bump actions/upload-artifact from 4.6.2 to 7.0.2 ([#2](https://github.com/terror/mikage/pull/2) by [app/dependabot](https://github.com/app/dependabot))
- Bump actions/deploy-pages from 4.0.5 to 5.0.1 ([#1](https://github.com/terror/mikage/pull/1) by [app/dependabot](https://github.com/app/dependabot))
