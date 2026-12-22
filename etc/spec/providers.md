# Providers

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/providers/

A provider is a coding-agent harness (a CLI or server the app launches and talks to). A provider instance is one configured copy of a driver, with its own label, binary, home directory, environment and sign-in. Threads run on exactly one instance at a time.

## Harness catalog

- **Built-in drivers** [core]
  - Ten drivers ship. The internal kind is listed first, then the display name:
    - codex "Codex"
    - claudeAgent "Claude"
    - cursor "Grok Build"
    - fx "fx"
    - opencode "OpenCode"
    - antigravity "Antigravity"
    - kiro "Kiro"
    - pi "Pi"
    - muse "Muse Code"
    - acpRegistry "ACP Registry"
  - A legacy kind grok is shown as "Grok Build (legacy ACP)".
  - Order in lists: Codex, Claude, Grok Build, fx, OpenCode, Antigravity, Kiro, Pi, Muse Code, ACP Registry.
  - Enabled by default: Codex, Claude and ACP Registry.
  - Disabled by default: Antigravity, OpenCode, Pi, fx, Kiro, Muse Code and Grok Build.
  - fx and Kiro are not featured. They appear only under "Show more". Kiro has the badge "Early Access".
  - Driven: yes (06-add-provider-dialog.png, 07-add-provider-show-more.png, 27-welcome-add-more-agents.png)
  - Source: packages/contracts/src/model.ts, apps/server/src/provider/builtInDrivers.ts, packages/contracts/src/providerInstance.ts

- **Launch protocol per driver** [core]
  - Codex: runs `codex app-server` (JSON-RPC over stdio). Launch arguments are appended.
  - Claude: runs the Claude Agent SDK against the `claude` binary. Launch arguments are appended, e.g. `--chrome`.
  - Grok Build: runs the vendor agent SDK. It needs Node 22.13+.
  - Antigravity, Kiro, fx, Muse Code and ACP Registry agents: run over ACP on stdio.
    - ACP v2 is negotiated first, with fallback to v1.
  - OpenCode: talks to a local OpenCode HTTP server.
    - The app spawns the server when needed, or uses an external "Server URL" with an optional password.
  - Pi: runs `pi --mode rpc`. Launch arguments are appended.
    - `--provider` must be paired with `--model`.
  - Driven: no (protocol internals; nothing to see in the UI)
  - Source: packages/provider-core/src/server/ProviderAdapter.ts, docs/user/providers-acp.md, docs/user/providers-pi.md, docs/user/providers-opencode.md

- **Capability matrix** [core]
  - Each adapter declares a capabilities record:
    - sessions and threads
    - turns:
      - active steering
      - steering accepts attachments
      - steering by interrupt-and-restart
      - queued messages
      - native resume
      - native goals
    - streaming
    - tools (supports background wait)
    - approvals
    - planning
    - subagents
    - context handoff
    - checkpointing
    - identity
  - Claude and Codex support steering, rollback, fork, native resume, subagents and approvals.
  - Codex also supports several provider threads per session, and switching runtime mode inside a session.
  - The ACP base adapter reports no active steering unless the agent steers with the prompt.
  - The UI reads these flags to choose between steer, queue and restart.
  - Per-instance snapshot flags:
    - showInteractionModeToggle (plan toggle): true for Codex, Claude and OpenCode 2.x; false for Antigravity, fx, Muse and OpenCode 1.x.
    - reportsContextWindow
    - supportedRuntimeModes
    - supportsConversationRollback
    - supportsTextGeneration
    - nativeSessions (canList, canLoad, canResume, canDelete)
  - Driven: no (internal contract)
  - Source: packages/contracts/src/orchestrationV2.ts, packages/contracts/src/server.ts, packages/provider-core/src/server/ProviderAdapter.ts

- **Version compatibility gating** [core]
  - Each driver has version ranges with a status:
    - supported
    - graceful, shown as "Limited support"
    - unsupported, shown as "Unsupported version"
    - broken, shown as "Known broken version"
  - Ranges:
    - Codex: supported >=0.156.0; unsupported 0.149 to 0.156; broken <0.149; recommended >=0.159.0.
    - Claude: supported >=2.1.280; graceful 2.1.111 to 2.1.280; unsupported <2.1.111; recommended >=2.1.301.
    - Grok Build: date versions, supported >=2026.05.09.
    - OpenCode:
      - supported >=2.0.18
      - unsupported 2.0.0 to 2.0.18
      - graceful 1.14.19 to 2.0 (1.x shows "Limited support")
      - broken <1.14.19
    - Antigravity: supported >=1.5.1 <2; broken <1.5.1; recommended >=1.5.22.
    - Kiro: >=2.27.0.
    - Pi: supported >=0.84.3; broken below.
    - Muse Code: >=1.4.2.
    - fx: supported >=0.0.13; unsupported below.
  - Some models carry a minimum CLI version. The Codex GPT-6.3 Astra model needs 0.177.3. Those models are kept apart as "update required" and are not offered in pickers until the CLI is updated.
  - The status line adds "Update for full support." or "Update available".
  - The banner reads "{provider} {version} is known to be broken" or "{provider} {version} is unsupported", with "Open provider setup".
  - Driven: no (installed CLIs were all supported)
  - Source: apps/server/src/provider/model-manifest.json, packages/contracts/src/server.ts, apps/web/src/components/chat/ProviderStatusBanner.tsx

## Settings, Providers page

- **Provider list** [core]
  - Settings → Providers lists every instance as a row with:
    - an icon
    - the label
    - a version, e.g. "v0.179.0"
    - a status line, e.g. "Authenticated · ChatGPT Plus Subscription"
    - an enable switch
  - A footer says when status was last checked, e.g. "Checked 1h ago", with a refresh button.
  - Empty state: "No providers configured."
  - Selecting a row opens its instance card.
  - A policy-restricted instance shows "Limited permissions".
  - Driven: yes (01-settings-providers.png)
  - Source: apps/web/src/components/settings/ProviderSettingsPanel.tsx, apps/web/src/components/settings/providerStatus.ts

- **Status line copy** [core]
  - "Checking provider status"
  - "Waiting for the server to report installation and authentication details."
  - Disabled: "This provider is installed but disabled for new sessions in the reference app."
  - "CLI not detected on PATH."
  - "Not authenticated"
  - "Installed · Sign-in not checked" (for agents that verify credentials only on first use)
  - "Needs attention" with "The provider is installed, but the server could not fully verify it."
  - "The provider failed its startup checks."
  - "Authenticated", followed by the account label
  - "Custom API endpoint" when a base URL is set
  - "Update available: install the latest provider version."
  - The states are ready, warning, error and disabled.
  - Auth status is authenticated, unauthenticated or unknown.
  - Driven: yes (01-settings-providers.png shows the authenticated form)
  - Source: apps/web/src/components/settings/providerStatus.ts, packages/contracts/src/server.ts

- **Instance card** [core]
  - Header: icon, label, version, status line and enable switch.
  - A menu holds Reset and Remove.
    - Reset confirms with "Reset the {name} provider to its defaults?" and "It will also be turned off."
    - Remove confirms with "Remove the {name} provider instance?" and "Its saved settings, including any custom binary path, will be removed."
  - The card has these sections:
    - Setup (Environment, Runtime, Account)
    - Driver fields
    - Variables
    - Models
  - Driven: yes (02-claude-instance-card.png)
  - Source: apps/web/src/components/settings/ProviderInstanceCard.tsx, apps/web/src/components/settings/ProviderSettingsPanel.tsx

- **Setup section: Environment, Runtime, Account** [core]
  - Environment: "Device that runs this provider." It shows the host name.
  - Runtime: "Install and manage Claude." The state reads "Installed.", "Not installed." or "Extracting {name}.", and during install "Downloading X MB of Y MB.".
    - Buttons: "Install {name}", "Update {name}", "Reinstall {name}", "Install managed runtime", "Remove downloaded runtime", "Cancel installation".
    - If the server cannot install: "Automatic installation unavailable. Set a binary path or use another environment."
    - With a custom binary: "Uses the custom binary path below. Installation keeps that path."
  - Account: "Signed in as {email}".
    - A "Sign-in method" combobox defaults to "Provider default".
    - Buttons: "Change account" and "Sign out".
    - Sign out confirms with "Sign out of {provider} on {env}? This stops running threads that share this sign-in. Thread history is kept."
  - Driven: yes (03-claude-setup-runtime.png)
  - Source: apps/web/src/components/settings/ProviderSetupSection.tsx, apps/web/src/components/settings/ProviderAuthenticationSection.tsx

- **Driver fields: Codex** [core]
  - Binary path: "Path to the Codex binary used by this instance." Placeholder `codex`.
  - CODEX_HOME path: "Custom Codex home and config directory." Placeholder `~/.codex`.
  - Shadow home path: "Account-specific Codex home. Keeps auth.json separate while sharing state from CODEX_HOME." Placeholder `~/.codex-<cli>/personal`.
  - Launch arguments: "Additional CLI arguments passed to codex app-server on session start."
  - A hidden setupMode is either managed (the app downloads Codex, "Managed by the reference app · v…") or existing ("Using your installed Codex · v…").
  - Driven: yes (01-settings-providers.png)
  - Source: apps/web/src/components/settings/ProviderSettingsForm.tsx, apps/web/src/components/settings/CodexSetupSection.tsx

- **Driver fields: Claude** [core]
  - Binary path: placeholder `claude`.
  - CLAUDE_CONFIG_DIR path: "Custom Claude home and config directory. Keeps .claude.json and .claude separate." Placeholder `~/.claude`.
  - Auto-compact after:
    - Description: "Compact after 100,000 to 1,000,000 tokens. Leave empty to use Claude's default."
    - Placeholder "e.g. 300000".
    - Valid values are empty, or 100000 to 1000000.
  - Compact idle threads:
    - Options: Use default, When you return, Before the cache expires (beta), Never.
    - Description: "When to compact an idle thread over 200,000 tokens: after you return, just before its prompt cache expires, or never. Overrides the default in Providers > Advanced."
  - Launch arguments: "Additional CLI arguments passed on session start." Placeholder "e.g. --chrome".
  - Driven: yes (11-add-provider-config.png, 14-advanced-compact-idle.png)
  - Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/ProviderInstanceCard.tsx

- **Driver fields: Antigravity** [common]
  - Sign-in method: Google account (default), Gemini Enterprise, Gemini API key, or Agent Platform (Vertex AI).
    - Description: "Google account and Gemini Enterprise use your existing plan. Gemini API key and Agent Platform charge per use to your key or Google Cloud project."
  - API key: "Gemini or Vertex AI express key. Stored separately on the host." Placeholder "Optional". Shown only for API key and Agent Platform.
  - GCP project: "Required for Gemini Enterprise. Agent Platform uses it when no API key is set." Placeholder `my-project-id`.
  - GCP location: "Region for Gemini Enterprise or Agent Platform." Placeholder `us-central1`.
  - Binary path: "Custom ACP executable. Leave empty to select automatically." Placeholder "Automatic".
  - Driven: no (Antigravity not set up; fields read from code)
  - Source: apps/web/src/components/settings/ProviderSettingsForm.tsx, docs/user/providers-antigravity.md

- **Driver fields: OpenCode, Pi, fx, Kiro, Muse Code, Grok Build** [common]
  - OpenCode:
    - Binary path "Path to the OpenCode binary." (`opencode`).
    - Server URL "Leave blank to let the reference app spawn the server when needed." (`http://127.0.0.1:4096`).
    - Server password "Stored separately on the host." (Optional).
  - Pi:
    - Binary path "Path to the Pi coding agent binary." (`pi`).
    - Launch arguments "Additional CLI arguments passed to pi --mode rpc on session start."
  - fx: Binary path "Path to the fx binary. All fx instances on this machine share its fx login."
  - Kiro:
    - Binary path "Path to the Kiro CLI binary." (`kiro-cli`).
    - Environment field KIRO_API_KEY, labelled "Kiro API key": "Optional. Signs in without `kiro-cli login` (Kiro Pro and above)."
  - Muse Code: Binary path "Path to the Muse Code binary on this environment. Sign in with muse login on that host."
  - Grok Build:
    - No visible fields.
    - Environment field CURSOR_API_KEY, labelled "Grok Build API key": "Optional. Overrides browser sign-in for this provider." Placeholder "Paste API key".
    - When it is set, the account row reads "Grok Build account" and "Using CURSOR_API_KEY. Remove it from this provider's environment to use browser sign-in."
  - Driven: no (these drivers are off; copy read from code)
  - Source: packages/provider-opencode/src/settings.ts, packages/provider-pi/src/settings.ts, packages/provider-kiro/src/settings.ts, packages/provider-cursor/src/settings.ts

- **Driver fields: ACP Registry and local ACP** [common]
  - ACP source: ACP Registry or Local command.
  - Registry:
    - Registry agent ID: "Agent identifier from the official ACP Registry, for example 'devin'."
    - Executable override: "Executable on this environment. For registry agents, this overrides the distribution executable while keeping its arguments and environment." Placeholder "Registry default".
    - Authentication method: "Optional ACP authentication method ID. By default, the first agent-managed method is selected." Placeholder "auto".
    - The distribution is chosen automatically: binary, npx or uvx.
  - Local command:
    - Executable "Executable name or path on this environment." ("e.g. dsh").
    - Arguments "One literal argument per row, in launch order." with "Add argument".
  - Registry agents install under `<home>/tools/<agent-id>/<version>/` and are checked with SHA-256.
  - Driven: yes (09-add-provider-local-acp.png)
  - Source: packages/provider-acp-registry/src/settings.ts, docs/user/providers-acp.md

- **Per-instance environment variables** [core]
  - Variables: "API keys, base URLs, and other per-instance CLI settings." Rows of name and value, with "Add variable".
  - A variable can be marked sensitive or point to a stored secret. Sensitive values are write-only.
  - Name rules: `^[a-zA-Z_][a-zA-Z0-9_]*$`, at most 128 characters.
  - Example recipe in docs (OpenRouter on Claude): ANTHROPIC_BASE_URL, ANTHROPIC_AUTH_TOKEN, and ANTHROPIC_API_KEY set to empty.
  - Driven: yes (04-claude-environment-models.png)
  - Source: packages/contracts/src/providerInstance.ts, apps/web/src/components/settings/ProviderInstanceCard.tsx, docs/user/providers-claude.md

- **Advanced provider settings** [common]
  - "Automatically update provider CLIs": "Install newer provider CLIs when no agent is working. Needs provider update checks; pinned or manually installed CLIs are left alone." Default off.
  - Provider update checks are on by default.
  - "Health check interval": "Refresh provider status, versions, and models in the background. Set to 0 to disable." Default 300 seconds.
  - The default for idle compaction is "When you return".
  - Driven: yes (05-usage-providers-text-generators-advanced.png)
  - Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/ProviderSettingsPanel.tsx

- **Provider updates** [common]
  - When newer CLIs exist, a notice offers "Update all".
  - On success: "Provider updated" and "New sessions will use the updated provider(s)."
  - On failure: "Provider update failed".
  - "Dismiss until provider status changes" hides it.
  - Auto-update waits until no agent is working.
  - Update states: idle, queued, running, succeeded, failed, unchanged. The output is capped at 10,000 characters.
  - Driven: no (no update was pending)
  - Source: apps/server/src/provider/ProviderAutoUpdate.ts, apps/web/src/components/ProviderUpdateLaunchNotification.logic.ts, packages/contracts/src/server.ts

## Add provider wizard

- **Add provider dialog** [core]
  - Opened from "+ Add provider" in Settings or the model picker rail.
  - Title: "Add provider". Subtitle: "Add an account or configure a provider on {computer}."
  - Steps: 1 Provider, 2 Identity, 3 Config. For drivers with in-app sign-in, step 3 is "Sign in".
  - Featured tiles: Codex, Claude, Grok Build, OpenCode, Antigravity, Muse Code, Pi.
  - Footer: Cancel, "Configure manually", and a primary action such as "Sign in to Codex".
  - On Codex: "We do not recommend managing multiple Codex accounts in the reference app. More info", plus the link "Connect a ChatGPT account instead".
  - Driven: yes (06-add-provider-dialog.png)
  - Source: apps/web/src/components/settings/AddProviderInstanceDialog.tsx

- **Show more and ACP Registry browser** [common]
  - "Show more" reveals fx and Kiro ("Early Access").
  - Below that: "Or choose from ACP Registry", a search box "Search agents…", "Enter manually", and "Local ACP command".
  - The registry list shows each agent with an About link and an Add button.
    - Seen: Amp, Auggie CLI, Autohand Code, Bob, Cline, Codebuddy Code, Cortex Code, Corust Agent, crow-cli, DeepAgents, Devin, DimCode, Dirac, Factory Droid, fast-agent, Gemini CLI, GitHub Copilot, GitLab Duo, GLM Agent, goose, Harn, Junie, Kilo, Kimchi, Kimi Code, Kiro CLI, MiniMax Code, Mistral Vibe, Muse Code, Nova, Poolside, Qoder CLI, Qwen Code, and more.
  - Driven: yes (07-add-provider-show-more.png, 08-add-provider-acp-registry.png)
  - Source: apps/web/src/components/settings/AddProviderInstanceDialog.tsx

- **Local ACP command** [niche]
  - Title "Local ACP command". Subtitle "Run an installed ACP executable on {computer}."
  - Fields: "Search registry", ACP source = Local command, Executable, Arguments with "Add argument", Variables with "Add variable".
  - Action: Next.
  - Driven: yes (09-add-provider-local-acp.png)
  - Source: apps/web/src/components/settings/AddProviderInstanceDialog.tsx

- **Identity step** [core]
  - Label: "Shown in the provider list."
  - Instance ID: "Letters, digits, '-', or '_'."
    - It defaults to `{driver}_2` for a second instance, e.g. `claudeAgent_2`.
    - It must match `^[a-zA-Z][a-zA-Z0-9_-]*$` and be at most 64 characters.
    - The first instance's ID equals the driver kind.
  - Accent color: "Optional marker shown in the picker."
  - Actions: Back, Next.
  - Driven: yes (10-add-provider-identity.png)
  - Source: apps/web/src/components/settings/AddProviderInstanceDialog.tsx, packages/contracts/src/providerInstance.ts

- **Config step** [core]
  - Shows the driver fields for the new instance. The action is "Add instance".
  - Nothing is saved until "Add instance".
  - Driven: yes (11-add-provider-config.png)
  - Source: apps/web/src/components/settings/AddProviderInstanceDialog.tsx

- **Add ChatGPT account (extra Codex instance)** [common]
  - Dialog "Add ChatGPT account": "Each account has its own Codex instance and sign-in. Choose the other account on the sign-in page."
  - Label placeholder "e.g. Personal or Work". "Finish later" leaves the instance signed out.
  - Each account gets a shadow home, so auth.json is separate while state is shared from CODEX_HOME.
  - A thread can switch mid-way only between instances that share the same CODEX_HOME (or, for Claude, the same CLAUDE_CONFIG_DIR).
  - Driven: no (would start a real sign-in)
  - Source: apps/web/src/components/settings/AddCodexAccountDialog.tsx, docs/user/providers-codex.md

## Onboarding

- **Welcome agent setup** [core]
  - The Welcome page heading reads "You're set. {n} agents ready." once agents are ready.
  - The Agents section lists Claude, Codex and Antigravity. Each row has:
    - the account label, e.g. "Claude Ultra Subscription"
    - a state: "Ready", "Not set up", "Checking…", "Installed · up next", "Up next" or "Update"
    - an action: "Set up" or "Details"
  - "Add more agents" expands a grid of fx, Grok Build, Kiro, Muse Code, OpenCode and Pi, each with "Turn on", plus "More agents in the ACP Registry" with "Browse".
  - Set up runs these steps: turn on, install, sign in, done. It shows "Step {n} of {total}" and "Cancel setup: {agent}".
  - Install:
    - "Installs with the official installer."
    - "Starting the official installer…"
    - "Installing · X of Y MB"
    - "Show command" / "Hide command"
    - Retry
  - When the server cannot install: "This server cannot install it for you. Install it in a terminal here." with "Open terminal".
  - Welcome never offers the managed ChatGPT sign-in. Settings has it.
  - Driven: yes (26-welcome-agents.png, 27-welcome-add-more-agents.png)
  - Source: apps/web/src/components/onboarding/WelcomeAgentSetup.tsx, apps/web/src/onboarding/welcomeSetup.logic.ts

## Authentication

- **In-app browser sign-in** [core]
  - States:
    - "Starting sign-in…"
    - "Getting the sign-in page ready…"
    - "Sign in at {host}"
    - "This opens {host} in a new tab. Sign in with your account, then come back here."
    - "{host} opened" with "Open again"
    - "Finish signing in at {host}. This page updates when you are done."
    - "Checking your sign-in…"
    - "Checking credentials and loading models…"
  - Failures: "Could not sign in. Try again." and "Could not open the sign-in page. Copy the link and open it in your browser." with "Copy link".
  - Settings also offers "Open browser", "Copy sign-in link", "Cancel sign-in" and "Retry sign-in".
  - Driven: no (would sign out the real accounts)
  - Source: apps/web/src/components/onboarding/WelcomeAgentSetup.tsx, apps/web/src/components/settings/ProviderAuthenticationSection.tsx, apps/server/src/provider/ProviderAuthService.ts

- **Device code sign-in (Codex)** [core]
  - Shows "Your code" with "Copy code", then "Enter it at {host}".
  - Then: "Finish at {host}. This page updates when you are done."
  - Hint: "First time? Turn on device code sign-in in ChatGPT security settings."
  - Settings shows "Enter code {code} in your browser."
  - Driven: no (would start a real sign-in)
  - Source: apps/web/src/components/onboarding/WelcomeAgentSetup.tsx, docs/user/providers-codex.md

- **Paste-back code sign-in (Claude, Antigravity, remote hosts)** [common]
  - "Paste the code": "{host} shows a code when you finish. Paste it here."
  - Field "Code from {host}", then Finish.
  - For a localhost redirect that fails: "If the final localhost page does not load, paste its full URL here."
  - Claude methods: "Claude subscription" or "Anthropic Console".
  - Driven: no (would start a real sign-in)
  - Source: apps/web/src/components/onboarding/WelcomeAgentSetup.tsx, docs/user/providers-claude.md

- **Terminal sign-in fallback** [common]
  - "Other ways to sign in" and "Use a terminal" open an embedded terminal: "Sign in from a terminal here. This page updates when you are done."
  - Settings shows "Loading sign-in terminal…" and "Complete sign-in in the terminal below."
  - Docs call this "Do it in a terminal instead".
  - If the agent advertises nothing: "No in-app sign-in advertised. Follow the provider's docs to finish setup." with "Open docs".
  - While methods load: "Discovering sign-in methods…".
  - Driven: no (would start a real sign-in)
  - Source: apps/web/src/components/settings/ProviderAuthenticationSection.tsx, apps/web/src/onboarding/welcomeSetup.logic.ts

- **Managed ChatGPT connection (Codex)** [common]
  - "Connect a ChatGPT account instead": "the reference app downloads and manages Codex for you."
  - Actions:
    - "Continue with ChatGPT"
    - "Use a different account"
    - "Use existing CLI" (switch back to the installed CLI)
    - "Update Codex"
    - "Disconnect"
    - "Reconnect account"
  - Help text: "If sign-in doesn't return to the reference app, paste the URL from the final localhost page." and "Having trouble signing in?"
  - On this connection there are no 5-hour or weekly limit windows, and no Fast or Ultrafast speeds.
  - Driven: no (would replace the real CLI sign-in)
  - Source: apps/web/src/components/settings/CodexSetupSection.tsx, docs/user/providers-codex.md

- **API key sign-in** [common]
  - Codex accepts an OpenAI API key ("OpenAI API Key"). Other Codex account labels are "Amazon Bedrock" and "Google Cloud Vertex AI".
  - Claude accepts Anthropic Console or ANTHROPIC_API_KEY.
  - Grok Build uses CURSOR_API_KEY.
  - Kiro uses KIRO_API_KEY.
  - Antigravity uses a Gemini or Vertex key.
  - ACP agents that advertise an env-var method take a key through Variables.
  - Driven: no (no keys available)
  - Source: apps/server/src/provider/CodexProvider.ts, docs/user/providers-acp.md

- **Banner for a missing or signed-out provider** [core]
  - In a thread or composer whose provider is not ready:
    - Not installed: "{provider} is not set up on {computer}", "Install it and sign in. It takes about a minute.", "Set up {provider}".
    - Signed out: "{provider} is not signed in on {computer}", "Sign in to use it here."
    - "{provider} is unauthenticated" with "Sign in via the CLI to authenticate again."
    - "No models are available for this provider."
    - "Open provider setup to sign in with Google." (Antigravity)
  - Actions: "Open provider setup" and "Refresh".
  - Driven: no (both installed providers were ready)
  - Source: apps/web/src/components/chat/ProviderStatusBanner.tsx

## Models

- **Default models** [core]
  - New-thread defaults by driver:
    - Codex gpt-6.3-astra
    - Claude claude-opus-5-5
    - Grok Build auto
    - OpenCode openai/gpt-5
    - Antigravity antigravity-default (manifest chat default gemini-3.8-flash-high)
    - fx, Kiro, Muse Code, Pi and ACP agents: "default"
  - Codex fallback order when the default is missing: gpt-6.3-astra, gpt-6-astra, gpt-5.6-sol, gpt-5.6-terra.
  - Driven: yes (18-new-thread-composer.png shows "6.3 Astra Low")
  - Source: packages/contracts/src/model.ts, apps/server/src/provider/model-manifest.json

- **Model catalogs** [core]
  - Codex current: GPT-6.3 Astra, GPT-6.2 Sol, GPT-6.1 Terra, GPT-6 Luna.
  - Codex legacy: 6.2 Astra, 6.1 Sol, 6 Astra, 6 Sol, 5.6 Sol, 5.6 Terra, 5.6 Luna, 5.5, 5.4 Mini, 5.3 Codex Spark.
  - Claude current: Opus 5.5, Sonnet 5.5, Fable 5.2, Haiku 5.5.
  - Claude legacy: Fable 5.1, Fable 5, Opus 5, Opus 4.8, 4.7, 4.6, 4.5, Sonnet 5, Sonnet 4.6, Haiku 4.5.
  - Antigravity current: Gemini 4 Carbon, Gemini 4 Argon, Gemini 3.8 Flash (plain, High, Medium, Low).
  - Antigravity legacy: 3.7 and 3.6 Flash, Gemini 3.1 Pro (High) and (Low).
  - Other drivers report models at runtime from the CLI or server.
    - fx groups them under backend headings (sub-providers). A signed-out backend shows its reason.
  - Aliases resolve short names, e.g. "5.4" to gpt-5.4, "composer" to composer-2.5, "opus-4.6" to claude-opus-4-6.
  - Models may carry a "New" badge.
  - Driven: yes (19-model-picker.png, 20-model-picker-claude.png, 24-model-picker-show-more.png)
  - Source: apps/server/src/provider/model-manifest.json, packages/contracts/src/model.ts

- **Models section in the instance card** [core]
  - Note: "Model preferences and custom models are saved on the selected environment and shared across connected devices."
  - Controls: "Filter models", "Disable all", a count such as "14 models", and "Add custom model".
  - Each row has a favorite star, the name, the slug, capability tags such as "Fast mode", up and down reorder arrows, and a show-in-picker switch.
  - Groups: "Favorites", "All", "Hidden from picker". "Custom models are always shown in the picker".
  - Empty: "No models reported for this provider yet."
  - Driven: yes (04-claude-environment-models.png)
  - Source: apps/web/src/components/settings/ProviderModelsSection.tsx, packages/contracts/src/settings.ts

- **Custom models** [common]
  - "Add custom model" takes a "Model ID".
  - Errors:
    - "Enter a model slug."
    - "That model is already built in."
    - "That custom model is already saved."
  - "Edit name and options" opens the editor:
    - "Options shown in the composer"
    - "Copy from…" (copy another model's options)
    - Each option is a Toggle or Choices
    - Empty: "No custom options. The composer uses the provider's default options."
  - "Remove custom model" deletes it.
  - For OpenCode the editor offers agent choices (e.g. "Plan").
  - Driven: no (did not add a model)
  - Source: apps/web/src/components/settings/CustomModelEditor.tsx, apps/web/src/components/settings/customModelEditor.logic.ts

## Composer model picker

- **Model picker** [core]
  - The composer chip shows short name and effort, e.g. "6.3 Astra Low" or "Haiku 5.5 Low". Clicking it or pressing `mod+shift+m` opens the picker.
  - Layout:
    - The left rail has Favorites (star), one icon per enabled instance, and "+ Add provider".
    - The middle has "Search models..." and the current models, with "Show more" for legacy models and "Show less" to collapse.
    - The right panel shows the options for the highlighted model, headed with its short name.
    - The footer has the speed control and the permissions menu.
  - Empty states:
    - Favorites: "No favorites yet".
    - Search: "No models found".
    - Pending project scan: "Searching project models...".
  - `mod+shift+up` and `mod+shift+down` switch providers in the rail. Up and Down move. Right enters the options panel. Left or Shift+Tab goes back. Enter selects.
  - Disabled state: "Model picker is disabled".
  - Driven: yes (19-model-picker.png, 20-model-picker-claude.png, 24-model-picker-show-more.png, 25-model-picker-favorites-empty.png, 29-scratch-draft-haiku.png)
  - Source: apps/web/src/components/chat/ModelPickerContent.tsx, apps/web/src/components/chat/TraitsPicker.tsx, docs/user/keybindings.md

- **Provider lock inside a thread** [core]
  - Once a thread has run, the picker still lists other providers. Picking one that cannot take the thread over shows "{provider} is unavailable in this thread. Start a new thread to switch providers."
  - Switching is allowed between instances in the same continuation group, i.e. instances that share a home or config directory.
  - Other switches go through a portable handoff (see Session lifecycle).
  - Driven: yes (33-in-thread-picker-codex.png shows Codex listed in a Claude thread)
  - Source: apps/web/src/components/chat/ModelPickerContent.tsx, apps/server/src/orchestration-v2/ProviderSwitchService.ts, packages/contracts/src/server.ts

- **Reasoning effort** [core]
  - Claude "Reasoning":
    - Low, Medium, High, Extra High, Max.
    - Ultracode is a separate footer toggle: "xhigh effort plus multi-agent workflow orchestration".
    - Ultrathink is a prompt keyword.
    - The default is marked "Default". It is Medium on Opus 5.5, Fable 5.2, Fable 5 and Haiku 5.5, High on most others, and Extra High on Opus 4.7.
    - Haiku 4.5 has only a "Thinking" toggle.
  - Codex "Reasoning": None, Minimal, Low, Medium, High, Extra High, Max, Ultra, Persistent, as the model allows. The GPT-6 Astra family defaults to Medium.
  - fx defaults to Medium.
  - Keys: `mod+shift+e` opens effort. `ctrl+shift+,` lowers it and `ctrl+shift+.` raises it.
  - The effort choice persists per draft and becomes the remembered default.
  - Driven: yes (19-model-picker.png, 22-model-picker-claude-options.png)
  - Source: packages/contracts/src/model.ts, apps/server/src/provider/CodexProvider.ts, apps/web/src/components/chat/TraitsPicker.tsx

- **Speed, service tier and Fast mode** [common]
  - The footer has a segmented control: Standard and Fast, and Ultrafast where offered ("Even faster, more expensive").
  - Claude "Fast Mode" is on Fable 5.2, Opus 5.5, Opus 5, Opus 4.8, 4.7, 4.6 and 4.5.
  - The composer chip shows "Fast mode on" or "Ultrafast mode on".
  - Pi maps service tiers to the same control.
  - Driven: yes (19-model-picker.png, 22-model-picker-claude-options.png)
  - Source: apps/web/src/components/chat/TraitsSpeed.tsx, packages/contracts/src/model.ts

- **Other model options** [niche]
  - Codex "Cyber Access": Standard, Daybreak Blue, Daybreak Red. It is a submenu in the options panel.
  - Claude "Context window": 200k or 1m. Shown on Opus 4.6 (default 1m) and Sonnet 4.6 (default 200k).
  - Agent selector on Kiro and OpenCode. The OpenCode plan agent is hidden unless plan is in use.
  - Options are descriptors (boolean or select) sent by the server per model, so new options need no client change.
  - Driven: yes (19-model-picker.png shows Cyber Access)
  - Source: packages/contracts/src/model.ts, apps/web/src/components/chat/composerProviderState.tsx

- **Permissions (runtime mode) menu** [core]
  - The footer menu "Permissions" has four modes:
    - Supervised: "Ask before commands and file changes."
    - Auto-accept edits: "Auto-approve edits, ask before other actions."
    - Auto: "Supported providers approve routine actions; others still ask."
    - Full access: "Allow commands and edits without prompts."
  - Default for new threads: Full access. `mod+shift+a` opens it.
  - Providers declare the modes they support:
    - Kiro: Supervised and Full access.
    - Muse Code: no Auto-accept edits.
    - fx: no Auto-accept edits; Full access needs 0.0.14+.
    - Pi: no Auto.
    - OpenCode: Auto behaves as Supervised.
  - A mode blocked by managed, user or project settings stays visible, is marked unavailable, and shows the reason.
  - Driven: yes (23-permissions-menu.png)
  - Source: packages/contracts/src/providerPolicy.ts, packages/contracts/src/server.ts, docs/user/permission-modes.md

- **Plan (interaction) mode** [common]
  - Interaction modes: default and plan. The toggle appears only for providers that set showInteractionModeToggle (Codex, Claude, OpenCode 2.x).
  - A plan reply renders as a "Proposed plan" card, with:
    - "Copy to clipboard"
    - "Download as markdown"
    - "Save to workspace" ("Save plan to workspace", "Enter a path relative to {root}.")
    - "Expand plan" / "Collapse plan"
  - Driven: no (no plan turn run)
  - Source: apps/web/src/components/chat/ProposedPlanCard.tsx, packages/contracts/src/orchestrationV2.ts

- **Multi-model send** [niche]
  - "Choose models" sends one prompt to several models at once. Each gets its own thread.
  - Driven: no (not exercised)
  - Source: apps/web/src/components/chat/useMultipleModelSend.ts

- **@model mentions and /model** [niche]
  - `/model` switches the response model for the thread ("Switch response model for this thread").
  - `@model` mentions inside a message pick a model.
  - Driven: no (not exercised)
  - Source: apps/web/src/components/chat/useComposerMenuItems.ts, apps/web/src/components/chat/composerModelMentions.ts

## Defaults

- **Default and fallback model for new threads** [core]
  - Settings → Threads:
    - "Model": "Default model for new threads, selected automatically. Projects can override it." Default "6.3 Astra, Low · Standard".
    - "Fallback model": "Used for new threads when the default model's provider is out of usage." Default None.
    - "Permissions": "Default permissions for new threads. Projects can override them." Default Full access.
  - The last model and options used in a composer are remembered as the next draft's default.
  - Driven: yes (15-settings-threads.png)
  - Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/ProjectDefaultsSettings.tsx

- **Text generation model** [common]
  - "Text generation model": "For thread titles and other generated text. Source control has its own setting. Text generators from Providers also appear here."
  - Default: Codex gpt-6-luna with low effort, shown "6 Luna, Low · Standard".
  - Per-driver text defaults:
    - Claude claude-haiku-5-5
    - Grok Build composer-2.5
    - OpenCode opencode/big-pickle
    - fx has no text generation
  - Models can opt out of text generation.
  - Driven: yes (16-settings-threads-usage-limits-textgen.png)
  - Source: packages/contracts/src/settings.ts, docs/user/text-generation.md

- **Text generators (direct model APIs)** [common]
  - Settings → Providers → Text generators. Empty state: "No text generators yet" with "Add a model API to write thread titles, commit messages, and other short text without starting a coding agent."
  - "Add a text generator":
    - Text: "Writes thread titles, commit messages, and other short text without starting a coding agent. Your API key is stored on this environment."
    - Steps: Connect, then Use it.
    - Services: OpenAI, OpenRouter, Anthropic, Custom.
    - Fields: API key, "Name (optional)".
  - "Use it" options:
    - "Thread titles and other generated text"
    - "Commit messages, pull requests, and branch names"
    - "Voice transcript cleanup"
  - "Test" replies "{model} answered. It works."
  - Driven: yes (05-usage-providers-text-generators-advanced.png, 12-add-text-generator.png)
  - Source: apps/web/src/components/settings/TextGeneratorsSettings.tsx, docs/user/text-generation.md

- **Prompt suggestions** [niche]
  - "Suggest next prompt" is on by default.
  - Each suggestion uses one cached request against the plan's usage. Predictions never run tools.
  - Driven: yes (16-settings-threads-usage-limits-textgen.png)
  - Source: packages/contracts/src/settings.ts, docs/user/composer.md

## Session lifecycle

- **Session start and status** [core]
  - A provider session starts on the first send. Session status is starting, ready, running, waiting, stopped or error.
  - Provider thread status is not_loaded, idle, active, archived, closed or error.
  - The sidebar row shows "Working {n}s" and the provider icon while running.
  - The thread title is generated after the first message (e.g. "Pong reply").
  - Driven: yes (30-turn-starting.png, 31-turn-running.png, 32-turn-completed.png)
  - Source: packages/contracts/src/orchestrationV2.ts, apps/web/src/components/Sidebar.logic.ts

- **Native resume** [core]
  - When a provider supports native resume (Claude, Codex, OpenCode, Pi, ACP agents that can load sessions), the next turn after an idle period or restart resumes the provider's own session id.
  - Otherwise the app sends a portable handoff.
  - Driven: no (needs a restart)
  - Source: packages/contracts/src/orchestrationV2.ts, apps/server/src/orchestration-v2/RestartContinuation.ts

- **Fresh session (/clear)** [common]
  - `/clear`: "Start a fresh session; earlier messages stay visible". It adds a "New session" divider.
  - A banner warns: "Your next message starts a fresh session" and "The agent won't see earlier messages in this thread." with "Keep the current session".
  - Command palette "Restart agent session" restarts the provider so new skills, plugins or MCP config load.
  - Driven: no (not exercised)
  - Source: apps/web/src/components/chat/ComposerFreshSession.tsx, apps/web/src/components/chat/useComposerMenuItems.ts, docs/user/composer.md

- **Provider switch with portable handoff** [core]
  - Moving a thread to an incompatible provider sends a context handoff to the new session. Strategies:
    - delta since the target last saw the thread
    - fork delta summary
    - full thread summary
    - checkpoint summary
    - manual context
  - The handoff cap defaults to 16,000 tokens (range 1,024 to 64,000, env `<CLI>_CONTEXT_HANDOFF_TOKEN_CAP`).
  - Imported history is capped at 64,000 bytes.
  - Without a reported window the app assumes 128,000 tokens and reserves at least 16,000 tokens or 25%.
  - Token estimates:
    - 1 token per UTF-8 byte
    - 8,192 per image
    - 4,096 per other attachment
  - The timeline shows "Context handoff pending", then "Context handoff".
  - Driven: no (no cross-provider turn sent)
  - Source: apps/server/src/orchestration-v2/ContextHandoffService.ts, apps/server/src/orchestration-v2/ProviderSwitchService.ts, docs/user/portable-handoffs.md

- **Fork** [common]
  - `/fork` ("Fork from the last response") opens a new thread with the conversation through the last completed reply.
  - The message row also has a fork icon.
  - Fork style per driver:
    - Native fork: Claude, Codex and Kiro.
    - Portable handoff: Grok Build.
    - Copied context: Muse Code.
  - Driven: no (fork icon visible in 35-steer-sent.png but not clicked)
  - Source: apps/web/src/components/chat/useComposerMenuItems.ts, docs/user/thread-migration.md

- **Native session import** [niche]
  - For ACP agents that can list sessions:
    - "Native sessions": "Resume agent-owned conversations as threads."
    - Actions: "List sessions" and "Import".
  - "Agent providers": "Configure non-secret routing. Headers are write-only."
  - Pi also lists native sessions.
  - Driven: no (no ACP agent configured)
  - Source: apps/web/src/components/settings/AcpSessionManagementSection.tsx, docs/user/providers-acp.md

- **Rollback and checkpoints** [common]
  - Codex and Claude roll back the provider conversation with the checkpoint.
  - ACP agents start a fresh session on rollback.
  - Muse Code has no rewind.
  - Driven: no (no rollback performed)
  - Source: packages/contracts/src/server.ts, docs/user/providers-acp.md

## Turn lifecycle

- **Send and stream** [core]
  - Enter sends. The send button becomes a red stop button while running.
  - The timeline shows "Working for {n}s", reasoning lines (e.g. "Thinking", or the streamed summary) and streamed assistant text.
  - Completed replies show copy, fork and rewind icons and the time.
  - Driven: yes (30-turn-starting.png, 31-turn-running.png, 32-turn-completed.png)
  - Source: apps/web/src/components/chat/useComposerSend.ts, packages/contracts/src/orchestrationV2.ts

- **Steer while running** [core]
  - With follow-up behavior "Steer" (the default), a message typed during a turn goes into that turn.
    - The send icon turns into a curved arrow.
    - The message shows a "Steer" tag above it.
    - The agent's reply continues from it.
  - Providers that cannot steer actively restart the turn with the new message ("steering by interrupt-restart"), e.g. fx and Kiro with images.
  - Claude moves a shell or subagent that has run longer than 3 s to the background when steered.
  - OpenCode 2.x moves blocking shells to the background.
  - Slash commands wait for the turn to end; goal commands are the exception.
  - Driven: yes (34-steer-draft-while-running.png, 35-steer-sent.png)
  - Source: apps/web/src/components/chat/useComposerSend.ts, packages/contracts/src/orchestrationV2.ts, docs/user/composer.md

- **Queue while running** [core]
  - With "Queue", or with `mod+Enter` (the opposite action), the message is held on the server for the next turn. If the send shortcut already uses `mod+Enter`, add Shift.
  - It shows as a dashed bubble with edit and remove icons.
  - Actions and tooltips:
    - "Send now" (with "Send into the current turn", "Start a turn with this message", "Skip compaction and send this message", "Move this command to the front of the queue")
    - "Edit in the composer" (`Alt+Up`)
    - "Remove from queue"
    - Status text "Queued message {n} of {total}, not sent"
  - `Ctrl+Enter` or `mod+Shift+Enter` sends the oldest queued message now.
  - Error: "Could not send queued message".
  - Follow-up behavior is a per-client setting (Settings → Chat), default Steer.
  - Driven: yes (36-queued-message.png)
  - Source: apps/web/src/components/chat/QueuedRunsControl.tsx, docs/user/composer.md

- **Stop and resume** [core]
  - The stop button ("Stop generation", or Escape) interrupts the run. The timeline shows "Run interrupted Stopped by user" and an "interrupted" tag on the partial reply.
  - Queued messages pause in order. The empty composer's send button becomes "Resume thread" (a play icon).
    - Resume continues natively when the provider supports it, without a new prompt.
    - Otherwise it sends the next queued message.
  - Error: "Could not resume thread."
  - Run statuses: preparing, queued, starting, running, waiting, completed, interrupted, failed, cancelled, rolled_back.
  - Driven: yes (37-turn-stopped.png)
  - Source: apps/web/src/components/chat/useComposerResume.ts, packages/contracts/src/orchestrationV2.ts

- **Force stop** [common]
  - If the agent ignores Stop, a banner shows "Agent not responding to Stop" and "It may be short on memory. Force stop kills its processes.", with "Force stop".
  - The interrupt request records when it became unresponsive.
  - Driven: no (agent stopped normally)
  - Source: apps/web/src/components/chat/ThreadActivityBanners.tsx, packages/contracts/src/orchestrationV2.ts

- **Retry a failed run** [common]
  - A failed or interrupted run row offers Retry. A retry is a new attempt with reason "retry".
  - Other attempt reasons: initial, steering_restart, provider_recovery.
  - Failure classes: usage_limit, provider_error, transport_error, permission_error, validation_error, unknown. Each carries an optional reset time and retry counters.
  - Driven: no (no failed run)
  - Source: apps/web/src/components/chat/V2LifecycleRow.tsx, packages/contracts/src/orchestrationV2.ts

- **Approvals** [core]
  - Below Full access, tool calls ask for approval. Approval cards:
    - "Command approval"
    - "File change approval"
    - "File read approval"
    - "App permission approval"
    - "App access approval"
  - Decisions: accept, "Always allow this session" (acceptForSession), "Always allow in this project" (acceptAlways, built-in tools), decline, cancel. More are under "More approval options".
  - OpenCode words them "Allow once" and "Allow for workspace".
  - Git push hooks prompt below Full access.
  - If the provider died: "Provider process is gone. Interrupt or restart the run to respond."
  - Approvals expire when the turn or session ends.
  - The banner "Waiting on you" marks a thread that needs input.
  - Driven: no (all turns ran in Full access)
  - Source: apps/web/src/components/chat/ComposerPendingApprovalActions.tsx, packages/contracts/src/orchestrationV2.ts, docs/user/permission-modes.md

- **Goals** [common]
  - `/goal <criteria>` keeps the agent working across turns. Supported on Codex, Claude and OpenCode 2.2.5+, and Antigravity.
  - `/goal` shows the goal, `/goal clear` removes it, and `/goal pause` and `/goal resume` work on Codex and OpenCode.
  - On Claude, stopping keeps the goal for the next message.
  - Goal statuses: active, paused, blocked, usage_limited, budget_limited, complete.
  - Driven: no (not exercised)
  - Source: docs/user/composer.md, packages/contracts/src/orchestrationV2.ts

- **Provider slash commands and skills** [common]
  - `/` lists the provider's commands ("Run provider command"). `$` lists skills ("Run provider skill", "{scope} skill").
  - Empty: "No skills found. Try / to browse provider commands." and "No matching command."
  - Lists come per working directory and are rescanned after session start. Snapshots are cached for 5 minutes.
  - Claude skills marked user-only appear as slash commands. Agent-only skills are hidden.
  - Driven: no (menus not opened)
  - Source: apps/web/src/components/chat/useComposerMenuItems.ts, packages/contracts/src/server.ts

## Recovery after restart

- **Run reconciliation** [core]
  - On server start, running runs are reconciled against the provider:
    - A prompt the provider never accepted is sent again, with a crash allowance so a prompt that keeps crashing the server is not resent forever.
    - Delegated, agent-sent and scheduled prompts are resent automatically.
    - Others pause, and the user resumes with "Resume".
  - A steer the provider had queued stays pending until the agent reads it, or is cancelled if dropped.
  - Setting "continue threads after server update" is on by default.
  - Driven: no (did not restart the server)
  - Source: apps/server/src/orchestration-v2/ProviderRuntimeRecoveryService.ts, apps/server/src/orchestration-v2/RestartContinuation.ts

- **Restart note for lost background work** [common]
  - Subagents, shells and monitors that were lost in a restart are listed in a restart note added to the continuation, so the agent knows to redo them.
  - Native subagents cannot resume and are recorded as lost.
  - Driven: no (needs a restart during background work)
  - Source: apps/server/src/orchestration-v2/RestartBackgroundNote.ts

- **Keep awake** [niche]
  - "Keep awake while agents work" is on by default and prevents system sleep during runs.
  - Driven: no (desktop setting not opened)
  - Source: packages/contracts/src/settings.ts

## Background tasks and subagents

- **Background work panel** [common]
  - "Background work" lists Subagents, Commands and Tasks with Waiting and Running states.
  - Kinds: subagent, shell, monitor, task.
  - Turns can end while background work continues. A completion wakes the thread.
  - The banner shows "Running · {label}".
  - Driven: no (no background work started)
  - Source: apps/web/src/components/chat/BackgroundWorkDetails.tsx, packages/contracts/src/orchestrationV2.ts

- **Subagents** [common]
  - Provider-native subagents appear in a "Subagent work" dialog: "Read only. These subagents cannot take messages."
  - App-owned subagents run as child threads with a bar "Runs on its own" and "Open parent".
  - Read-only subagents: Antigravity, and Grok Build task subagents.
  - fx shows sub-agents as child threads.
  - Driven: no (no subagents started)
  - Source: apps/web/src/components/chat/NativeChildWorkDialog.tsx, apps/web/src/components/chat/ProviderSubagentBar.tsx, docs/user/subagents.md

## Compaction

- **Manual and automatic compaction** [common]
  - `/compact` reduces context where the provider supports it: Claude, Codex, Antigravity, Kiro, Pi, OpenCode.
  - Automatic compaction text: "Context compacts automatically when needed."
  - Timeline compaction items record tokens before and after.
  - Claude's threshold is set per instance (Auto-compact after).
  - Driven: no (no compaction triggered)
  - Source: apps/web/src/components/chat/compaction.logic.ts, packages/contracts/src/orchestrationV2.ts

- **Idle compaction (Claude)** [common]
  - For idle threads over 200,000 tokens. Options:
    - When you return (default): a "Compact" chip appears next to Send once the prompt cache has expired, about 1 hour on subscriptions and 5 minutes on API.
    - Before the cache expires (beta)
    - Never
  - Driven: yes (14-advanced-compact-idle.png shows the setting)
  - Source: apps/server/src/orchestration-v2/IdleCompaction.ts, docs/user/providers-claude.md

- **Background compaction (Labs)** [niche]
  - Off by default.
  - Labs text: "Prepare context while the agent works with Codex, Claude, Pi, OpenCode 1.x. For OpenCode 2.3.1+, changes apply the next time the reference app starts the server. In Codex tests, pauses fell from 7–8 seconds to about 20 ms. Codex requires remote compaction v2 and applies changes on the next turn."
  - Driven: yes (17-settings-labs.png)
  - Source: apps/server/src/orchestration-v2/BackgroundCompaction.ts, packages/contracts/src/settings.ts

- **Context window meter** [common]
  - Turned on in Settings → Appearance → Thread details. Copy:
    - "Context: {n}% used" or "{tokens} tokens used"
    - "{used} of {max} tokens"
    - "Input: {n}, {cached} cached"
    - "Output: {n}"
  - Only for providers that report a context window.
  - Driven: no (thread details not enabled)
  - Source: apps/web/src/components/chat/ThreadDetailsUsage.tsx

## Usage and rate limits

- **Usage access consent** [core]
  - Opening Usage → Limits first asks "Show agent usage?": "the reference app reads these from each agent, system-wide. Pick which agents to allow."
  - Rows:
    - Claude: "Session history and sign-in"
    - Codex: "Session history"
  - Each row has a switch. Buttons: "Don't allow" and "Allow".
  - Stored per instance as usageAccess allowed or denied.
  - Welcome offers the same with "Also show my usage stats from these agents, which can read their sign-in to check limits".
  - Driven: yes (28-usage-limits.png, 26-welcome-agents.png)
  - Source: apps/web/src/components/usage/UsageAccessDialog.tsx, packages/contracts/src/providerInstance.ts, docs/user/usage.md

- **Limits view** [core]
  - Usage (`mod+u`) has tabs Cost, Tokens and Limits, filtered by environment and provider.
  - Each limit window shows:
    - "{label}: {n}% used" or "{n}% left"
    - "{n}% used across {accounts} accounts" when pooled
    - "Resets in {duration} · {time}"
    - "+{n}% in {duration}"
    - "From {sources}"
    - pace: "Ahead of pace", "On pace", "Under pace"
  - The composer shows "Usage limits" with "Manage usage".
  - History is kept 92 days by default.
  - Driven: yes (28-usage-limits.png, consent step only)
  - Source: apps/web/src/components/chat/ThreadDetailsUsage.tsx, apps/web/src/components/chat/ComposerUsageLimits.tsx, docs/user/usage.md

- **Usage-limit recovery** [core]
  - When a run hits a limit, the run fails with class usage_limit and a reset time. The banner reads "Usage limit reached" or "ChatGPT usage limit reached".
  - For workspace plans: "You've reached your workspace's limit for using your ChatGPT plan in other apps." with "Copy request for admin".
  - Actions: "Resume now", "Resume at reset", "Cancel auto-resume", "Snooze until reset", "Wake now".
  - If no time is known: "Reset time unavailable; retry manually".
  - Claude holds a mid-turn limit until reset instead of failing.
  - Reset credits are offered with "Use reset".
  - Driven: no (no limit was hit)
  - Source: apps/server/src/orchestration-v2/usageLimitRecovery.ts, apps/server/src/orchestration-v2/UsageLimitRecoveryWorker.ts, apps/web/src/components/chat/UsageLimitRecoveryBanner.tsx

- **Auto-resume and snooze settings** [common]
  - Settings → Threads → Usage limits:
    - "Resume after usage limits": "Automatically resume threads when their usage limits reset. You can cancel auto-resume in each thread." Default off.
    - "Snooze until limits reset": "Snooze threads until their usage limits reset. Enable auto-resume to continue the agent after the reset." Default off.
  - Snoozed threads move to the sidebar "Snoozed" group.
  - A fallback model is used for new threads when the default's provider is out of usage. "Dismiss fallback model notice" hides its notice.
  - Driven: yes (16-settings-threads-usage-limits-textgen.png)
  - Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/ProjectDefaultsSettings.tsx

- **Usage providers (hubs and HTTP sources)** [niche]
  - Settings → Providers → Usage providers, with "Add hub" and "Add HTTP source". Empty: "No usage sources configured."
  - "Add a CLIProxyAPI hub":
    - Text: "Show the quota of every Codex, Claude, and Grok account the hub pools, next to the providers on {computer}. The key stays on that server."
    - Fields: Hub URL (`https://hub.example.ts.net:8318`), Management key, "Label (optional)" ("Defaults to the hub's host name").
    - Action: "Add hub".
  - An HTTP source returns a documented JSON format.
  - Driven: yes (05-usage-providers-text-generators-advanced.png, 13-add-usage-hub.png)
  - Source: apps/web/src/components/settings/UsageProviderSettings.tsx, docs/user/usage.md

## Native events to timeline

- **Timeline item mapping** [core]
  - Adapters turn native events into common turn items:
    - user_message (intent turn_start, queued_turn, steer, promoted_queued_to_steer)
    - assistant_message (phases commentary, partial_answer, final_answer)
    - reasoning
    - proposed_plan
    - to-do list
    - user_input_request
    - file_change
    - command_execution (with monitor and completion wake)
    - file_search
    - web_search
    - approval_request
    - checkpoint
    - run_interrupt_request and run_interrupt_result
    - system_notice (info, warning, error, optional MCP sign-in)
    - error
    - compaction
    - handoff
    - fork
    - provider_thread
    - subagent (provider_native or app_owned)
    - dynamic_tool
  - The UI renders each kind with its own row.
  - Driven: yes (35-steer-sent.png shows user_message with steer intent; 37-turn-stopped.png shows run_interrupt_result)
  - Source: packages/contracts/src/orchestrationV2.ts, apps/server/src/orchestration-v2/Adapters/ClaudeAdapter.ts, apps/server/src/orchestration-v2/Adapters/CodexAdapter.ts

- **MCP startup failures** [common]
  - When an agent's MCP servers fail, the provider reports them with name, where defined (agent, settings, project) and whether they can be disabled.
  - OAuth failures offer sign-in through the reporting session.
  - Codex MCP OAuth runs through Settings → Tools. Claude uses paste-back.
  - Antigravity's first turn waits up to 10 s for MCP servers.
  - Driven: no (no MCP failures)
  - Source: packages/contracts/src/server.ts, docs/user/providers-codex.md

## Per-provider quirks

- **Codex** [core]
  - Persistent reasoning.
  - Image generation with `-c features.image_generation=true`.
  - Async questions.
  - App access approvals.
  - `/feedback`.
  - Several provider threads per session.
  - Mode switches inside a session.
  - Plan labels:
    - ChatGPT: e.g. "ChatGPT Plus Subscription" and "ChatGPT Pro 200 Subscription".
    - Other: "OpenAI API Key", "Amazon Bedrock", "Google Cloud Vertex AI".
  - Driven: yes (01-settings-providers.png)
  - Source: docs/user/providers-codex.md, apps/server/src/provider/CodexProvider.ts

- **Claude** [core]
  - Task lists need the environment variable that turns on Claude Code's to-do tools.
  - Auto mode uses Claude's native mode, disabled if disableAutoMode is set.
  - `--chrome` and `--no-chrome` toggle the browser extension.
  - Usage limits hold the turn.
  - Accounts are labelled like "Claude Ultra Subscription".
  - Driven: yes (02-claude-instance-card.png)
  - Source: docs/user/providers-claude.md, packages/contracts/src/settings.ts

- **Antigravity** [common]
  - The managed runtime needs at least 1.25 GiB free.
  - Commands: `/plan`, `/compact`, `/clear`, `/goal`.
  - Audio attachments up to 20 MiB each, 50 MiB per message.
  - Usage comes from `agy usage`.
  - Disable, Sign out, or "Remove downloaded runtime".
  - Driven: no (not set up)
  - Source: docs/user/providers-antigravity.md

- **Grok Build** [common]
  - Needs a paid plan.
  - Full access turns off the SDK sandbox.
  - MCP comes from `~/.cursor/mcp.json`.
  - Driven: no (off)
  - Source: docs/user/providers-grok.md, docs/user/cursor.md

- **OpenCode** [common]
  - Reads of `.env` always ask.
  - Helper caches clear after 30 s idle.
  - On 1.x, OpenCode shows "Limited support".
  - Driven: no (off)
  - Source: docs/user/providers-opencode.md

- **Pi** [common]
  - Needs Node 22.19+.
  - Extension dialogs appear in the composer.
  - Changing mode restarts the session.
  - An untrusted project folder must be trusted with `/trust`.
  - Driven: no (off)
  - Source: docs/user/providers-pi.md

- **Kiro, fx, Muse Code** [niche]
  - Kiro:
    - Supervised asks for review of file changes at the end of a turn.
    - Agent selector.
    - Native fork.
    - `/compact`.
  - fx:
    - Backends appear as picker headings.
    - Steering stops the turn.
    - No text generation.
  - Muse Code:
    - Status does not verify login.
    - META_API_KEY handling.
  - Driven: no (off)
  - Source: docs/user/providers-kiro.md, docs/user/providers-fx.md, docs/user/providers-muse.md

- **Probe timeouts** [niche]
  - Status checks per driver have env overrides named `<CLI>_{CODEX,CLAUDE,CURSOR,ANTIGRAVITY,KIRO,FX,PI,MUSE,OPENCODE,ACP_REGISTRY}_PROBE_TIMEOUT_MS`.
  - Driven: no (env only)
  - Source: packages/provider-core/src/server/snapshotProbe.ts

## Not covered

- Real sign-in, sign-out, install, update and managed-runtime flows were not driven. They would change the real accounts on this machine.
- Antigravity, OpenCode, Pi, Kiro, fx, Muse Code, Grok Build and ACP Registry agents were not installed or turned on. Their entries come from code and docs.
- Approvals, plan mode, goals, compaction, fork, rollback, subagents, background work, usage-limit recovery and provider-switch handoffs were not exercised in a live turn.
- Restart recovery was not tested. It is summarized from service comments.
- Adapter internals (event-by-event mapping inside the Claude and Codex adapters) were summarized from contracts and comments, not traced line by line.
- Mobile surfaces and the desktop-only keep-awake behavior were not opened.

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Launch command lines** [core] — Claude runs the Agent SDK `query` over `claude -p --input-format stream-json --output-format stream-json`. OpenCode uses its background service (`opencode serve --service`) plus its SDK. Antigravity runs `agy acp --gemini-dir DIR --app-data-dir antigravity-acp [--log-file F]` with `GEMINI_HOME`, `AGY_ACP_FORCE_FILE_STORAGE=1` and `AGY_CLI_DISABLE_AUTO_UPDATE=true`. Kiro runs `kiro-cli acp --agent-engine=v3 --auth-method=cli`. fx runs `fx acp`. (from the 2026-12-19 harness map)
- **Health, sign-in and model discovery commands** [common] — Versions come from `claude --version`, `opencode --version`, `pi --version`, `kiro-cli --version` and `muse --version`. Claude sign-in runs the unmodified `claude auth login` and the user pastes a code; Codex uses `codex login` (device code or browser). Pi auth is checked with `pi auth check --provider P --json --no-refresh`, Kiro with `kiro-cli whoami` (signed out: "Kiro CLI is installed but not signed in. Run `kiro-cli login`."). fx login covers Vercel AI Gateway, Google, Codex and Grok subscriptions. Models come from Codex `model/list`, Pi `get_available_models` and `get_available_thinking_levels`, Kiro `kiro-cli chat --list-models --format json`, OpenCode as `provider/model`, and fx as one "Default" model plus each signed-in backend's models. (from the 2026-12-19 harness map)
- **Vendor install commands** [common] — Claude: `curl -fsSL https://claude.ai/install.sh | bash`. Codex: `curl -fsSL https://chatgpt.com/codex/install.sh | CODEX_NON_INTERACTIVE=1 sh`. Antigravity: `curl -fsSL https://antigravity.google/cli/install.sh | bash` (binary `agy`). The other drivers have no install hint; ACP registry agents install per agent. (from the 2026-12-19 harness map)
- **Per-driver options and modes not listed in the spec** [niche] — Antigravity exposes ACP config options `model`, `thought_level` and `mode`, and supports Supervised, Auto-accept edits and Full access (no Auto). Muse Code reasoning effort runs none to ultra. fx effort runs auto to max. Grok Build supports rollback, a plan toggle and sign-out. OpenCode usage limits need extra access. (from the 2026-12-19 harness map)
- **Probe cache survives failures** [common] — Probe results are cached on disk and shown at startup, so the picker lists every ready provider's models before its first thread. A single failed probe does not drop a provider that was ready. The probe also reports skills and usage. (from the 2026-12-17 map; S/provider/ProviderRegistry.ts, providerStatusCache.ts, packages/provider-core/src/server/{snapshot,snapshotProbe,managedProvider}.ts)
- **Model selection shape** [niche] — A selection is `{id,value}[]` stored in the thread's model selection. An option can be prompt-injected: sent as prompt text instead of a flag (ultrathink is one). (from the 2026-12-17 map; C/model.ts, C/modelSelection.ts)
- **Claude option compilation** [niche] — Effort is capped by the user's Claude `modelSettings`. The thinking toggle maps to `alwaysThinkingEnabled`. Each selection compiles to an API model id, an effort level and flag settings. A query identity decides whether a change applies live or needs a new process; a thinking change always needs a new process. Bedrock and Vertex routes are handled and aliases are pinned. (from the 2026-12-17 map; S/claudeModelOptions.ts, S/provider/ClaudeModelCatalog.ts, ClaudeCodeModelRoutes.ts, O/Adapters/ClaudeAdapter.ts canApplyClaudeSelectionLive)
- **Codex option details** [niche] — Legacy `fastMode` maps to service tier "fast". A bare Codex custom slug borrows the option descriptors of the first built-in model. Plan mode maps to the Codex collaboration mode; runtime modes map to Codex approval and sandbox settings and to Claude permission modes. (from the 2026-12-17 map; S/codexModelOptions.ts, CodexProvider.ts, O/RuntimePolicy.ts)
- **Mid-thread model switch** [common] — `thread.model-selection.set` switches the model inside the live session when the provider supports it, otherwise through a provider handoff. The timeline shows a "model/effort changed" divider. (from the 2026-12-17 map; O/modelSwitch.ts, packages/provider-core/src/server/selectionTransition.ts, O/ProviderSessionTransitionPolicy.ts)
- **Idle session release** [common] — A provider session is released after about 2 minutes idle, or 30 minutes when the runtime cannot resume it. A viewed thread can pin it for up to 4 hours. Release reasons: idle, runtime_error, manual_shutdown, server_shutdown. The next turn resumes from the native thread id. (from the 2026-12-17 map; O/ProviderSessionManager.ts, `provider-session.detach`)
- **Dispatch modes** [core] — `message.dispatch` takes start_immediately, queue_after_active, steer_active (native mid-turn steering), restart_active (interrupt and restart) or defer_start. (from the 2026-12-17 map; O/Orchestrator.ts, ThreadMessageIntake.ts, QueuedRunOrder.ts, CommandPolicy.ts)
- **Native subagent control and delegation policy** [niche] — Codex can wait on, close or fork a native child. A delegated task's completion wakes the parent by wake policy `always` or `settled_only`; launches are rate-limited; a child's questions are relayed to the parent. (from the 2026-12-17 map; O/NativeChildWorkQuery.ts, O/DelegateLaunches.ts, DelegatedTaskQuestionReactor.ts)
- **Limit windows and reset parsing** [niche] — Limits include model-scoped and spend limits besides the 5-hour and weekly windows, read from probes and stream events. The Codex reset time is parsed from text like "Try again at 3:37 PM". (from the 2026-12-17 map; S/provider/codexUsageLimits.ts, claudeUsageLimits.ts, C/providerUsageLimits.ts)
- **Title push-back** [niche] — The generated thread title is pushed back to the provider as its native session title. (from the 2026-12-17 map; O/ThreadTitleRegenerationService.ts, packages/provider-core/src/server/threadTitleContext.ts)
- **Background compaction trigger** [niche] — Native compaction is prepared on a copy of the session at 65% of the threshold; the next turn applies it. (from the 2026-12-17 map; O/BackgroundCompaction(Service).ts, O/Adapters/claudePreparedCompaction.ts)
- **Background work sources** [niche] — The background roster covers Claude background bash, monitors, workflows and scheduled wakeups, and Codex background terminals. (from the 2026-12-17 map; ClaudeAdapter.ts claudePendingBackgroundTask, O/Adapters/claudeWorkflowProgress.ts, O/foregroundWork.ts)
- **Attachment delivery** [common] — Uploads are stored pending and claimed on send, with deterministic ids so retries do not duplicate. Images go natively to providers that accept them; otherwise the prompt references the file path. (from the 2026-12-17 map; S/attachmentStore.ts, O/AttachmentClaims.ts, packages/provider-core/src/server/attachmentPrompt.ts)
- **Document text extraction** [common] — An isolated worker extracts text from docx, pptx, xlsx, odt, ods, odp, epub, rtf, ipynb and PDF into versioned `.txt` sidecars, so harnesses without document support can read them. (from the 2026-12-17 map; S/provider/DocumentText.ts, documentTextWorker.ts)
- **Claude PDF budget** [niche] — 28 MB and 100 pages per Claude request, with a text fallback. (from the 2026-12-17 map; ClaudeAdapter.ts makeClaudeUserMessageWithAttachments)
- **Codex audio input** [niche] — wav, mp3, m4a, ogg and webm files go to models with audio input. File contents are sniffed to reject video. (from the 2026-12-17 map; S/provider/CodexAudio.ts)
- **Sign-in and update extras** [niche] — The managed ChatGPT login uses a token broker. `/logout` in chat signs out. A gate blocks session launches while a provider update runs. (from the 2026-12-17 map; S/provider/CodexManagedTokenBroker.ts, ProviderInstallationGate.ts)
- **Skill sources and overrides** [niche] — Claude skills and plugins come from managed, user and project scopes plus `--plugin-dir`. Codex skills are probed per cwd; Pi reports commands. Skills and tools can be overridden per thread (`thread.tool-overrides.set`). (from the 2026-12-17 map; S/provider/Drivers/ClaudeSkills.ts, packages/provider-pi/src/server/commands.ts)
- **History import internals** [common] — The scan reads `~/.claude`, `~/.codex` rollouts (zstd too) and Pi transcripts, and groups sessions into project candidates by cwd and git remote. Imported threads hold run-less history that the first run gets as context. Titles strip slash commands, IDE reminders and wake envelopes. Claude history is read by a worker subprocess (or hidden `__claude-history` subcommand) calling the SDK's getSessionMessages, forkSession and getSubagentMessages. (from the 2026-12-17 map; S/project/AgentSessionScanner.ts, C/agentSessions.ts, O/importedHistory.ts, S/claudeHistoryWorker.ts)
- **ACP client runtime** [niche] — The ACP client manages the agent process tree (cgroups), serves client-side terminals, applies a file read/write policy, bridges MCP over ACP, renders elicitation forms, and maps session modes and config options onto the generic pickers. Options a registry agent reports are remembered per model; ACP `authMethods` include URL sign-in. Registry agents get quirk shims for Claude-ACP, Copilot, Devin, Droid, Kimi, OMP and OpenCode. (from the 2026-12-17 map; packages/provider-acp/src/server/*, packages/effect-acp/src/*, packages/provider-acp-registry/src/server/*)
- **Codex app-server client** [niche] — A typed client and schema are generated from Codex's app-server, with a replay facility for tests. (from the 2026-12-17 map; packages/effect-codex-app-server/src/*)
- **Browser extension detection** [niche] — Claude in Chrome is detected; Codex supports the OpenAI Chrome extension. (from the 2026-12-17 map; S/provider/Drivers/ClaudeChrome.ts, docs/user/providers-codex.md)
- **ACP entry points of the vendor CLIs (observed)** [niche] — `npx @agentclientprotocol/claude-agent-acp` 0.118: `configOptions` model, effort (thought_level), fast (speed), ultracode (model_config), mode, plus `modes`. `npx @agentclientprotocol/codex-acp` 2.16: model, reasoning_effort, fast-mode (speed), mode, collaboration_mode, plus `models` and `modes`. `opencode acp` 2.6: model (`provider/model`), effort, mode (build or plan). `agy acp` 1.6: model, thought_level, mode, plus `models` and `modes`. `cursor-agent acp` returns `auth_required` until `cursor-agent login`. `pi --mode rpc` 1.10 is Pi RPC, not ACP (`get_state`, `get_available_models`, `get_available_thinking_levels`). (from the 2026-12-19 harness map)
