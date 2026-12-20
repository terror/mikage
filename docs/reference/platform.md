# Feature map: Platform and remote access

Source: the reference app-src (apps/desktop, apps/mobile, apps/mobile-nitro, packages/ssh, packages/tailscale, apps/server/src/{auth,cloud,device,desktopUpdate,guest,cli}, packaging/).
Usage legend: **[core]** central / most users touch it; **[common]** regular but optional; **[niche]** power-user, alpha, or platform-specific.
User docs that describe most of this: docs/user/{install,remote-access,cli,background-service,updating,mobile-notifications,home-screen-widgets,guest-links,devices,custom-frontends,managed-policy,snap-shot,default-browser,browser-import,diagnostics,telemetry}.md

Core model: a **server** (environment) runs on the machine with code and agent CLIs; desktop, web (the hosted web app or local), and mobile are **clients** connected to one or more environments.

---

## 1. Desktop shell (Electron, apps/desktop)

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Desktop app with bundled local server **[core]** | Install one app that runs a local reference server and the UI | Electron main process spawns/owns a backend pool (primary local backend, optional WSL backend), waits for readiness, shows a "connecting" splash, loads the web UI from the custom `the reference app://app` protocol | src/main.ts, src/app/DesktopApp.ts, src/backend/DesktopBackendPool.ts, src/backend/DesktopBackendManager.ts, src/electron/ElectronProtocol.ts, src/window/DesktopWindow.ts |
| Local auth bootstrap **[core]** | Open the app and be signed in to the local server with no pairing | Desktop mints a bearer session via `/oauth/token` with a launch secret; macOS audit token / Linux process identity checks verify caller | src/backend/DesktopLocalEnvironmentAuth.ts, src/backend/MacProcessAuditToken.ts, src/backend/LinuxProcessIdentity.ts |
| Native menus & window chrome **[core]** | App/File/Edit/View/Window/Help menus, zoom, full screen, Paste as Text, Speech, Check for Updates | Localized menu template; Alt-tap shows menu on Win/Linux; window bounds persisted | src/window/DesktopApplicationMenu.ts, src/window/AltMenuTap.ts, src/settings/DesktopAppSettings.ts |
| Thread pop-out windows **[common]** | Pop a thread into its own window | Renderer opens named about:blank child windows that main allows; background throttling held off while open | src/window/DesktopWindow.ts, src/window/backgroundThrottling.ts |
| Hold-to-quit / double-press quit **[common]** | Cmd/Ctrl+Q must be held (1.2 s) or double-pressed to avoid accidental quit | before-input-event key handler with hint overlay | src/window/QuitHold.ts |
| Dock/taskbar notification badge **[common]** | See count of threads with new notifications on the app icon | IPC `set-notification-badge`; macOS/Linux setBadgeCount, Windows overlay icon; cleared on focus | src/ipc/methods/notificationBadge.ts |
| `<cli> app` / open folder in running app **[common]** | Run `<cli> app [path]` or drag folders onto sidebar to open a project in the running desktop app | Desktop listens on a private per-user Unix socket / named pipe; CLI sends JSON "open-workspace" request; refuses over SSH | src/app/DesktopAppActivation.ts, src/app/DesktopAppActivationBroker.ts, apps/server/src/cli/app.ts |
| The CLI install from desktop **[common]** | Settings → About → CLI command: install, uninstall, Add to PATH; auto-installed on first launch | Writes a shim to the bundled CLI, edits shell PATH (WSL-aware) | src/app/DesktopCliCommand.ts, src/app/DesktopCliShim.ts, src/ipc/methods/cliCommand.ts |
| Deep links / URL scheme **[common]** | `the reference app://pair…`, prompt links, OAuth callbacks open in the app | setAsDefaultProtocolClient; Linux registers .desktop handler + icons + MIME cache | src/electron/ElectronApp.ts, src/app/DesktopLinuxUrlHandler.ts |
| Default web browser (macOS) **[niche]** | Set the reference app as system default browser; links/HTML files open as browser tabs or new no-project threads | open-url / file events queued until renderer ready, sent over WEB_LINK_OPEN channel | src/app/DesktopWebLinks.ts |
| cloud sign-in / Clerk sign-in in desktop **[core]** | Sign in to reference account from desktop; ChatGPT (Codex) sign-in handoff | @clerk/electron + passkeys; loopback callback receiver for Codex OAuth | src/app/DesktopClerk.ts, src/ipc/methods/providerAuth.ts, src/app/CodexAuthCallback.ts |
| Network access / server exposure **[common]** | Settings → Sharing & access → Network access (LAN), Tailscale HTTPS, custom endpoint; advertised endpoints shown for pairing | Exposure mode `local-only`/LAN rebinding (restart), Tailscale Serve toggle+port, endpoint providers list LAN IPs / MagicDNS / Tailscale HTTPS | src/backend/DesktopServerExposure.ts, src/backend/tailscaleEndpointProvider.ts, src/backend/DesktopNetworkInterfaces.ts, src/ipc/methods/serverExposure.ts |
| Local environment off ("remote only") **[niche]** | Switch off Settings → Environments → Local environment to run the app purely as a remote client | `localEnvironmentEnabled` setting disables local backend/WSL | src/settings/DesktopAppSettings.ts, src/ipc/methods/localEnvironment.ts |
| Saved connections catalog **[core]** | Desktop remembers remote environments and their credentials | Encrypted (Electron safeStorage / keyring) catalog; unreadable catalogs backed up and reset | src/app/DesktopConnectionCatalogStore.ts, src/settings/DesktopSavedEnvironments.ts, src/linuxSecretStorage.ts |
| Home ownership / SSH-server adoption **[niche]** | Opening the app on a host whose reference home is used by an SSH-launched server takes over that home | Probes `server-owner.sqlite` lock + server-runtime.json; stops older SSH server | src/backend/DesktopHomeOwner.ts |
| Startup recovery window **[common]** | If the backend fails to start, see a recovery page with Update / Open releases / Copy details | Detects primary backend failure, migration-incompatibility, offers update check | src/app/DesktopStartupRecovery.ts, src/backend/DesktopBackendRecovery*.ts |
| Custom frontend **[niche]** | View → Use Custom Frontend…: point the app at a Vite dev URL or a build folder; Restore Bundled Frontend | Trust prompt with server fingerprint (public key) for LAN/Tailscale dev servers; watches folder and reloads | src/app/DesktopCustomFrontend.ts, src/window/DesktopFrontendPicker.ts, src/window/DesktopFrontendPages.ts |
| WSL backend (Windows) **[niche]** | Settings → Sharing & access: pick a WSL distro, run agents inside WSL; "WSL only" mode | Installs/manages a server runtime inside the distro (node, node-pty build), falls back to Windows backend when WSL unavailable | src/wsl/DesktopWslEnvironment.ts, src/wsl/DesktopWslBackend.ts, src/wsl/DesktopWslServerTree.ts, src/ipc/methods/wsl.ts |
| SnapShots (window capture) **[niche]** | Press both Shift keys (configurable) to capture any window + accessibility text into the current draft | Global shortcut worker per OS; macOS ScreenCaptureKit + AX, Windows capture, Wayland helpers (GNOME extension, KDE helper, Hyprland/Niri config edit, portal fallback); feedback flash/sound/animation | src/snapShot/*, gnome-extension/*, src/permissions/MacPermissions.ts |
| Apple on-device speech **[niche]** | Dictation using macOS speech recognizer | Native helper built at package time, exposed over IPC | src/speech/AppleSpeech.ts, scripts/build-apple-speech.mjs, src/ipc/methods/appleSpeech.ts |
| Native file drag-out **[niche]** | Drag a workspace file from the UI to Finder/Explorer | webContents.startDrag for local-host files (mac/win) | src/ipc/methods/fileDrag.ts |
| Remote-capable editor probe **[niche]** | "Open in" editor for remote SSH environments (e.g. VS Code Remote) | Checks which remote-capable editor CLIs exist locally | src/ipc/methods/window.ts |
| Desktop preview browser (native side) **[common]** | Built-in browser tabs with element picker, annotations, recording, PiP, devtools, cookie import, passkeys, loopback tunnel to remote hosts | Electron webviews managed in main process; CDP relay; BrowserImport reads Chrome/Safari/Firefox cookie DBs | src/preview/*, src/preview/BrowserImport/*, src/ipc/methods/preview.ts |
| Managed policy (desktop) **[niche]** | Admins lock settings/updates/telemetry via JSON, macOS profile, Windows GPO | Desktop reads policy to gate updates, nightly, telemetry | src/app/DesktopManagedPolicy.ts, src/updates/DesktopUpdatePolicy.ts, apps/server/src/cli/policy.ts |
| Desktop i18n **[common]** | Native menus/dialogs in 11 languages | gt-i18n translations | src/i18n/* |
| Misc platform polish **[niche]** | Linux primary-selection paste, spellchecker languages, Wayland/Hyprland fixes, clock format, image context menu copy, origin-header stripping for reverse proxies | — | src/app/DesktopPrimaryPaste.ts, src/window/SpellCheckerLanguages.ts, src/app/DesktopEarlyElectronStartup.ts, src/window/RemoteRequestHeaders.ts, src/window/ContextMenuImage.ts |
| Desktop logs/telemetry **[niche]** | Rotated desktop + backend logs; renderer telemetry forwarded | — | src/app/DesktopObservability.ts, src/telemetry/* |

## 2. Auto-update and release tracks

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Desktop auto-update **[core]** | Updates download in background; "Update" button / Check for Updates; restart countdown with Later | electron-updater with state machine (check → download → ready → install), restart/in-progress markers, install-failure recovery, release-notes parsing | apps/desktop/src/updates/DesktopUpdates.ts, updateMachine.ts, releaseNotes.ts, src/electron/ElectronUpdater.ts, src/ipc/methods/updates.ts |
| Stable / Nightly track switching **[common]** | Settings → About → Update track (latest/nightly) for connected machines together | Channel stored in desktop settings; blocked if DB has migrations the target track lacks | apps/desktop/src/updates/updateChannels.ts, apps/server/src/cloud/selfUpdate.ts (trackSwitchBlockReason) |
| Remote-triggered desktop update **[common]** | Update a desktop host from another client (sidebar Update / Settings → Environments → Update server) | Server's DesktopAppUpdate asks the desktop (via telemetry receiver channel) to prepare+commit; progress streamed | apps/server/src/desktopUpdate/DesktopAppUpdate.ts, apps/desktop/src/updates/DesktopRemoteUpdates.ts, remoteUpdateFlow.ts |
| SSH-launch update handoff **[niche]** | SSH launches wait for a desktop-replaced server instead of racing it | Update marker file written by server | apps/server/src/desktopUpdate/DesktopUpdateMarker.ts, apps/server/src/cloud/updateHandoff.ts |
| Server self-update / `<cli> update` **[core]** | `<cli> update [version] --channel --allow-downgrade --yes`; services download updates ahead | Pinned runtimes in ~/.<cli>/runtime versions dir with resumable downloads, checksum, preflight against DB, launcher repoint, prune old runtimes | apps/server/src/cli/update.ts, apps/server/src/cloud/selfUpdate.ts, pinnedRuntime.ts, servicePreflight.ts, npmRelease.ts |
| Managed update policy **[niche]** | Admin sets updates off, custom feed mirror, disallow nightly | Policy read by desktop & server | apps/desktop/src/updates/DesktopUpdatePolicy.ts |
| Mobile OTA updates **[common]** | Expo OTA downloaded in background, applied on next app switch; "Update ready – Install Now" | expo-updates with fingerprint runtime policy | apps/mobile/src/features/updates/app-updates.ts, apps/mobile/app.config.ts, eas.json |

## 3. Remote access, pairing, and cloud sign-in (cloud relay)

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| cloud sign-in (relay tunnel) **[core]** | Reach a host from phone/web/other desktop without port forwarding; all account environments auto-added | Server links to relay with Ed25519 environment key proofs; runs a pinned cloudflared connector (managed tunnel); recovery, reachability checks (port 7844, DNS, edge 530), relay config | apps/server/src/cloud/CloudLink.ts, ManagedEndpointRuntime.ts, managedTunnelStartup.ts, ConnectReachability.ts, environmentKeys.ts, RelayClientLedger.ts, http.ts |
| `<cli> up` / `<cli> connect` / `<cli> status` **[core]** | One-shot interactive setup of Connect and/or LAN + background service; status with reachability | CLI device-authorization login (URL + code), stores CLI token, installs service | apps/server/src/cli/up.ts, connect.ts, apps/server/src/cloud/CliTokenManager.ts, CliState.ts, cliAuthHtml.ts |
| Add machine without signing in (`<cli> connect --for email`) **[niche]** | File a join request; approve from a signed-in device (mobile "Machines waiting to join") within 7 days | Host enrollment request polled with signed proofs; `<cli> connect request status/cancel` | apps/server/src/cloud/HostEnrollment.ts, apps/server/src/cli/connectRequest.ts, apps/mobile/src/features/cloud/HostRequestsSection.tsx |
| Require approval for new devices **[common]** | New Connect devices show a short code (10 min) approved from an existing device or `<cli> auth connect-device approve` | PairingGrantStore tracks pending connect requests/trusted devices | apps/server/src/auth/PairingGrantStore.ts, EnvironmentAuth.ts, apps/mobile/src/features/connection/ConnectDeviceApprovalCoordinator.tsx |
| Publish agent activity **[common]** | Toggle pushing thread status to mobile notifications/Live Activities (`<cli> connect publish`) | Relay preference + link without tunnel ("publish only") | apps/server/src/cloud/CloudLink.ts (updateLiveActivityPreference), apps/server/src/cli/connect.ts |
| Pairing links / QR codes **[core]** | `<cli> pair` (QR, `--tailscale`, `--scope`), desktop "create pairing link", scan QR on mobile, `/pair#token=` URL | One-time pairing credential → exchanged for browser cookie / bearer / DPoP session | apps/server/src/cli/pair.ts, apps/server/src/auth/EnvironmentAuth.ts, PairingGrantStore.ts, apps/mobile/src/features/connection/ConnectionsNewRouteScreen.tsx, pairing.ts |
| LAN & Tailscale direct access **[common]** | `<cli> serve --lan`, `<cli> up --lan`, `--tailscale-serve`; desktop toggles | Tailscale CLI status/serve management, HTTPS probe, exit-node detection | packages/tailscale/src/tailscale.ts, apps/server/src/cli/serverFlags.ts |
| Multi-route failover **[common]** | One machine reachable via LAN/Tailscale/VPN/URL/SSH/Connect; fastest working route, reorder, "Add route", "Pair directly" | Client connection catalog with per-route credentials; auto-learned routes | apps/mobile/src/features/settings/EnvironmentRoutesSection.tsx, apps/mobile/src/connection/catalog*.ts |
| Always-on detection **[niche]** | Often-offline machines (laptops) don't block mobile load or load-balancing | Uptime history slots; 22h in 2 of 3 days | apps/server/src/cloud/alwaysOn.ts |
| Session & token management **[common]** | `<cli> auth pairing create/list/revoke`, `session issue/list/revoke`, scoped tokens; Settings → Sharing & access revoke | Session store (cookie, bearer, DPoP), scope-checked RPCs, websocket tickets, 30-day idle expiry | apps/server/src/cli/auth.ts, authScopes.ts, apps/server/src/auth/SessionStore.ts, RpcAuthorization.ts, dpop.ts, http.ts, EnvironmentAuthPolicy.ts |
| Outside agents over MCP (OAuth) **[common]** | Connect Claude Code/Codex/ChatGPT to a reference server as MCP (`<cli> connect mcp url`), approve in browser | OAuth 2 authorization server: dynamic registration, approval page, token, revoke; runtime-mode ceiling | apps/server/src/auth/McpOAuth.ts, mcpOAuthHttp.ts, mcpOAuthHtml.ts, apps/server/src/cli/connect.ts, acpMcpBridge.ts |
| Server secret store **[core, invisible]** | — | Files-on-disk secret store for signing keys/tokens | apps/server/src/auth/ServerSecretStore.ts |
| Linked environments **[common]** | Link machine A→B so agents delegate / move threads; `<cli> environment link/list/unlink/name` | Peer link credentials with access mode | apps/server/src/cli/environment.ts, apps/mobile/src/features/connection/LinkedEnvironmentsSection.tsx |
| Guest links **[niche, Labs]** | Share one live thread with a teammate's browser (24h, one browser); guest messages wait for approval; attachments | GuestShareService create/redeem/stream/submit; HTML guest view; attachment classification | apps/server/src/guest/GuestShareService.ts, http.ts, guestView.ts, guestAttachments.ts |

## 4. SSH remotes

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Desktop-managed SSH environment **[common]** | Settings → Environments → Add → SSH (host or alias); app installs runtime on remote, starts/reuses server, forwards ports | ssh config/known_hosts discovery, ControlMaster reuse, remote launch script downloads ~70MB runtime to ~/.<cli>/runtime, tunnel lifecycle, pairing token issuance | packages/ssh/src/tunnel.ts, config.ts, command.ts, apps/desktop/src/ssh/DesktopSshEnvironment.ts, src/ipc/methods/sshEnvironment.ts |
| In-app SSH password/2FA prompts **[common]** | Enter SSH passwords in the app UI | SSH_ASKPASS helper answering from a per-prompt secret over IPC | packages/ssh/src/auth.ts, apps/desktop/src/ssh/DesktopSshPasswordPrompts.ts |
| Remote server helper commands **[niche, internal]** | — | `<cli> ssh-helper pick-port/wait-ready/runtime-port/keep-server/home-owned` used by launch script | apps/server/src/cli/sshHelper.ts |
| SSH device hosts **[niche]** | Use simulators/emulators on another machine over SSH | Probes Node/SDKs, installs device tools remotely | apps/server/src/device/SshDeviceHost.ts, sshDeviceScript.ts, localSshDeviceHost.ts |

## 5. Background service and host ops (CLI)

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| `<cli>` / `<cli> serve` / `<cli> start` **[core]** | Start server (and open browser) in a folder; flags --port --host --lan --base-dir --tailscale-serve | Single-executable (Node SEA) CLI; port auto-pick; refuses if a server already owns the home | apps/server/src/bin.ts, binCli.ts, binMain.ts, cli/serverCommand.ts, serverFlags.ts, automaticPort.ts, runningServer.ts |
| Background service **[core]** | `<cli> service install/status/restart/uninstall` on Linux (systemd user + linger), macOS (launchd), Windows (Task Scheduler) | Renders unit/plist/task, launcher protocol, service.env, log path, health statuses | apps/server/src/cloud/bootService.ts, cli/service.ts, cloud/serviceLauncherClient.ts, apps/server/src/serviceLauncher.ts |
| OOM protection **[niche]** | `<cli> service protect [--undo]` shields server (and optionally Tailscale/SSH) from OOM killer | Writes systemd drop-ins via sudo script | apps/server/src/cloud/serviceProtection.ts, userManagerOom.ts |
| Install / uninstall **[common]** | `<cli> install`, `<cli> uninstall` (keeps userdata) | Launcher scripts/shims on PATH | apps/server/src/cli/install.ts, uninstall.ts |
| `<cli> doctor` **[common]** | Inspect DB size, reclaim space (--dry-run/--fix) | Stops service, compacts | apps/server/src/cli/doctor.ts |
| Host scripting **[common]** | `<cli> thread start/send/show/configure/list` (--wait, --json, --worktree, schema output); `<cli> project add/remove/rename`; `<cli> workflow …` | Talks to running server | apps/server/src/cli/thread.ts, project.ts, workflow.ts |
| Misc CLI **[niche]** | `<cli> theme set/clear/show`, `<cli> policy check/show/templates/settings`, `<cli> browser setup/open`, `<cli> trace summary`, `<cli> triage`, `<cli> feedback`, `<cli> environment name` | — | apps/server/src/cli/{theme,policy,browser,trace,triage,feedback,environment}.ts |

## 6. Devices (simulators/emulators)

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Live device streaming panel **[common]** | Open iOS Simulator / Android Emulator / physical Android beside a thread; click, type, rotate, tools drawer | Server runs a device hub (serve-sim/serve-emu) and proxies streams/input with scope checks | apps/server/src/device/DeviceService.ts, LocalDeviceHost.ts, DeviceHubProxy.ts, DeviceHubOperations.ts, DeviceActions.ts, mjpegStillFrame.ts |
| Agents drive devices **[common]** | Agents use `device_*` tools and `agent-device` CLI | Per-thread bound launcher shim, pinned tool versions | apps/server/src/device/AgentDeviceShim.ts, AgentDeviceTarget.ts, DeviceToolchain.ts, deviceToolMaintenance.ts |
| Cloud/remote device hosts **[niche]** | Expo cloud simulators (EAS), Simlock pools (alpha), SSH hosts | Session lifecycle, leases, billing-safe cleanup | apps/server/src/device/EasDeviceHost.ts, ExpoApi.ts, SimlockDeviceHost.ts, SshDeviceHost.ts |
| Mobile device view **[niche]** | Watch/drive devices from phone; shake detection | WebView stream | apps/mobile/src/features/devices/* |

## 7. Mobile app (apps/mobile, Expo/React Native, iOS + Android)

| Feature | What the user can do | How it works | Key files |
|---|---|---|---|
| Connect environments **[core]** | Sign in to cloud sign-in (auto-add all machines), scan QR / enter address + code, link several | Connection runtime + catalog in secure storage; DPoP keys; managed relay layer | src/features/connection/*, src/features/cloud/*, src/connection/* |
| Connect onboarding & account **[core]** | Clerk sign-in, account profile, a sibling chat app link for higher machine limits | @clerk/expo | src/features/cloud/CloudAuthProvider.tsx, ConnectOnboardingRouteScreen.tsx, ConnectProfilePage.tsx |
| Offline cache & wakeups **[core]** | App paints threads from cache, reconnects on foreground | SQLite caches per environment; app-state wakeups; clear caches in Settings → Client Storage | src/connection/environment-cache-store.ts, app-state-wakeups.ts, src/persistence/*, features/settings/SettingsClientStorageRouteScreen.tsx |
| Push notifications **[core]** | Alerts when agents finish/fail/need input; tap to open thread; muted in foreground | Registers device with relay (APNs/FCM); notification payload routing | src/features/agent-awareness/* |
| Live Activities / Android Live Updates **[common]** | Lock-screen live agent progress | iOS ActivityKit; Android ongoing notifications | src/features/agent-awareness/agentLiveActivity*.ts, androidNotifications.ts |
| Widgets **[common]** | Agent Activity widget, Subscription Usage widget, agent-built Custom Home Screen widgets (preview) | expo-widgets; timelines published from app | src/widgets/*, modules/<cli>-widget-expiry |
| Share extension **[common]** | Share images/files/text from other apps into a thread draft | Share extension + incoming share inbox | src/features/sharing/*, plugins/withShareExtensionDisplayName.cjs |
| Quick actions & keyboard **[niche]** | Home-screen shortcuts to recent threads; iPad hardware keyboard shortcuts + command palette | expo-quick-actions; key command native module | src/features/shortcuts/*, src/features/keyboard/* |
| Full client parity **[core]** | Thread list (swipe archive/snooze, filters, search), composer with native editor, PRs/issues/review diffs, files, terminal (libghostty), browser stream & "Open on this device" tunnel, workflows, usage, scheduled tasks, settings incl. environments/providers | Shared @ref/client-runtime; many native modules | src/features/{threads,home,pull-requests,issues,review,files,terminal,browser,workflows,usage,settings}/*, modules/* |
| Voice input & read aloud **[common]** | Dictate (on-device / environment / cloud), listen to replies | <cli>-voice-transcription native module | src/features/voice-input/*, src/features/read-aloud/* |
| Host pressure pill **[niche]** | See host memory/disk/CPU trouble, force-stop agents | Reads server pressure diagnostics | src/features/home/HostPressurePill.tsx |
| Adaptive layout **[common]** | iPad/foldable split columns, inspector panes | Native stack/columns | src/features/layout/*, src/native/* |
| Diagnostics & crash logs **[niche]** | Settings → Diagnostics: startup crashes from last 7 days; toggle crash reports / connection traces | Axiom traces | src/features/diagnostics/*, src/features/observability/* |

## 8. Mobile Nitro trial (apps/mobile-nitro) **[niche, experimental]**

Trial port of the mobile client to Margelo's Nitro UI (no React Native). Scope: pair/sign-in, thread list + view, composer with dictation & model picker, PRs/issues, usage, notifications, `app://` links, Settings.
- Siri/App Intents & App Shortcuts: Open Thread, Send Message to Agent, Start Chat, Run Scheduled Task, Check Agents — ios/Intents/*
- Native iOS widgets: HomeWidget (interactive), AgentActivityWidget + Live Activity, SubscriptionUsageWidget — ios/ReactNitroWidgets/*
- Share extension — ios/ReactNitroShare/ShareViewController.swift
- Native modules Platform/Voice/Clerk/UIKit/Markdown/ReviewDiff/Highlights/Terminal — Modules/*

## 9. Packaging & distribution **[common]**

- Desktop installers: macOS DMG (Homebrew cask), Windows NSIS (winget/scoop; per-channel names Alpha/Beta/Nightly), Linux AppImage/.deb (+ metainfo), Nix — apps/desktop/resources/*, scripts/build-desktop-artifact.ts
- AUR packages `the reference app-bin` / `the reference app-nightly-bin` repackaging AppImages; release.sh validation — packaging/aur/*
- CLI install scripts (install.sh / install.ps1), `npx <cli>@latest`
- Mobile: EAS builds (dev/preview/production variants), App Store/Play, Android beta APKs — apps/mobile/eas.json, app.config.ts
