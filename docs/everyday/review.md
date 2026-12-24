# Look over the work

Nothing an agent does reaches your own files until you say so.

1. Open **Fix og images on Safari** from the sidebar. It's finished.
   <!-- until: thread -->
2. Press **Changes**, in the details on the right, to see what it did.
   <!-- until: diff -->
3. Click the arrow beside a file to read its changes. Then close the panel, with
   the button at its top right, and press **Commit, push & PR**.
   <!-- until: commit -->
4. You're done with this one, so settle it: point at the thread in the sidebar
   and press the check mark. <!-- until: close-thread -->
5. Read, keep, settle. A tidy sidebar is a calm sidebar.

The panel can do more than list files: [Read the code](code.md) has the rest.

## Keep it

**Commit** saves the changes on the thread's own branch. If your project has a
remote, the same button can push them and open a pull request. Leave the message
empty and mikage writes one for you.

The arrow beside it has more. **Commit…** shows the changed files and the message
first: untick a file to leave it out, and it stays uncommitted. **Push** sends
the commits you have without making
a new one, and **Pull** brings in what the remote has when that needs no merge.
The branch's row counts the commits you are ahead of and behind the remote, such
as ↑2 ↓1, and an action that can't run says why.

Click the branch's row to move the thread to another branch, or type a new name
to start one from where you are. **Commit on new branch** does both at once.
You can switch once the agent has finished its turn, and mikage never deletes a
branch you chose or made.

A thread in your current checkout commits every changed file there, yours too, to
the branch you're on. If that's your main branch, mikage asks first.

Pull requests go through GitHub's [`gh`](https://cli.github.com) tool, so
install it and sign in first. Once one is open, the thread's details show
whether it is open, a draft, merged or closed, how its checks are doing and
where its review stands.

## Say what's next

When a turn ends, the message box may suggest what to ask next. Press
<kbd>Tab</kbd> to use it, or type over it. You can turn this off in **Settings →
Threads**.

## Change your mind

- **Comment on a line**, in the changes, by pressing its number. Drag to pick
  several lines. Your comments wait above the message box and go with your next
  message.
- **Edit from here**, on any message you sent, takes the thread back to that
  point. Your files can go back too.
- **Fork from this response**, on any finished reply, starts a second thread from
  there. The first stays as it was. `/fork`, typed as a message, forks from the
  last reply.
- **`/side`**, followed by a question, opens a side chat next to the thread. It
  knows the conversation so far and answers while the agent keeps working, and
  nothing you ask there is added to the thread. `/btw` does the same. In the
  side chat, `/model`, `/fork` and `/clear` act on the side chat only.
- **`/clear`**, typed as a message, makes the agent forget the conversation. Your
  next message starts fresh, and you can still read everything above it.

## Settle it

<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>S</kbd> settles a thread and puts it away. Send it
another message whenever you like and it comes right back.

To settle several at once, <kbd>⌘</kbd>-click or <kbd>⇧</kbd>-click them in the
sidebar and press the check mark in the bar that appears under the list.

Threads you haven't used for 7 days settle by themselves. Change the number of
days, or turn it off, in **Settings → Threads**.

Not done, only not now? [Keep the sidebar calm](triage.md) has snooze, archive
and the rest.
