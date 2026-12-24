# Shortcuts

If you only learn one, make it <kbd>⌘</kbd> <kbd>K</kbd>. It finds everything
else.

## Get around

| Do this | Press |
| --- | --- |
| Search commands, projects, threads and messages | <kbd>⌘</kbd> <kbd>K</kbd> |
| Go to what needs you | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>A</kbd> |
| Open the inbox | <kbd>⌘</kbd> <kbd>I</kbd> |
| Go to a file in the thread's worktree | <kbd>⌘</kbd> <kbd>P</kbd> |
| Open one of the first nine threads | <kbd>⌘</kbd> <kbd>1</kbd> to <kbd>9</kbd> |
| Go back, go forward | <kbd>⌘</kbd> <kbd>[</kbd>, <kbd>⌘</kbd> <kbd>]</kbd> |
| Previous thread, next thread | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>[</kbd>, <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>]</kbd> |
| Open usage | <kbd>⌘</kbd> <kbd>U</kbd> |
| Open settings | <kbd>⌘</kbd> <kbd>,</kbd> |

Hold <kbd>⌘</kbd> for a moment and the first nine threads show their numbers.
Back and forward go through the threads and pages you had open; previous and
next follow the order of the sidebar.

In the sidebar, <kbd>Tab</kbd> reaches the thread list. <kbd>↑</kbd> and
<kbd>↓</kbd> move between threads without opening them, <kbd>↩</kbd> or
<kbd>Space</kbd> opens the one in the ring, <kbd>F2</kbd> renames it, and
<kbd>⇧</kbd> <kbd>F10</kbd> opens its menu.

To act on several threads at once, <kbd>⌘</kbd>-click each one, or
<kbd>⇧</kbd>-click the last of a run; <kbd>⇧</kbd> <kbd>↑</kbd> and
<kbd>⇧</kbd> <kbd>↓</kbd> do the same from the ring. Pin, snooze, settle,
archive or delete them all from the bar under the list or from the menu on any
of them. <kbd>Esc</kbd> lets them go.

## Threads

| Do this | Press |
| --- | --- |
| New thread | <kbd>⌘</kbd> <kbd>N</kbd> or <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>N</kbd> |
| New thread without a project | <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>N</kbd> |
| Add a project | <kbd>⌘</kbd> <kbd>O</kbd> |
| Rename a thread | <kbd>F2</kbd> |
| Pin a thread | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>P</kbd> |
| Settle a thread | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>S</kbd> |
| Use the suggested message | <kbd>Tab</kbd> |
| Paste a long text as text, not as a file | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>V</kbd> |
| Undo a snooze, an archive or an unpin | <kbd>⌘</kbd> <kbd>Z</kbd> |
| Stop the agent | <kbd>Esc</kbd> |
| Bring back the last message you lined up | <kbd>⌥</kbd> <kbd>↑</kbd> |
| Find in a thread, or in the changes or a terminal once you click in them | <kbd>⌘</kbd> <kbd>F</kbd> |
| Next match, previous match | <kbd>⌘</kbd> <kbd>G</kbd>, <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>G</kbd> |
| Copy a thread | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>C</kbd> |
| Retry a failed run | <kbd>⌘</kbd> <kbd>R</kbd> |

## Panels

| Do this | Press |
| --- | --- |
| Changes | <kbd>⌘</kbd> <kbd>D</kbd> |
| Terminal | <kbd>⌘</kbd> <kbd>J</kbd> |
| Sidebar | <kbd>⌘</kbd> <kbd>B</kbd> |

Once you click in a terminal, these go to it instead:

| Do this | Press |
| --- | --- |
| Split side by side | <kbd>⌘</kbd> <kbd>D</kbd> |
| Split stacked | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>D</kbd> |
| New terminal | <kbd>⌘</kbd> <kbd>N</kbd> |
| Close the terminal | <kbd>⌘</kbd> <kbd>W</kbd> |

## Looks

| Do this | Press |
| --- | --- |
| Change theme | <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>A</kbd> |
| Change appearance: light, dark or the system's | <kbd>⌥</kbd> <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>A</kbd> |

## Text size

| Do this | Press |
| --- | --- |
| Larger | <kbd>⌘</kbd> <kbd>=</kbd> or <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>=</kbd> |
| Smaller | <kbd>⌘</kbd> <kbd>-</kbd> |
| Actual size | <kbd>⌘</kbd> <kbd>0</kbd> |

Everything in the window scales, the changes and the terminal too, from 80% to
150%. The size is also in Settings, under Appearance, and mikage remembers it.

On macOS every command is also in the menu bar, with its shortcut beside it.

## In the message box

Type `/` to see the commands you can send instead of a message. mikage's own
come first, then the agent's.

| Type | To |
| --- | --- |
| `/model NAME` | Switch response model for this thread |
| `/side QUESTION` | Ask a side question in a new side chat |
| `/btw QUESTION` | Same as /side |
| `/fork` | Fork from the last response |
| `/clear` | Start a fresh session; earlier messages stay visible |

- `/model` alone opens the list of models. With a name it picks the model that
  matches, and opens the list on that search when several do.
- The others need a thread with a message in it, and `/fork` a reply that has
  finished. A side chat's pane has no `/side` or `/btw`.
- An agent that brings its own `/model` keeps it: the list shows both, and a
  `/model` you send as a message goes to the agent.

## Make them yours

These are the defaults. To change one, open Settings, choose Keybindings, click
the shortcut and press the keys you want instead. <kbd>esc</kbd> cancels.

- If another command already has those keys, mikage says which one and offers
  to replace it. The other command is left without a shortcut.
- The ⋯ menu on a row resets it to its default or removes its shortcut. Reset
  all brings every default back.
- A shortcut is <kbd>⌘</kbd> with a letter, digit or symbol, and any of
  <kbd>⌃</kbd>, <kbd>⌥</kbd> and <kbd>⇧</kbd>, or a function key such as
  <kbd>F2</kbd>, alone or with <kbd>⌥</kbd> or <kbd>⇧</kbd>. Keys macOS keeps
  for itself, like <kbd>⌘</kbd> <kbd>Q</kbd>, the editing keys, like
  <kbd>⌘</kbd> <kbd>C</kbd>, and a few of mikage's own, like
  <kbd>⌘</kbd> <kbd>1</kbd> and <kbd>⌘</kbd> <kbd>G</kbd>, stay as they are.

Your changes are saved in `keybindings.json`, and the Keybindings page says
where. The file holds only what you changed: a command and its shortcut, or
`null` for none. `mod` is <kbd>⌘</kbd>; a function key is written without it,
as in `shift+f2`.

```json
{
  "toggle-sidebar": "mod+shift+b",
  "open-usage": null
}
```

Hover a command's name on the Keybindings page to see what the file calls it.
mikage reads the file when it starts. An entry it cannot use is listed at the
top of the page, and that command keeps its default.
