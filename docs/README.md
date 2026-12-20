Docs
====

Everything written down about mikage, from the promises it keeps to the pixels
it draws. [AGENTS.md](../AGENTS.md) is the map of the code; this is the map of
the ideas.

```mermaid
flowchart LR
  reference["reference/<br/>what the reference app does"] --> parity["parity.md<br/>where mikage stands"]
  parity --> flows["flows.md<br/>what mikage promises"]
  flows --> tests["tests/ and crates/<br/>proof"]
  design["design/<br/>how it looks"] --> parity
  plans["plans/<br/>where it goes next"] --> flows
```

How does mikage behave?
-----------------------

[**Flows**](flows.md) is the behaviour contract. Every feature has a stable id
such as `thread.create`, the behaviour it guarantees, how to check it by hand,
and the tests that prove it. `bin/flows` fails when a cited test goes missing.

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
[Desktop app](flows.md#desktop-app) ·
[Gaps](flows.md#gaps)

How does it look?
-----------------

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

How close is it to the reference app?
-------------------------------------

The [**parity ledger**](parity.md) measures each surface of the reference app
in a browser and records where mikage matches, falls short or is missing. The
[**reference maps**](reference/README.md) are the source: every feature of the
reference app by area, plus the [gap analysis](reference/gaps.md) that ordered
the work. Where the reference and mikage's design rules disagree, the design
rules win.

[Shell](parity.md#shell) ·
[Sidebar](parity.md#sidebar) ·
[Thread](parity.md#thread) ·
[Composer](parity.md#composer) ·
[Command palette](parity.md#command-palette) ·
[Settings](parity.md#settings) ·
[Diff](parity.md#diff)

Where is it going?
------------------

- [**Ambitions**](plans/ambitions.md): what would make mikage better than the
  reference, ranked, with the five to build next.
- [**Engineering system**](plans/engineering-system.md): the audit behind
  AGENTS.md, the `bin/` checks and the test harness, and the phased plan
  that built them.

Reading paths
-------------

- **New here.** [AGENTS.md](../AGENTS.md), then [the idea](design/README.md#1-the-idea),
  then skim [Threads](flows.md#threads) and [Runs and streaming](flows.md#runs-and-streaming).
- **Changing behaviour.** Find the flow in [flows.md](flows.md), change its
  test first, and update the entry in the same commit.
- **Changing pixels.** Read the component in [the design system](design/README.md#9-components),
  measure the reference, and update its row in [parity.md](parity.md).
- **Choosing what's next.** [Gaps](flows.md#gaps), the "partial" and "missing"
  rows in [parity.md](parity.md), then [ambitions](plans/ambitions.md).
