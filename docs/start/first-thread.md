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

Press <kbd>⌘</kbd> <kbd>O</kbd> and say where the project comes from. **Open
folder…** takes a git repository you already have, with at least one commit.
**Clone from URL** fetches one over https, ssh or git, and **New project**
starts an empty one. No project in mind? Press <kbd>⌥</kbd> <kbd>⌘</kbd>
<kbd>N</kbd> to start without one.

Every thread gets its own copy of your project, on its own branch. Agents can't
trip over each other, or over you. The copy starts from the newest commit of
your branch's remote, so a checkout that has fallen behind doesn't hand the
agent old code. The branch is named after your first message, like
`mikage/fix-the-login-test`. You can change both under **Settings → Worktrees**.

Would you rather have it work on the files you have open? Press **New worktree**,
under the message box, and pick **Current checkout**.

## While it works

You don't have to wait your turn. Type a message and press <kbd>↩</kbd> to
steer the agent right away, or <kbd>⌘</kbd> <kbd>↩</kbd> to line it up for
later. <kbd>Esc</kbd> stops it.

Messages you lined up wait above the message box. Point at one to move it up or
down, or press **Send now** to stop waiting and steer the agent with it.

> [!TIP]
> Type `@` to point at a file and `/` to see what your agent can do.
