Docs
====

| Path | What it is |
| --- | --- |
| [design/README.md](design/README.md) | The design system: tokens, type, colour, components and how views use them |
| [design/tokens.json](design/tokens.json) | Design tokens, the source of truth the UI theme is built from |
| [parity.md](parity.md) | Surface-by-surface ledger of the desktop app against the reference app |
| [flows.md](flows.md) | Every feature and end-to-end flow, its guaranteed behaviour, how to verify it, and which tests cover it |
| [ambitions.md](ambitions.md) | Ideas beyond parity that mikage's architecture makes cheap |
| [reference/](reference/) | Feature maps of the reference app by area, and the gap analysis against mikage |

Verification
------------

- `just ci` runs unit tests, the server and CLI end-to-end tests, clippy and
  formatting.
- `just e2e` builds the desktop app and drives it headlessly against a real
  server.
