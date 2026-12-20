Vision
======

mikage is a native control plane for coding agents. It runs the agents you
already use (Claude Code, Codex, pi and any ACP harness) in isolated git
worktrees, records everything they do in one event log, and gives you a fast
desktop app and a CLI to direct, review and unblock them.

Why it exists
-------------

Agents now write most of the code. The person's job moves from typing to
deciding: which work to start, which question to answer, which change to
accept. That job is about attention, and attention does not scale by opening
more terminals. mikage exists to make running many agents at once feel calm:
you see what needs you, you answer it, you review what changed, and you move on.

Principles
----------

1. **The log is the truth.** Every change is an `Event` committed to one
   SQLite log. The app, the server and the tests project it with the same pure
   `State::apply`, so any client can rebuild any moment, and stored data
   migrates forward with every release instead of being thrown away.
2. **Harnesses own their tool loop.** mikage does not reimplement agents. It
   runs each harness unchanged, speaks its native protocol at the edge, and adds
   capabilities only as MCP tools with a token per session.
3. **Isolated by default.** Every thread gets its own worktree and branch, and
   every run a checkpoint. Nothing touches your checkout until you commit, and
   any run can be rewound.
4. **Agents are operators too.** What a person can do in the app, an agent can
   do through MCP tools and the CLI: start threads, delegate, message, wait.
5. **Native and fast.** One Rust binary holds the server, the store and the
   drivers. The app is a GPU-rendered function of `State` that also runs on the
   web and renders headlessly for tests and screenshots.
6. **Quiet until it matters.** Ink instead of colour, status told by shape and
   a word, and a `Now` inbox that orders threads by what needs you. See the
   [design system](design/README.md).
7. **Proof over promises.** Every behaviour is a flow in [flows.md](flows.md)
   with the tests that prove it. Tests are deterministic: they wait on events,
   never on time.

Parity, then beyond
-------------------

The reference app sets the floor: mikage aims to do everything it does, and the
[spec](spec/README.md) records exactly what that is. Where its styling and
mikage's design rules disagree, the design rules win. Past parity, mikage leans
on what its architecture makes cheap: prompt blame, a timeline scrubber, forks
from any moment and verified delegation. They are ranked in
[ideas](ideas.md).

What mikage is not
------------------

- **Not an agent.** It never runs a model or a tool loop of its own.
- **Not a service.** Everything runs on machines you own. No account, relay or
  cloud is needed to use it.
- **Not a theme engine.** One ink palette in light and dark, chosen with care.
- **Not backwards compatible.** It has no users yet, so the protocol and the
  app change freely. Only stored data is migrated forward.
