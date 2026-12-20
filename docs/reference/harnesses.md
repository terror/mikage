# Feature map: harnesses (reference app, 2026-12-19)

Every agent harness the reference app can drive, how it launches each one, how
it discovers and sets models, reasoning effort and modes, how it checks health
and sign-in, and what it tells the user to install. Read from the app's bundled
server and its provider status cache on 2026-12-19, and checked against the
CLIs installed on this machine. The code wins over this snapshot.

## Shared shape

- Each harness is a driver with any number of named instances (binary path,
  launch arguments, environment, home directory, custom models, enabled flag).
  A driver declares a capability table (model switch in session, runtime mode
  switch, rollback, handoff) that the orchestrator reads.
- A periodic status probe per instance records: installed, version (with a
  compatibility verdict per version range), status (`ready`, `warning`,
  `error`, `disabled`), auth (`authenticated`, `unauthenticated`,
  `unknown`, with account label and plan), the model catalog with per-model
  option descriptors, slash commands and skills. Results are cached on disk and
  shown at startup, so the model picker lists every ready provider's models
  before its first thread.
- Model options are generic descriptors (`select` or `boolean`), such as
  reasoning effort, speed or fast mode, rendered by one picker. Runtime modes
  are `approval-required`, `auto-accept-edits`, `auto` and `full-access`,
  each driver supporting a subset; interaction mode is default or plan.

## Harnesses

| Driver | Label | Launch | Models, effort, modes | Health and auth | Install hint |
| --- | --- | --- | --- | --- | --- |
| `claudeAgent` | Claude | Agent SDK `query` over `claude -p --input-format stream-json --output-format stream-json` | Catalog from the CLI plus a bundled manifest; per model `effort` (low to max, ultrathink prompt-injected), `ultracode` and `fastMode` booleans; permission modes from runtime mode | `claude --version`, account and plan from the CLI; sign-in runs `claude auth login` | `curl -fsSL https://claude.ai/install.sh \| bash` |
| `codex` | Codex | `codex app-server` JSON-RPC, `CODEX_HOME` per instance | `model/list`; per model `reasoningEffort` (the model's supported list), `serviceTier` (Standard or Fast) and `cyberAccessProgram`; approval and sandbox from runtime mode, plan as collaboration mode | Version, ChatGPT or API-key auth with plan; sign-in `codex login` or a managed ChatGPT login | `curl -fsSL https://chatgpt.com/codex/install.sh \| CODEX_NON_INTERACTIVE=1 sh` |
| `cursor` | Grok Build | Cursor agent SDK worker (registry ids `cursor`, `grok-build`); optional `CURSOR_API_KEY` | Models from the SDK; rollback supported; interaction mode toggle | Browser sign-in or API key; sign-out supported | none |
| `opencode` | OpenCode | Its background service (`opencode serve --service`) and SDK, or a server URL and password | Models from the server (`provider/model`) | `opencode --version`; usage limits need extra access | none |
| `pi` | Pi | `pi --mode rpc` plus configured launch arguments | `get_available_models`; thinking levels; runtime modes `approval-required`, `auto-accept-edits`, `full-access` | `pi --version`, `pi auth check --provider P --json --no-refresh` | none |
| `antigravity` | Antigravity | `agy acp --gemini-dir DIR --app-data-dir antigravity-acp [--log-file F]` with `GEMINI_HOME`, `AGY_ACP_FORCE_FILE_STORAGE=1`, `AGY_CLI_DISABLE_AUTO_UPDATE=true` | ACP config options (`model`, `thought_level`, `mode`); runtime modes `approval-required`, `auto-accept-edits`, `full-access` | Versions below 1.5.1 refused; sign-in with a Google account, Enterprise, a Gemini API key or Vertex | `curl -fsSL https://antigravity.google/cli/install.sh \| bash` (binary `agy`) |
| `kiro` | Kiro (Early Access) | `kiro-cli acp --agent-engine=v3 --auth-method=cli`; optional `KIRO_API_KEY` | `kiro-cli chat --list-models --format json`; `/compact`; runtime modes `approval-required`, `full-access` | `kiro-cli --version`, `kiro-cli whoami`; `Kiro CLI is installed but not signed in. Run \`kiro-cli login\`.` | none |
| `fx` | fx | `fx acp` | One `Default` model plus signed-in providers' models; `effort` auto to max | `fx login` (Vercel AI Gateway, Google, Codex, Grok subscriptions) | none |
| `muse` | Muse Code | `muse` (its own app-server protocol) | Models from the server; reasoning effort none to ultra | `muse --version`; `muse login` | none |
| `acpRegistry` | ACP Registry | Any agent from the public ACP registry (binary, `npx` or `uvx`), installed by the app | ACP session modes and config options mapped to the generic pickers, remembered per model | ACP `authMethods`, including URL sign-in | per agent |

An older cache also lists `grok` (Grok, one `grok-build` model); the current
build has no launcher for it.

## Native protocol of each CLI on this machine

| CLI | ACP entry point | `session/new` reports |
| --- | --- | --- |
| `npx @agentclientprotocol/claude-agent-acp` 0.118 | stdio | `configOptions` `model`, `effort` (thought_level), `fast` (speed), `ultracode` (model_config), `mode`; also `modes` |
| `npx @agentclientprotocol/codex-acp` 2.16 | stdio | `configOptions` `model`, `reasoning_effort`, `fast-mode` (speed), `mode`, `collaboration_mode`; also `models` (model and effort pairs) and `modes` |
| `opencode acp` 2.6 | stdio | `configOptions` `model` (`provider/model`), `effort`, `mode` (build or plan) |
| `agy acp` 1.6 | stdio | `configOptions` `model`, `thought_level`, `mode`; also `models` and `modes` |
| `cursor-agent acp` | stdio | `auth_required` until `cursor-agent login` |
| `pi --mode rpc` 1.10 | Pi RPC, not ACP | `get_state`, `get_available_models`, `get_available_thinking_levels` |

## mikage

mikage runs every harness that speaks ACP through its one ACP adapter and Pi
through its RPC adapter (`server.harness-config`): `antigravity`,
`claude-code`, `codex`, `cursor`, `kiro`, `opencode` and `pi`. The probe
opens a throwaway ACP session (or asks Pi) for the model catalog
(`harness.probe`), so the picker lists models before a harness's first
session. Not covered: fx and Muse (no public CLI here), the ACP registry
browser (any registry agent can be added in `harnesses.toml`), per-instance
homes, install and update flows, usage limits and the version compatibility
table.
