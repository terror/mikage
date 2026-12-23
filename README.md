## mikage

**mikage** is a native control plane for coding agents.

![The mikage desktop app: a sidebar of agent threads, one working, one waiting for approval and others finished, beside a transcript with an expanded edit and the diff panel](www/public/media/readme.png)

## Installation

`mikage` should run on Linux and MacOS.

The easiest way to install it is by using
[cargo](https://doc.rust-lang.org/cargo/index.html), the Rust package manager:

```bash
cargo install mikage
```

This installs the `mikage` CLI and server. Homebrew and the pre-built binaries
also include the desktop app.

Otherwise, see below for the complete package list:

#### Cross-platform

<table>
  <thead>
    <tr>
      <th>Package Manager</th>
      <th>Package</th>
      <th>Command</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><a href=https://www.rust-lang.org>Cargo</a></td>
      <td><a href=https://crates.io/crates/mikage>mikage</a></td>
      <td><code>cargo install mikage</code></td>
    </tr>
  </tbody>
</table>

#### MacOS

<table>
  <thead>
    <tr>
      <th>Package Manager</th>
      <th>Package</th>
      <th>Command</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><a href=https://brew.sh>Homebrew</a></td>
      <td><a href=https://github.com/terror/homebrew-tap>terror/tap/mikage</a></td>
      <td><code>brew install terror/tap/mikage</code></td>
    </tr>
  </tbody>
</table>

### Pre-built binaries

Pre-built binaries for Linux and MacOS, including the desktop app, can be found
on [the releases page](https://github.com/terror/mikage/releases).

## Prior Art

This project was inspired by tools like [t3code](https://github.com/pingdotgg/t3code) and [pi](https://github.com/earendil-works/pi).
