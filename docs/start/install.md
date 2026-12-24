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

On a Mac, Homebrew installs the same app into Applications and puts the
`mikage` command on your path:

```sh
brew install terror/tap/mikage
```

macOS asks about the app the first time you open it, as above.

## Updates

Once a day the app asks GitHub whether a newer release exists, and shows
**Update** at the bottom of the sidebar when one does. The request says nothing
about you or your work: not your version, not your machine, not an account.
**Settings → About** has the version you are running and a **Check for updates**
button. Turn **Check for updates automatically** off there to stop the daily
check; the button still works. When a check fails, About says so and the app
tries again after an hour.

mikage never installs an update by itself. On a Mac, a copy you dragged out of
the disk image can install one when you ask: **Update** in About downloads the
new release and checks it against a key built into the app, and **Restart to
update** switches to it. Conversations that are running stop when it restarts,
and it asks first. This works from the release after 0.6.0 on; 0.6.0 and older
copies open the release page instead, as does a copy that sits where it cannot
be replaced, such as one opened straight from the disk image.

On Linux, **Download** in About opens the new release, which you install the
same way as the first one. If Homebrew or Cargo installed your copy, About
shows the command to run instead, with a button that copies it:

```sh
brew upgrade terror/tap/mikage
```

About also opens this documentation, the changelog and the releases page, and
shows where mikage keeps its data and its settings.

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
