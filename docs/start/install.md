# Install

mikage runs on macOS and Linux. There is no account to make, and it lives
entirely on your machine.

## On a Mac

Download the `.dmg` from the
[latest release](https://github.com/terror/mikage/releases/latest), open it, and
drag Mikage into Applications. Pick `aarch64` for Apple silicon or `x86_64` for
Intel. You need macOS 13 or later.

The first time you open it, macOS may say it can't check the app. Go to
**System Settings → Privacy & Security** and choose **Open Anyway**.

## On Linux

Download the `.tar.gz` for your machine from the
[latest release](https://github.com/terror/mikage/releases/latest), then unpack
it and start the app:

```sh
mkdir mikage
tar xzf mikage-*.tar.gz -C mikage
./mikage/mikage-desktop
```

## With Homebrew

This builds the app from source, so give it a few minutes:

```sh
brew install terror/tap/mikage
mikage-desktop
```

## Updates

Once a day the app asks GitHub whether a newer release exists, and shows
**Update** at the bottom of the sidebar when one does. The request says nothing
about you or your work. **Settings → About** has the version you are running,
a **Check for updates** button, and a switch to turn the daily check off.

**Download** there opens the new release, which you install the same way as the
first one. If Homebrew installed your copy, About shows the command to run
instead:

```sh
brew upgrade terror/tap/mikage
```

## Just the command line

```sh
cargo install mikage
mikage serve
```

Then, in another terminal, from inside a git repository:

```sh
mikage run "Fix the typo in the README"
```

> [!TIP]
> I don't come with an agent. If you already use one, I'll find it. If not,
> [pick one here](../reference/agents.md).
