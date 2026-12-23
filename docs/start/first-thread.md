# Your first thread

A thread is one conversation with one agent. Here is a whole one, start to
finish.

1. Press **New thread**, at the top of the sidebar. <!-- until: project -->
2. Ask for something. Try “Add a shortcut that hides the sidebar”, then press
   <kbd>↩</kbd>. <!-- until: create -->
3. Watch it work. It will stop and ask before it runs the tests. When it does,
   press **Approve**. <!-- until: resolve -->
4. Let it finish, then press **Commit, push & PR**, in the details on the right.
   <!-- until: commit -->
5. That's the whole loop: ask, answer, keep. Now try it on something of yours.

## On your own project

Before you have a project, mikage lists your agents and says which are ready.
One that is signed out has **Sign in** beside it, or the command to run in a
terminal. Under them are three ways to bring a project in. Later, <kbd>⌘</kbd>
<kbd>O</kbd> offers the same three:

- **Open folder…** takes a git repository you already have, with at least one
  commit. Dropping a folder on the window does the same.
- **Clone from URL** asks for a Git URL and where to put it, then fetches it
  while you do something else. A row at the top of the window shows how far
  along it is, with **Cancel**, and says so if it fails. It clones over https,
  ssh or git into a folder that is new or empty. It can't stop to ask for a
  password, so a private repository needs a key or a login git already has.
- **New project** asks for a name and a place, and starts an empty repository
  there.

No project in mind? Press <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>N</kbd> to start
without one.

Every thread gets its own copy of your project, on its own branch. Agents can't
trip over each other, or over you. The copy starts from the newest commit of
your branch's remote, so a checkout that has fallen behind doesn't hand the
agent old code. The branch is named after your first message, like
`mikage/fix-the-login-test`. You can change both under **Settings → Worktrees**.

Would you rather have it work on the files you have open? Press **New worktree**,
under the message box, and pick **Current checkout**.

## While it gets ready

Making that copy takes a moment. Until it is ready the thread shows each step as
it happens: fetching your branch, checking out the files, then any setup
commands your project has, with the last lines the running one printed. Your
message waits, and goes to the agent when the copy is ready.

**Cancel** stops it, and a step that fails shows its error. Either way the
thread stays. Press **Retry** on your message, or send another, and mikage sets
the copy up again first.

To run commands in every new copy, such as installing what the project needs,
list them in a `mikage.toml` at the top of your repository and commit it:

```toml
setup = ["npm install"]
```

They run in order, and the first one that fails stops the rest.

## While it works

You don't have to wait your turn. Type a message and press <kbd>↩</kbd> to
steer the agent right away, or <kbd>⌘</kbd> <kbd>↩</kbd> to line it up for
later. <kbd>Esc</kbd> stops it.

Messages you lined up wait above the message box. Point at one to move it up or
down, or press **Send now** to stop waiting and steer the agent with it. You can
also change one or take it out: <kbd>⌥</kbd> <kbd>↑</kbd> brings the last one
back into the message box.

## Show it something

Press the paperclip in the message box, drop files on it, or paste them. Images
and videos show as thumbnails you can click to look at. Other files are listed
by name.

| You can attach | Up to |
| --- | --- |
| Files in one message | 100 |
| An image | 10 MB |
| All the images in one message | 80 MB |
| Any other file | 2 GB |

A large image goes as a smaller copy, so a photo or a screenshot usually fits.
When a file doesn't, mikage leaves it out and says which limit it ran into.

A long paste is attached as a file instead of filling the message box. Press
<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>V</kbd> to paste it as text anyway.

> [!TIP]
> Type `@` to point at a file and `/` to see what your agent can do.
