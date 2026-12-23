# Housekeeping

Everything mikage keeps is on your machine. **Settings → About** shows the
folder.

## Old logs

Each time an agent runs, it writes a log in that folder, for when something goes
wrong. mikage deletes a log 30 days after its agent stopped. It looks when it
starts and once a day after that, and never touches the log of an agent that is
still running.

Change the number of days, or keep logs forever, with **Delete old logs** in
**Settings → General**. Or from a terminal:

```sh
mikage config set logs.delete-old 14
mikage config set logs.delete-old off
```

To see what the next pass would delete, without deleting anything:

```sh
mikage cleanup --logs
```

It prints each log and its size, then a total, which reads `0 removable, 0 B`
when there is nothing to delete. Run it on the machine where mikage runs, since
it reads the folder itself.

mikage's own log, `serve.log`, is cut back when it passes 10 MB.

## Old copies of your project

Every thread works in its own copy of your project. **Settings → Worktrees** has
the rules for removing the copies you no longer need, and a button to run them
now. From a terminal, this does the same, once a rule is on:

```sh
mikage cleanup
```

## Attached images

A pasted image, and the smaller copy of a large one, is kept in the same folder.
When the app starts, it removes the ones that no message and no draft uses any
more.
