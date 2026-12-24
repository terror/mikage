# When an agent needs you

Agents can ask before they run a command or change a file. The thread waits, and
that step doesn't happen until you answer.

1. Someone is waiting for you. Open **Inbox**, at the top of the sidebar.
   <!-- until: inbox -->
2. Read what it wants to run, then press **Approve**. <!-- until: resolve -->
3. Now open any thread from the sidebar. <!-- until: thread -->
4. Press **Supervised**, below the message box. That's how much this agent may
   do without asking. Pick another. <!-- until: configure -->
5. That's all there is to it. You decide how often you're asked.

## Your answers

| Answer | Key | What happens |
| --- | --- | --- |
| Approve | <kbd>↩</kbd> | It happens, this once |
| Always allow | <kbd>⌘</kbd> <kbd>↩</kbd> | It stops asking about this for the session |
| Decline | <kbd>⌘</kbd> <kbd>⌫</kbd> | It doesn't happen |

You can also just type. Sending a message says no, and tells the agent what to
do instead. The keys leave you alone while you're typing.

## Get asked less

| Permission | The agent |
| --- | --- |
| Supervised | Asks before commands and file changes |
| Auto-accept edits | Edits freely, asks before other actions |
| Auto | Approves routine actions, asks about the rest |
| Full access | Never asks |

Not every agent has all four.

An agent can settle, snooze, archive, delete or fork its own thread and the
threads it started, the forks it made included, not the others in your project.
Full access lifts that too.

An agent can have at most four of its forks open in each thread, even with full
access. It has to settle one before it makes another. Your own forks don't
count.

An agent in plan mode can't commit, push or open a pull request. Nor can Codex
in **Supervised**, which is its read-only mode.

## Hear about it

mikage can tell you when a thread needs an answer, finishes, fails or runs into
a usage limit. Open **Settings → General** and set **Thread notifications**:

| Choice | What you get |
| --- | --- |
| Off | Nothing. This is how it starts |
| Notifications only | A system notification, while mikage isn't the window in front |
| Sound only | A sound, every time |
| Notifications with sound | Both |

Click a notification to go to its thread. Finishing has one sound and
everything else another.

The first time you pick notifications, your system asks whether to allow them.
If it says no, the setting stays as it was: allow mikage in your system's
notification settings, then pick again. Sound needs no permission, and still
works where the system can't show notifications at all.

The choice is for this computer only. Whatever it is, the Dock icon counts the
threads waiting for an approval.

> [!TIP]
> Lost track of who's waiting? Press <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>A</kbd> and
> I'll take you to them.
