## mikage

**mikage** is a native control plane for coding agents.

![The mikage desktop app: a sidebar of agent threads, one working, one waiting for approval and others finished, beside a transcript with an expanded edit and the diff panel](www/public/media/readme.png)

### Installation

Pre-built archives for macOS and Linux are attached to each
[release](https://github.com/terror/mikage/releases). Each holds the desktop
app, `mikage-ui`, and the `mikage` binary that it starts the server with. Keep
the two in the same directory and run `mikage-ui`.

The `mikage` command-line client and server can also be installed with
[cargo](https://doc.rust-lang.org/cargo/index.html):

```bash
cargo install mikage
```
