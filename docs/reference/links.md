# Links

A `mikage://` link opens the app at a thread, or with a prompt waiting in the
message box. Keep one in a note, a ticket or a script. Links open on a Mac with
the Mikage app installed.

## To a thread

```
mikage://threads/ID
```

You don't have to write these. Choose **Copy link** from a thread's menu, or
find it under <kbd>⌘</kbd> <kbd>K</kbd>.

## To a new prompt

```
mikage://new?prompt=Fix+the+login+test
```

This opens a new thread in the project you are in, with the prompt in the
message box. To name another project you have added, end the link with
`&project=NAME`.

Write a space as `+` and encode other characters the way web addresses do. A
prompt can be 8,000 characters long.

## What a link can't do

A link only fills in the message box. It never sends the message, starts an
agent, adds a project or changes a setting. That part is always yours.

- Above the message box, mikage says **Prompt added from a link. Read it before
  you send.** Do read it: anyone can write a link.
- If you were already writing something there, mikage keeps it and asks whether
  to replace it.
- Characters that don't show on screen are taken out of the prompt, and mikage
  tells you when it removed some.
- A link it can't use, such as one to a thread or a project you don't have, is
  dropped, and mikage says why.
