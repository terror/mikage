# Read the code

The panel on the right shows what a thread changed, and any file in its copy of
your project. A terminal opens under the conversation. All of it belongs to the
thread you have open.

## The changes

Press <kbd>⌘</kbd> <kbd>D</kbd>, or **Changes** in the details. Each changed
file is a row, and clicking one opens its changes. The bar above them chooses
what you see:

- **Changes**, everything the thread has done; **Uncommitted**; **Latest
  turn**; or one earlier turn.
- Stacked or split, with long lines wrapped or not, and with changes that are
  only spaces shown or left out.
- **Hide test files** appears when the thread touched tests, and takes tests
  and their data out of the list.
- **Show file tree** puts the changed files in a tree beside them. Click a file
  there to jump to it.

Click in the panel and press <kbd>⌘</kbd> <kbd>F</kbd> to find in the changes.
<kbd>↩</kbd> goes to the next match and <kbd>⇧</kbd> <kbd>↩</kbd> to the one
before.

On a file's row, click the path to open the file in your editor, or the button
beside it to copy the path. Right-click for the rest: reveal it in Finder, or
copy the full path.

## Any file

Press <kbd>⌘</kbd> <kbd>P</kbd> and type part of a name. The file opens in the
panel, in a tab beside the changes, with line numbers and colours. You can read
it there but not edit it.

- A Markdown file can be shown as it reads, not only as it is written.
- The bar above the file copies its path, wraps long lines, and opens the file
  in your editor at the line you are looking at.
- Comment on a line the way you do in the changes: press its number. The comment
  goes with your next message.
- A very large file shows its start, and one that isn't text has no preview.

A link to a file in a reply opens your editor. To read it here instead,
right-click the link and choose **View in mikage**.

## Your editor

When a reply names a line, like `src/main.rs:120`, the link opens your editor
at that line. So does a path in the terminal.

mikage finds the editors you have installed, among them Cursor, VS Code, Zed,
the JetBrains editors and Xcode, and uses the first until you choose another.
Choose in **Settings → General**, or beside **Open in** in the details. With
none of them, it shows the file in Finder.

## The terminal

Press <kbd>⌘</kbd> <kbd>J</kbd> for a terminal in the thread's copy of your
project. It stays open, with whatever is running in it, while you look at other
threads.

- <kbd>⌘</kbd> <kbd>F</kbd> finds in what the terminal has printed, the newest
  match first.
- Click a web address to open it, or a path to open the file in your editor.
- Select some output, right-click and choose **Add to chat** to put it in your
  next message.
- <kbd>⌘</kbd> <kbd>D</kbd> splits the terminal, and <kbd>⌘</kbd> <kbd>N</kbd>
  opens another. [Shortcuts](../reference/shortcuts.md) has them all.
