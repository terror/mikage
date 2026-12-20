Docs
====

mikage is a native control plane for coding agents. It runs the agents you
already use in isolated git worktrees, records everything they do in one event
log, and gives you a desktop app and a CLI to direct, review and unblock them.
[AGENTS.md](../AGENTS.md) is the map of the code; this is the map of the ideas.

Contents
--------

Read in this order the first time.

| Doc | Answers |
| --- | --- |
| [Vision](vision.md) | Why does mikage exist, and what will it never be? |
| [Architecture](architecture.md) | How do the server, log, harnesses and app fit together? |
| [Flows](flows.md) | What does mikage do today, and which tests prove it? |
| [Design](design/README.md) | How does it look, move and speak? |
| [Spec](spec/README.md) | What does the reference app do, feature by feature? |
| [Parity](parity.md) | Where does mikage stand against each of those features? |
| [Roadmap](roadmap.md) | What gets built next, in what order, and what is left out? |
| [Configuration](configuration.md) | Where do settings live, and how do people, the CLI and agents change them? |
| [Ideas](ideas.md) | What would make mikage better than the reference app? |
| [Engineering](engineering.md) | Why the checks, tests and budgets in AGENTS.md are what they are. |

```mermaid
flowchart LR
  vision["vision.md<br/>why"] --> flows["flows.md<br/>what it promises"]
  spec["spec/<br/>what the reference does"] --> parity["parity.md<br/>where mikage stands"]
  parity --> roadmap["roadmap.md<br/>what comes next"]
  roadmap --> flows
  flows --> tests["tests/ and crates/<br/>proof"]
  design["design/<br/>how it looks"] --> flows
  ideas["ideas.md<br/>beyond parity"] --> roadmap
```

Flows
-----

[**Flows**](flows.md) is the behaviour contract. Every feature has a stable id
such as `thread.create`, the behaviour it guarantees, how to check it by hand,
and the tests that prove it. A commit that renames or removes a cited test
updates the citation.

[Server and storage](flows.md#server-and-storage) ·
[Command line](flows.md#command-line) ·
[Projects](flows.md#projects) ·
[Threads](flows.md#threads) ·
[Runs and streaming](flows.md#runs-and-streaming) ·
[Harnesses and models](flows.md#harnesses-and-models) ·
[Approvals and questions](flows.md#approvals-and-questions) ·
[Delegation and tasks](flows.md#delegation-and-tasks) ·
[MCP tools](flows.md#mcp-tools) ·
[Worktrees and diffs](flows.md#worktrees-and-diffs) ·
[Desktop app](flows.md#desktop-app)

Design
------

The [**design system**](design/README.md) is the guide every pixel follows: ink
instead of colour, one reading column, status told by shape and a word. Its
numbers live in [tokens.json](design/tokens.json), which the app's theme is
built from.

[The idea](design/README.md#1-the-idea) ·
[Principles](design/README.md#2-principles) ·
[Voice](design/README.md#3-voice) ·
[Colour](design/README.md#4-colour) ·
[Type](design/README.md#5-type) ·
[Layout](design/README.md#7-layout) ·
[Status](design/README.md#8-status-vocabulary) ·
[Components](design/README.md#9-components) ·
[Screens](design/README.md#10-screens) ·
[Motion](design/README.md#11-motion) ·
[Keyboard](design/README.md#12-keyboard) ·
[Rust mapping](design/README.md#16-rust-mapping)

Spec, parity and roadmap
------------------------

The [**spec**](spec/README.md) records every feature of the reference app by
area, as it stood at v0.1.17. [**Parity**](parity.md) gives each of those
features one line: done, partial, missing, different or n/a, with the evidence.
The [**roadmap**](roadmap.md) orders the gaps into milestones. Where the
reference and mikage's design rules disagree, the design rules win.

[Navigation](parity.md#navigation) ·
[Composer](parity.md#composer) ·
[Transcript](parity.md#transcript) ·
[Providers](parity.md#providers) ·
[Git](parity.md#git) ·
[Panels](parity.md#panels) ·
[Settings](parity.md#settings) ·
[Platform](parity.md#platform)

Reading paths
-------------

- **New here.** [Vision](vision.md), [architecture](architecture.md) and
  [AGENTS.md](../AGENTS.md), then skim [Threads](flows.md#threads) and
  [Runs and streaming](flows.md#runs-and-streaming).
- **Changing behaviour.** Find the flow in [flows.md](flows.md), change its
  test first, and update the entry in the same commit.
- **Building a feature.** Find its line in [parity.md](parity.md) and its
  milestone in the [roadmap](roadmap.md), read the matching section of the
  [spec](spec/README.md), then add or change its flow. Update the parity line
  in the same commit.
- **Changing pixels.** Read the component in [the design system](design/README.md#9-components),
  check the spec, and update the line in [parity.md](parity.md).
- **Choosing what's next.** The first unfinished milestone in the
  [roadmap](roadmap.md), its [coverage debt](roadmap.md#coverage-debt), then
  [ideas](ideas.md).
