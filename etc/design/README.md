# mikage design system

This is the guide every change to the mikage desktop app follows. It covers what the app
should feel like, the exact numbers, every component, and how all of it maps to Rust in
`crates/mikage-ui`.

- **Tokens:** `etc/design/tokens.json` is the source of truth for colour, type, spacing, radius,
  shadow and motion. The Rust constants in `crates/mikage-ui/src/theme/` mirror it one to one, and a unit test
  keeps them in sync (see [Rust mapping](#16-rust-mapping)).
- **Units:** every size here is in points (Rune logical units), written `px` in `tokens.json`.
- **Names:** components refer to tokens by name (`ink.secondary`, `space-3`, `radius-lg`).
  Never write a raw hex value or a magic number in view code.
- **Rune status marks:** **[ok]** exists at the pinned Rune rev, **[helper]** compose it in
  `mikage-ui` from existing parts, **[verify]** spike it in a scene before relying on it,
  **[protocol]** needs data `mikage-protocol` does not carry yet. Every **[verify]** and
  **[protocol]** item has a fallback written next to it; ship the fallback first.

## Contents

1. [The idea](#1-the-idea)
2. [Principles](#2-principles)
3. [Voice](#3-voice)
4. [Colour](#4-colour)
5. [Type](#5-type)
6. [Space, radius, lines and depth](#6-space-radius-lines-and-depth)
7. [Layout](#7-layout)
8. [Status vocabulary](#8-status-vocabulary)
9. [Components](#9-components)
10. [Screens](#10-screens)
11. [Motion](#11-motion)
12. [Keyboard](#12-keyboard)
13. [Accessibility](#13-accessibility)
14. [Do and don't](#14-do-and-dont)
15. [Protocol needs](#15-protocol-needs)
16. [Rust mapping](#16-rust-mapping)
17. [How this system was chosen](#17-how-this-system-was-chosen)
18. [Parity and divergences](#18-parity-and-divergences)

---

## 1. The idea

mikage reads like a calm conversation and works like a control room.

A single centred column holds the conversation. You speak in a soft grey bubble; the agent
answers on the page in plain prose. Everything the agent *does* (thinking, reading, running,
editing) is a quiet one-line row that shimmers while it is alive, says what happened when it
is done ("Thought for 4s", "Ran 3 commands"), and folds into one receipt ("Worked for 41s")
when the run ends. The composer is a floating card that is always in the same place and is
where you act: send, stop, pick a harness, and answer an approval, which takes the composer's
place until you do.

Around that column sits operator power for running many agents at once: one status vocabulary
told by shape and motion, a sidebar that sorts threads by who needs you, an **Inbox** view that
lists everything working or waiting across projects, and a key for every action, shown next
to the action.

The palette is ink on paper, black and white, with exactly one hue: **blush**, the pink of the
logo's cheeks. In the working UI it means one thing only: *mikage needs you*.

## 2. Principles

1. **The conversation is the product.** One reading column, 644 wide, centred. Nothing
   competes with the text for the middle of the screen.
2. **You speak in a bubble; the agent speaks on the page.** User prompts are right-aligned
   bubbles. Agent answers are flat prose: no bubble, no avatar, no name.
3. **Summary before detail.** Thoughts and tool calls are single rows in `ink.secondary`.
   While live, the active row shimmers. Once done, each says in one line what happened
   ("Thought for 4s", "Ran 3 commands · 2 reads") and its detail opens under it. When the run
   ends, the rows fold into one line, and the reply stands alone under it.
4. **Your turn is the only loud thing.** Needs you outranks working, which outranks unread,
   which outranks idle. Every list (sidebar, Inbox, toasts, dock badge) sorts and weighs by that
   order.
5. **Motion means working, blush means you.** A turning arc says an agent is working. A blush
   dot in a ring says it is waiting on you. Nothing else moves in a loop and nothing else is pink.
   Every spring lands without a bounce.
6. **Ink, not colour.** Every grey is one ink mixed into one ground. Status is told by shape,
   weight, motion and a word. The only hues: blush for attention, a muted red on the word and
   glyph of a failure. The chrome (sidebar, header, panels, controls, focus rings, selection)
   has no blue. The transcript is content, not chrome: it uses colour where colour carries
   meaning: file links in `link`, tinted diffs and change counts, highlighted code.
7. **Chrome appears when reached for.** Timestamps, copy buttons, chevrons and row menus are
   revealed by hover or focus. At rest, a thread is just text.
8. **Every action has a key, and the key is shown.** Keycaps sit next to the buttons they
   trigger, in menus and in tooltips. Keyboard navigation is instant.
9. **Every state has a word.** Working, waiting for you, failed, stopped, offline: each has a
   short label on screen or in a tooltip, so no state depends on a dot or a colour alone.
10. **One wink per surface.** The ghost logo is the app's personality. It blinks on empty
    states, its eyes are the thinking glyph, and it sleeps when the server is gone. Nothing else
    is cute.

## 3. Voice

mikage talks like a calm colleague: short, plain, specific, lower-key than the work it reports.

- **Sentence case everywhere.** "New thread", "Always allow", never "New Thread". No uppercase
  labels, no letter-spaced caps.
- **Verbs first on buttons.** "Allow once", "Open folder", "Retry", "Stop". Never "OK" or "Yes".
- **Say what will happen, not which tool asked.** An approval reads "Run cargo test in mikage",
  not "Bash tool permission request".
- **Numbers are exact and tabular.** "Worked for 1m 42s", "+12 −3", "waiting 0:34". Elapsed
  formats: `12s`, `1m 04s`, `1h 02m` in prose; `0:41`, `12:07`, `1:02:33` in live timers.
  Relative ages: `now`, `3m`, `2h`, `Tue`, `Dec 3`.
- **No exclamation marks, no apologies, no "Oops".** Errors are one sentence plus one action:
  "Lost connection to the mikage server. Retrying in 4s."
- **No ellipsis on buttons** except ones that open a system dialog ("Open folder…").
  Live labels use a real ellipsis character: "Stopping…".
- **One wink per surface, in the copy, never in the layout.** "All quiet.", "Point me at a
  folder.", "What should we build in mikage?"
- **Names are lowercase as their owners write them:** `mikage`, `claude-code`, `codex`.

Copy for common states:

| State | Where | Copy |
|---|---|---|
| Run working | run header | Working for 41s |
| Run thinking | live row | Thinking |
| Waiting on approval | row tooltip | Waiting for you |
| Stopping | run header | Stopping… |
| Finished run | work summary | Worked for 41s · 9 steps |
| Thought | work row | Thought for 12s (or "Thought" when no time is known) |
| Finished tool calls | summary row | Ran 3 commands · 2 reads, 1 search |
| Steps of a finished run | work-log group row | Changed 1 file, ran 1 command, and performed 1 other action |
| Stopped by user | run footer | Run interrupted · Stopped by user |
| Failed run | failed block | Failed after 0:12 |
| Approval resolved | receipt | Allowed once · Run cargo test |
| Offline | banner | Lost connection to the mikage server. Retrying in 4s. |
| Composer, new thread | placeholder | Describe a task |
| Composer, idle thread | placeholder | Reply |
| Composer, suggested prompt | placeholder | The predicted message |
| Composer, approval waiting | placeholder | Send feedback to decline this request |
| Composer, question with options | placeholder | Choose an option above |
| Composer, text question | placeholder | Type your answer |
| Question asked | transcript row | Input requested |
| Composer, closed thread | placeholder | This thread is closed |
| Composer, offline | placeholder | Offline. Your draft is kept. |
| Inbox, nothing going on | empty state | All quiet. Nothing running, nothing waiting. |

## 4. Colour

Every colour of Ink, the default theme, lives in `tokens.json` under `color.tokens` with a dark
and a light value, and this section describes it. Other themes keep the same tokens and roles but
derive the values from a canvas and an accent (16.3).
Translucent values are 8-digit hex authored for an sRGB blend over the surface beneath.

### 4.1 Grounds and surfaces (the ladder)

| Token | Dark | Light | Use |
|---|---|---|---|
| `bg.sidebar` | #040404 | #f7f7f7 | sidebar and its title bar strip |
| `bg.page` | #000000 | #ffffff | main pane, reading column |
| `surface.recessed` | #050505 | #f7f7f7 | code blocks, command wells, tool output, inspector |
| `surface.float` | #0e0e0e | #ffffff | composer and its approval face, status strip |
| `surface.soft` | #1e1e1e | #f0f0f0 | user bubble, banner |
| `surface.raised` | #1c1c1c | #ffffff | menus, popovers, palette, toasts |

Rules:

- Depth comes from this ladder plus hairline rings. Only floating things cast shadows.
- The sidebar is one step deeper than the page in both themes so the column reads as paper.
- Never put text on pure #000 except in the sidebar, where rows sit on it at `ui` size.

### 4.2 Ink

| Token | Dark | Light | Min contrast on any surface (dark / light) | Use |
|---|---|---|---|---|
| `ink.strong` | #fafafa | #0a0a0a | 16.0 / 16.2 | display, headings, selected title |
| `ink` | #f5f5f5 | #1a1a1a | 15.3 / 14.2 | prose, bubble text, composer |
| `ink.secondary` | #a3a3a3 | #525252 | 6.6 / 6.4 | work rows, labels, sidebar titles at rest, keycap text |
| `ink.tertiary` | #8f8f8f | #636363 | 5.2 / 4.9 | meta, timestamps, placeholders, section headers |
| `ink.disabled` | #4d4d4d | #b3b3b3 | exempt | disabled controls only |

`ink.tertiary` clears 4.5:1 on every ladder surface. It does **not** clear 4.5:1 on a filled
row inside `surface.raised` (menus), so meta inside menus and keycap text everywhere use
`ink.secondary`.

### 4.3 Fills, lines and focus

| Token | Dark | Light | Use |
|---|---|---|---|
| `fill.hover` | #ffffff0d | #0000000a | row, ghost, chip hover |
| `fill.press` | #ffffff17 | #00000014 | pressed |
| `fill.selected` | #ffffff14 | #0000000f | selected sidebar and Inbox row |
| `line` | #ffffff14 | #00000014 | seams, header hairline, fold rule, well rings, rails |
| `line.strong` | #ffffff26 | #00000024 | the ring of every floating surface and outline button |
| `focus` | #ffffff73 | #0000008c | 2pt focus ring, 2pt offset |
| `selection` | #ffffff38 | #00000026 | selected text |
| `keycap` | #ffffff14 | #0000000f | keycap fill |
| `scrim` | #000000a6 | #00000040 | behind palette and dialogs |

### 4.4 Primary

The primary colour is ink itself: a light fill with a dark glyph in dark mode, a dark fill
with a light glyph in light mode.

| Token | Dark | Light |
|---|---|---|
| `primary` | #f0f0f0 | #111111 |
| `primary.hover` | #ffffff | #000000 |
| `primary.press` | #d4d4d4 | #333333 |
| `on-primary` | #0a0a0a | #ffffff |

One primary button per surface. The send button counts as the composer's primary.

### 4.5 Meaning colours

| Token | Dark | Light | Means | Allowed on |
|---|---|---|---|---|
| `blush` | #ff8fa3 | #b52d57 | mikage needs you | needs-you glyph, approval dot, needs-you toast dot, jump button dot, Inbox count pill |
| `blush.wash` | #ff8fa314 | #b52d570d | (same) | approval top wash, Inbox count pill fill |
| `danger` | #f07a72 | #b8352d | something failed | the word "Failed", the failure cross, destructive menu items |
| `danger.wash` | #f07a7214 | #b8352d0f | (same) | failed-run block, destructive hover |
| `link` | #0d9ab4 | #0a7c91 | a file you can open | file links in agent prose |
| `find.match` / `find.current` | #f0c45433 / #f0c45480 | #f0c45466 / #f0c454e6 | a match of find in thread | behind matched text in the transcript; the current match is the stronger one |
| `logo.cheek` | #ff8fa3 | #ff8fa3 | the logo | logo cheeks only |
| `signal.connected` | #5cc98a | #1a8a4a | connected to the server | the sidebar footer dot |
| `signal.connecting` | #f0c454 | #b07d0a | connecting, at a usage limit, or context filling up | the sidebar footer dot, breathing; `danger` when offline or not connected; the `Limited` clock and, at 10%, the usage limit block; the context ring from 80% |

- Blush never marks "working", "selected", "focused", "new" or "success".
- Success has no colour. A finished run is just a finished run. The one exception is the
  connection dot, a traffic light: green connected, yellow connecting, red offline.
- Blue does not exist in mikage's chrome. Rune and rune-kit default to blue accents; every one
  of those roles is overridden in `theme::kit` (see 16.3). The transcript may use colour for
  content, such as `link` on file links.

### 4.6 Diffs

Diffs are tinted wherever they appear, in the diff panel and in the transcript: added lines sit
on a green wash, removed lines on a red wash, and the gutter carries `+` and `−`. Diff colour is
content, not status; it is the one place green appears.

| Token | Dark | Light | Use |
|---|---|---|---|
| `diff.add` / `diff.del` | #7fcf9a / #f0928a | #1a7040 / #b0362d | gutter numbers, bars, counts, and line text in transcript diffs |
| `diff.add.wash` / `diff.del.wash` | 8% of the tint | 6% of the tint | line backgrounds; diff panel text keeps its syntax colours |
| `diff.word` | #ffffff24 | #0000001a | changed words inside a line |

Counts read `+12 −3` in `mono-sm`: `+12` in `diff.add`, `−3` in `diff.del`, in the diff
panel, the details sidebar and on edit rows in the transcript. Always use the real minus sign
(U+2212).

### 4.7 Syntax highlighting

Code is coloured: `SyntaxTheme::from_kit` gives muted, familiar hues (violet keywords, green
strings, orange numbers, teal types, blue functions, rose properties) at one lightness a step from
the text, so contrast follows the theme; comments and punctuation stay grey. Themes other than
Ink lean each hue a fifth of the way to their accent. Inserted and deleted
tokens use `diff.add` and `diff.del` **[ok]**.

## 5. Type

**Faces.** Inter for everything except code, at weights 400, 500 and 600 (the three Rune
bundles, so nothing ships day one) **[ok]**. SF Mono for code through `Family::SystemMono`
**[ok]**. A later, optional step: ship Inter Variable through `AppSpec.fonts` for weight 450 body
text in dark mode; it replaces the bundled Inter, so it is a deliberate change, not a default.

| Style | Size / line | Weight | Tracking | Family | Use |
|---|---|---|---|---|---|
| `display` | 28 / 34 | 500 | −0.5 | sans | empty-state headline, hero question |
| `title` | 15 / 22 | 600 | −0.1 | sans | approval sentence, dialog and palette titles, Inbox section titles, markdown h1 |
| `heading` | 14 / 22 | 600 | 0 | sans | markdown h2 and h3 |
| `body` | 14 / 22.75 | 400 | 0 | sans | assistant prose, user bubble, composer |
| `row` | 14 / 20 | 400 | 0 | sans | thread titles in the sidebar, dialog text and descriptions |
| `row-strong` | 14 / 20 | 500 | 0 | sans | selected and unread thread titles, settings rows, page headers, section titles |
| `ui` | 13 / 16 | 400 | 0 | sans | sidebar rows, work rows, thoughts, menus, Inbox rows |
| `ui-strong` | 13 / 16 | 500 | 0 | sans | buttons, chips, header title, selected and needs-you row titles |
| `label` | 12 / 16 | 500 | 0 | sans | project headers, section headers, small buttons, count pills |
| `caption` | 12 / 16 | 400 | 0 | sans | meta, run footer, status strip, tooltips |
| `micro` | 11 / 14 | 500 | +0.1 | sans | keycaps and badges only |
| `mono` | 12.5 / 20 | 400 | 0 | mono | code, commands, tool output, diffs |
| `mono-sm` | 11.5 / 16 | 400 | 0 | mono, `tnum` | timers, durations, branch, counts, ids |

Rules:

- Two densities: chrome reads at `ui` 13/16, so a 28 row is 6 + 16 + 6; prose and the work log
  read at `body` 14/22.75, work rows 24 tall. Never set an answer at `ui` size.
- Weight 600 only for `title`, `heading` and markdown headings. Emphasis in chrome is
  `ui-strong` plus a stronger ink, never bold.
- Every number that ticks or lines up in a column uses `.features("'tnum' 1")` **[ok]**.
- Markdown inside an answer: paragraphs 12 apart; h1 = `title`, h2 and h3 = `heading`, 20 above
  and 8 below; lists indent 20, items 4 apart; blockquote 2pt rule in `line.strong` with
  `ink.secondary` text; inline code `mono` at 0.85em on `ink` at 10%, `radius-xs`, padding
  1×4; links in `ink` with a 1pt underline in `ink.tertiary`; links to local files in `link`
  at weight 500, underlined only on hover. All through `MarkdownStyle` builders **[ok]**.

## 6. Space, radius, lines and depth

### 6.1 Spacing

A 4pt grid with half steps for optical fixes.

| Token | pt | Typical use |
|---|---|---|
| `space-0.5` | 2 | glyph to text nudges |
| `space-1` | 4 | inside chips and keycaps, above the run's rule, inset of expanded content on the rail |
| `space-1.5` | 6 | icon to label gap, gap above hover actions |
| `space-2` | 8 | row horizontal padding, button gaps, sidebar list inset, below the run's rule |
| `space-2.5` | 10 | card inner gap, bubble vertical padding |
| `space-3` | 12 | blocks inside one answer; prose or a card beside anything else in a run |
| `space-4` | 16 | card padding, composer bottom inset |
| `space-5` | 20 | hero headline to composer |
| `space-6` | 24 | minimum column gutter |
| `space-8` | 32 | below each prompt, between runs |
| `space-10` | 40 | transcript top padding, bottom fade height |
| `space-12` | 48 | room between the last run and the composer |
| `space-20` | 80 | hero offsets on tall windows |

### 6.2 Radius

| Token | pt | Use |
|---|---|---|
| `radius-xs` | 4 | keycaps, inline code |
| `radius-sm` | 6 | sidebar rows, Inbox rows, menu items, icon buttons |
| `radius-md` | 8 | command wells, tool detail, inputs, search field |
| `radius-lg` | 12 | code blocks, menus, popovers, toasts, failed-run block |
| `radius-xl` | 16 | approval in the Inbox view, command palette, dialogs |
| `radius-2xl` | 20 | composer, user bubble (joined corner 6) |
| `radius-full` | 999 | buttons, chips, send and stop, dots, pills |

Nested corners: inner radius = outer radius minus padding, never larger than the outer.

### 6.3 Lines

Two kinds, never mixed:

- **Seams** divide regions: 1pt, pixel-snapped (`El::hairline()` **[ok]**), in `line`. Pane
  seams, the header's bottom edge when scrolled, the rule under a folded work summary, the
  strip-to-editor seam, the sidebar footer seam.
- **Rings** outline shapes: a 0.5 box shadow with no blur (`Shadow { spread: 0.5, color,
  ..Shadow::default() }`, `inset: true` for wells) **[ok]**. A ring is fractional, so it stays a
  true hairline at any scale and follows the corner radius; it costs no layout. Floating
  surfaces take theirs from their shadow token, outline buttons and pills from `shadow.ring`,
  wells from `shadow.well`. Never outline a shape with `El::border`.
- No lines on the user bubble, work rows, sidebar rows or the assistant answer.

### 6.4 Shadows

Every floating shadow is, back to front: a far drop, a near drop at half its offset and blur,
the 0.5 ring in `line.strong`, and in dark a 0.5 lit top edge (`0 −0.5 0 0 #ffffff0f`) so a
dark surface reads as lit from above. Light mode has no top edge.

| Token | Drops (dark) | Drops (light) | Use |
|---|---|---|---|
| `shadow.none` | none | none | everything that does not float |
| `shadow.ring` | ring only | ring only | outline buttons, the closed pill |
| `shadow.well` | inset ring in `line` | inset ring in `line` | code blocks, command and tool wells |
| `shadow.float` | 0 8 16 #0000004d, 0 4 8 #0000004d | 0 8 16 #0000000a, 0 4 8 #00000014 | composer and status strip, jump-to-latest |
| `shadow.pop` | 0 12 24 #00000066, 0 6 12 #0000004d | 0 12 24 #0000000f, 0 6 12 #00000014 | menus, popovers, toasts, floating inspector, overlay sidebar |
| `shadow.overlay` | 0 16 32 #00000080, 0 8 16 #0000004d | 0 16 32 #00000014, 0 8 16 #00000014 | command palette, dialogs |
| `shadow.press` | inset 0 1 0 #00000033 | inset 0 1 0 #00000014 | pressed primary |

`tokens.json` holds each as a CSS `box-shadow` list (`x y blur spread colour`), which
`rune_kit::css::box_shadows` parses **[ok]**; each layer is one `El::box_shadow(Shadow { .. })`
**[ok]**.
No glass or system materials by default: they are decoration, and headless snapshots render
them flat. The composer may use `El::backdrop_blur(24.0)` over `surface.float` at 88% once a
spike shows it reads well **[verify]**; opaque is the default.

## 7. Layout

### 7.1 Window and regions

| Thing | Value |
|---|---|
| Default window | 1200 × 800 |
| Minimum window | 760 × 520 |
| Chrome | `Chrome { full_size_content: true, traffic_lights: Some((16.0, 24.0)), drag_regions: true }` **[ok]** |
| Top bar | 48 tall across sidebar, main and inspector; a drag region; traffic lights centred at y 24 |
| Sidebar | 256 default, resizable 208 to 400, hidden with ⌘B (instant); hover the left 16pt edge to peek |
| Main pane | fills the rest, `bg.page`, 1pt `line` seam against the sidebar, no rounded inset card |
| Reading column | max 644, centred, gutters at least 24 (`space-6`) |
| Wide lane | max 880, same centre: code blocks, tables, diffs in the transcript, the Inbox list |
| Inspector | 400 default, 320 to 640, ⌘D or ⌥⌘I; inline when the window is 1240 or wider, else it floats over main with `shadow.pop` |
| Details | 280, `bg.sidebar`, 1pt `line` seam, between main and the inspector; shown when they leave 996 or more, else hidden. The machine's CPU, memory and disk sit at the bottom under a hairline |
| Narrow window | below 768 wide (phones, the web demo) the sidebar and inspector leave the layout and open as sheets over `scrim` with `shadow.pop`: the sidebar from the left, the window less 12 wide; the inspector from the right, the window less 48 wide. The header always shows `show-sidebar`, the composer dock keeps 12 a side, the hero headline wraps, settings fill the window with an icon-only rail, and the shell keeps clear of the safe-area insets |

The wide lane is how code breaks out of the prose column: the scroll content is 880 wide and
prose children are capped at 644 with `max_w`, centred. No negative margins.

### 7.2 Main pane, top to bottom

```
top bar / header ............ 48   project / title, chips on the right, hairline when scrolled
banner slot ................. 0 or 40   (offline, closed thread)
transcript (scrolls) ........ top padding 40 (space-10)
  run ....................... see 7.3
  gap between runs .......... 32 (space-8)
  bottom padding ............ composer stack height + 16 + 48
bottom fade ................. 40 tall, page colour 0% → 100%, directly above the composer stack
composer stack .............. 16 (space-4) above the window bottom, 652 (the column + 4 a side)
```

### 7.3 Rhythm of one run

A run is a stack of parts, each of one kind, and one function (`Block::gap`) decides the
space between two neighbours from their kinds alone, the same in a live run, a folded one
and an open fold. Gaps are box to box; a row is 24 with its `body` line centred in it.

| Kind | What |
|---|---|
| Row | "Working for" and "Worked for", Thinking, a thought, tool, edit, summary or group, a plan ("Tasks 2/3"), "Input requested" or an answered question, a task, "Run interrupted", a stop note |
| Rule | the 1pt `line` under the run's header |
| Prose | an assistant message, with its hover actions 6 below it |
| Card | the approval card, the failed block |

| Above, below | Gap |
|---|---|
| row, row | 0: rows are one flush 24 list, whatever their kind |
| anything, rule | 4 (`space-1`) |
| rule, anything | 8 (`space-2`) |
| any other pair: prose or a card beside anything | 12 (`space-3`), as between paragraphs |
| prompt, first part; run, run | 32 (`space-8`, `Block::TURN`) |

```
user bubble (right aligned), hover actions 4 below
  32
Worked for 2m 19s ›
  4
rule
  8
Edit sidebar.rs  +7 −4
Edit status.rs   +2 −2      rows flush, 24 each
Tasks 3/3 ›
  12
assistant answer (blocks 12 apart), hover actions 6 below
  32
next user bubble
```

What opens under a row on the rail (a tool's well, a diff, a thought's text, plan steps, an
edit's file list) sits `Block::INSET` (4) from the row above and the row below; rows that
open onto the rail (a summary's calls, a group's steps) stay flush.

A part brings its own room above it, so a part that arrives never makes the settled part above
it grow after the fact.

### 7.4 The composer stack

Everything you act on lives in one stack at the bottom of the column, 12 wider than the
column on each side so the editor's text lines up with the prose. Bottom to top:

1. **Composer** (always). Its one surface shows the editor; a pending approval is a card in
   the transcript and a question docks its panel above the composer (9.11).
2. **Status strip**, attached to the composer's top edge as one surface while there is a
   harness notice, worktree progress or a fresh start (9.9). A working run never shows here: its status is
   the run's header in the transcript (10.4), and a waiting approval is its card (9.11).
3. **Queued list**, the thread's queued prompts oldest first (a steer goes into the
   transcript instead), 8 above the composer and inset
   12: rows 28 tall with a hollow `ink.tertiary` ring, "Queued" in `caption`
   `ink.secondary`, the prompt's first line in `ui` `ink` (`truncate_fade`) and a 24 ×
   remove button. No surface and no colour. While a run is live the queue and steer keys are
   in the Queue button's tooltip, not in the footer.
4. **Jump to latest**, a 32 circle centred 12 above the stack when the transcript is scrolled
   more than 96 from the bottom.

Banners never go inside the composer. Toasts never sit on the composer.

### 7.5 Scrolling

- The transcript sticks to the bottom only while the viewport is within 96 of the bottom
  (`ScrollSpec::stick_bottom()` plus `on_scroll_offset`) **[ok]**. Once the user scrolls up, it
  stops following and the jump button appears.
- On send, scroll the new prompt so it sits 40 below the header, giving the answer room to grow
  (`Tx::scroll_into_view`) **[verify]**; fallback: stick to bottom.
- No smooth scrolling on each streamed chunk. Thread switches restore the last position
  instantly.
- Every flex column between the window and a scroll view sets `.min_h(0.0)`.

## 8. Status vocabulary

One vocabulary, used in sidebar rows, Inbox rows, the header session chip, toasts and the status
strip. A 14×14 slot, glyph centred.

| Status | Glyph | Drawing | Motion | Word (tooltip, strip, Inbox) | Derived from |
|---|---|---|---|---|---|
| `NeedsYou` | ringed dot | 6 solid `blush` dot inside an 11 ring, 1pt `blush` | none; `motion.arrive` scale once when it appears | Waiting for you | an approval in the thread with `response: None` |
| `Working` | arc | 10 circle, 1.5pt `ink` stroke, 90° gap | turns, 0.9s per turn | Working | a run in `RunState::Running` and no pending approval |
| `Failed` | cross | 8 ×, 1.5pt `danger` stroke | none | Failed | last run `RunState::Failed`, not yet seen |
| `Limited` | clock | 10 circle and hands, 1.5pt `signal.connecting` stroke | none | Limited | last started run `RunState::Limited`, also once seen |
| `Unread` | dot | 6 solid `ink.secondary` dot | none | New answer | last run finished after the thread was last viewed |
| `Stopped` | dash | 8 × 1.5 `ink.tertiary` bar | none | Stopped | last run completed with `StopReason::Cancelled`, not yet seen |
| `Idle` | nothing | | | | everything else |
| `Unknown` | dash | 8 × 1.5 `ink.disabled` bar | none | Offline | the server connection is down: live state is unknown, not "still running" |

Rules:

- Priority when several apply: `NeedsYou` > `Working` > `Failed` > `Limited` > `Unread` > `Stopped` > `Idle`.
- "Seen" is client-side state (the thread was on screen after the run ended); it needs no
  protocol change.
- Use `RowStatus::Busy` only if its spinner matches the arc; otherwise, and for every other
  status, pass our element through `RowStatus::Other(el)` **[ok]**. Never use rune-kit's
  `Attention` (warning colour) or `Unread` (accent colour) defaults.
- Reduced motion: the arc stops as a static three-quarter ring; the word still says Working.
- Every glyph carries `.help(word)` and an accessibility label with the word.

## 9. Components

Each component lists anatomy, sizes, states, tokens and usage rules. Keys follow the
`"kind-{id}"` and `"parent/child"` convention (`"thread-{id}"`, `"run-{id}/tool-{tool}"`).

The cursor is a hand over everything that can be pressed: `view` sets it once
with `press_cursor`, and anything disabled keeps the arrow. A scrim, and a card
that only stops presses from reaching one, set `Cursor::Default`. The space
around the composer's text shows the text cursor.

### 9.1 App shell

- `rune_kit::shell::SplitView` with `.sidebar(..)`, `.inspector(..)`,
  `.titlebar_inset(cx.titlebar_inset())`, `.pane_motion(PaneMotion::new().spring(motion::GLIDE))`,
  `.sidebar_peek(SidebarPeek::new().edge(16.0, ms(40)))`, `.reduced_motion(..)` **[ok]**.
- Sidebar `PaneState::new(256.0).range(208.0, 400.0)`; inspector `PaneState::new(400.0).range(320.0, 640.0)`.
- No frame inset, no rounded main panel. Seams are 1pt `line`.
- The app runs through `rune::App::new(spec).chrome(..).keymap(..).run()`, not `rune::run`,
  because the keymap and chrome need it **[ok]**.

### 9.2 Sidebar

```
256 ────────────────────────────────
 52  ● ● ●  (o_o) mikage        ⌕ ▤    title bar: logo, name, search ⌘K, hide sidebar ⌘B
 32  ✎ New thread                      new thread ⌘N
 32  ⊡ Inbox                     2     count = needs you; ⌘I
 32  ◷ Scheduled                       scheduled prompts
 16
 36  ▣ Fix flaky reconn…    ◉ 0:34    pinned row: chip, title, status and time
  8
 32  ▣ mikage                   + ⌄    project header; + and ⌄ on hover
 36     Tidy error types       now    row: title, then status and time
 36     Bench log replay     ◌ 0:48
  8
 32  ▣ site              ●  2   ›      collapsed: dot if one waits, hidden count
 ..                                    shelves sink to the foot of a short list
 32  Snoozed  2                ⌄       snoozed shelf, open
 36  ▣ Tidy error types       ◷ 3h     dimmed row: chip, title, wake time
 32  Settled  14               ›       settled shelf
 44  ⚙   Snoozed, ↶ ⌘Z to undo   ●     footer: settings, undo notice, connection
```

**List.** Pinned threads first, then the rest grouped by project (`State::rows`): a project
header, then that project's threads by most recent activity (`State::recent`), each root
followed by its children. Projects follow their most recent thread; scratch threads group
under `No project`. Grouped, every row is a one-line row; Settings → General → Sidebar → Group
threads (or the palette) turns grouping off for one flat list of thread cards in the same order,
children indented 12 per level. ⌘1 to ⌘9 select the first nine rows shown, in
the order shown. The list scrolls between the nav rows and the footer.

**Project header.** 32 tall, `radius-sm`, padding 0×10, gap 10, `SPACE_2` above every header
but the first: the 14 project chip in a 16 slot (a dashed folder in `ink.tertiary` for
`No project`), the name in `ui-strong` `ink`, then on the right
a 20 slot and a 12 chevron in `ink.tertiary`. Expanded, the chevron points down and shows only
on hover; collapsed, it points right and stays. Collapsed, the slot shows the hidden count in
`caption` `ink.tertiary`, with a 6 `blush` dot before it when a hidden thread waits for you; on
hover a 12 plus (`New thread in NAME`) replaces the count. Hover `fill.hover`, press
`fill.press`. Clicking the header collapses or expands it; collapsed groups still list the
selected thread. Collapsed projects persist with the other app settings. Secondary click opens
the project menu: `New thread` (the project's hero) and `Copy path` (its root).

**Row.** Grouped lists draw each thread as one line, 36 tall, `radius-sm`, padding 0×10, gap 10:
inside a group the row is inset 36 so the title lines up with the project name; a pinned row
(and its children) puts its project chip in the 16 slot instead, and on hover the chip turns
into a crossed-out pin that unpins. Delegated threads follow their parent with the same row, no
extra inset. The title is 14/400 `ink.secondary` at rest, 14/500 `ink` while the thread has
something unseen (waiting, failed, stopped, new answer) and 14/500 `ink.strong` when selected,
truncated with an ellipsis. On the right, where the reference app puts its status, sits the
section 8 glyph (none when idle) and the time: the live clock while working, the time waited in
`ink.strong` while it needs you, the reset time while `Limited`, else the relative age. The glyph carries the status word as
its tooltip; the row shows no harness mark. Hover, selection, `Settle` and the secondary-click
menu are the thread card's.

**Search.** A 28 icon button with a 16 magnifier beside the hide-sidebar button in the title
bar (`Search  ⌘K`). A trigger for the command palette (9.20), not a live filter. Projects are
added with ⌘O, the palette or the hero's project menu, not from the sidebar.

**Nav rows.** Three rows under the title bar, fixed above the list: **New thread**,
**Inbox**, **Scheduled**. Each is 32 tall, `radius-sm`, padding 0×8: a 16 glyph (compose,
inbox tray, clock) in `ink.secondary`, 8, then the label in `ui` `ink`. Selected: `fill.selected`,
glyph and label in `ink.strong`, label in `ui-strong`. New thread opens the current project's
hero (9.22, 10.2), or a thread without a project when there is none, and is selected while the
hero shows. Inbox opens the Inbox view (9.19) and carries, on the right, a count pill when
anything needs you: 18 tall, `radius-full`, padding 0×6, `blush` on `blush.wash`; with nothing
waiting but something working, the working count in `mono-sm` `ink.tertiary` instead.
Scheduled opens the automations view in the main pane, in a 720 column: "Scheduled" in
the settings heading over one line in `ink.secondary`, "Ask an agent to run work on a
schedule. Open one to change it.", then the hero's composer (9.22) at the column's width, with
its own draft: placeholder "Describe what should run and when…", attach, the model picker chip
with its full popover and the 32 round send button in the card, and under it the project as a
folder chip in place of "New worktree" (a dashed folder for "No project", last in its menu
after a separator), then the permission chip. It shows no branch chip, since an automation has
no base branch, and no slash menu. Sending starts a thread whose agent sets the automation up
with its tools. Under the composer, 24 below, one list with no border: with no automations,
"Recommended" in `ui-strong` `ink.secondary` over the templates; with automations, "Tasks"
over the automations instead. Every row is the same: padding 12×16, `radius-lg`, a 16 glyph,
16, then the title in 14/500 `ink` over a `ui` `ink.secondary` line, and a trailing slot; rows are
divided by `line` hairlines inset 16 from each side. Hover fills `fill.hover`. A template's
glyph is its own (commit, wrench, refresh), its line is its request and its trailing slot a 16
plus in `ink.tertiary`; pressing it fills the composer. An automation's glyph is the clock,
its line "SCHEDULE · Next run in 7h · PROJECT" and its trailing slot the 28 "…" button, shown
on hover, with Run now, Pause or Resume, and Delete (destructive) after a separator. A paused
automation is muted (title `ink.secondary`, glyph and line `ink.tertiary`), shows the pause
glyph and leads with "Paused". Pressing a row opens the automation's thread, or a new thread
in its project with "Change the automation “TITLE” " in the composer. There is no form.

**Thread card.** The flat list and the hero's recent threads.

| Part | Spec |
|---|---|
| Line 1 | project chip, then the time in `caption` `ink.secondary`: live clock while working (time waited, in `ink.strong`, when it needs you), else relative age; a 12 pin after the chip when pinned, which unpins on click |
| Line 2 | title, 14/500 `ink` (`ink.strong` when selected), truncated with an ellipsis; double-click renames inline |
| Line 3 | the status word from section 8: `Waiting for you`, `Working`, `Failed`, `Limited`, `New answer`, `Stopped`, `Offline`; idle threads show their harness, or `New` before the first session |
| Hover | `fill.hover`; the time fades out and two 20 icon buttons take its place: a 12 clock (`Snooze thread`) and a 14 check (`Settle thread`), labelled by their tooltips |
| Rest | after 600 ms on a row, grouped or flat, a 280 card to its right, 8 away, top edges aligned: `surface.float`, `radius-lg`, the pop shadow, padding 12, gap 8. The whole title in `row-strong` `ink`, wrapping, then `caption` lines of a 56 label in `ink.tertiary`, a 16 slot for a mark, and the value in `ink.secondary`, truncated in the middle: `Project` (chip), `Branch` (12 branch glyph), `Model` (the harness's mark) and `Status` (the section 8 glyph and word, or a quiet `Idle`, `Snoozed` or `Settled`). It takes no pointer events, hides over the row's buttons, whose tooltips would cross it, and is left out of a narrow window |
| Selected | `fill.selected`; no accent bar |
| Secondary click | the thread menu (pin, settle, mark unread, rename, copy other: thread ID, branch, path) |

**Shelves.** "Snoozed  2" and "Settled  14" headers at the foot of the list, pushed down
to the footer when the list is short and scrolling with it when long: 32 tall, padding 0×10,
the name in `label` `ink.secondary`, the count in `caption` and a 12 chevron (down when
open). Each opens in place under its header, with no second heading: snoozed threads
soonest to wake first, settled threads most recent first, as one-line rows with the project
chip in the 16 slot, title 14/400 `ink.tertiary`, grouped or flat. A snoozed row's trailing
slot is a 12 clock and the time left (`45m`, `3h`, `∞`), both `ink.tertiary`, and no
status glyph; hover swaps it for the wake and settle icon buttons. Hidden when empty.

**Footer.** 44 tall. Left: a 32 settings icon button. For 5 seconds after a snooze,
archive or unpin, the undo notice sits right-aligned before the connection, arriving on
`motion.arrive`: "Snoozed," in `caption` `ink.tertiary`, then a 24 tall button, `radius-sm`,
padding 0×6, a 14 undo arrow and "⌘Z to undo" in `caption` `ink.secondary`, hover
`fill.hover`. Right: the connection, as a 6 dot and a word: `signal.connected` when connected (the word appears on hover), `signal.connecting`
breathing (`motion.breathe`) with "Connecting…", `danger` with "Offline" or "Not
connected". The connection dot is the one traffic-light exception to ink-only status.

Usage:

- No avatars in rows; the project chip names the project.
- Never show a status glyph and a spinner together. Never two trailing items.

### 9.3 Thread header

```
mikage / Fix flaky reconnect test ⌄           ⎇ fix-reconnect   +12 −3   ◉ waiting   ⋯   ▣
```

- 48 tall, in the top bar over the main pane (a drag region), 16 side padding. No background at
  rest; after the transcript scrolls 4, a 1pt `line` fades in at the bottom (`motion.fade`).
- Left: project name in `ui` `ink.tertiary` (a button: new thread in this project), " / " in
  `ink.tertiary`, thread title in `ui-strong` `ink` (a button: opens the thread menu; a chevron
  fades in on hover). The header's thread menu leads with Find in thread and New thread on
  BRANCH, then pin, settle, rename and copy other.
- Right cluster, 6 gaps, every item a 24 ghost chip:
  - **Worktree chip**: ⎇ glyph 12 + branch or worktree directory name in `mono-sm`
    `ink.secondary`, max 200, middle-truncated. Click copies the path (toast "Copied path"),
    ⌘-click opens it in the editor. **[protocol]** branch name; fallback: the worktree
    directory name.
  - **Diff chip**: `+12 −3` in `mono-sm`; opens the diff inspector (⌘D); hidden with no changes
    **[protocol]**.
  - **Session chip**: status glyph + word in `caption` ("working", "waiting", "ended"); tooltip
    names the harness.
  - **⋯** thread menu, **▣** inspector toggle (28 icon buttons with `.help`).
- Below 900 of main width, the diff chip and the session word drop first, then the worktree chip.
- Closed thread: a "Closed" pill (outline, `caption`) after the title.

### 9.4 User message

- Right-aligned bubble, max 80% of the column (576), min 40.
- `surface.soft`, `radius-xl`, padding 12, `body` in `ink`, wraps, selectable.
- Two prompts in a row: the joined corners drop to 6.
- Longer than 12 lines: clamp with `max_lines(12)` **[ok]**, a 48 bottom fade (`mask_fade_y`
  **[ok]**) and a "Show more" ghost button in `caption`.
- Hover reveals, 6 below the bubble, right-aligned: time (`caption` `ink.tertiary`), Copy and
  "Edit and resend" as 24 icon buttons. Reveal with `motion.hover`.
- No enter animation: it is your own text appearing where you expect it.

### 9.5 Assistant answer

- Flat on `bg.page`. No bubble, no avatar, no name. Full column width; code, tables and diffs
  may use the wide lane.
- `Markdown::new(text)` with `.streaming(running).reveal(0.18)` and
  `.selectable(true).copy_source(true).windowed(true)` **[ok]**, `body` in `ink`, markdown rules
  from section 5.
- Code block: `surface.recessed`, `shadow.well`, `radius-lg`, padding 12×14, `mono`; on hover a
  28 header strip shows the language (`micro` `ink.tertiary`) and a `CopyButton` **[ok]**. Max
  480 tall, then it scrolls inside.
- Streaming (`motion.stream`): each word fades in over 180ms as it lands and the growing
  bottom edge feathers over 24, so text arrives without jumps **[ok]**. No caret and no
  per-character motion; the live state is told by the run's "Working for" header and the
  shimmering work row, not by the prose. Under Reduce Motion pass `reveal(0.0)`: words appear at once.

### 9.6 Work group

Consecutive non-message items of a run (`Item::Thought`, `Item::ToolCall`) form one work group;
a message item ends it. Summary comes before detail: a finished step is one line that says what
happened, closed by default, and its detail opens under it.

**Work row.** 24 tall (`work::ROW`), flush with the rows around it (7.3), `body` `ink.secondary`.

| Part | Spec |
|---|---|
| Icon lane | 16 wide, 14 glyph in `ink.tertiary`, Lucide-style stroke 1.75 |
| Gap | 6 |
| Title | verb + object, paths `truncate_middle()` **[ok]**, backticked text in `mono` |
| Trailing | duration in `mono-sm` `ink.tertiary` (live: ticking via `live_text` **[ok]**); chevron on hover when there is detail |

Glyph by kind: read = eye, edit = pencil, run = terminal, search = magnifier, fetch = globe,
other = wrench; a group of mixed tools takes the glyph of its first kind, else the wrench. **[protocol]** the protocol carries title and status only; until it
carries ACP's tool kind, infer the kind from the title's first word.

States, from `ToolCallStatus`:

- `Pending`: title in `ink.tertiary`, no glyph motion.
- `InProgress`: the title shimmers (`motion.shimmer`); only one row shimmers at a time (the
  newest in progress).
- `Completed`: static `ink.secondary`.
- `Failed`: the icon becomes a `danger` cross, the title stays `ink.secondary`, the tooltip
  carries the error. Failed rows never fold away.

**Thinking row.** Same row, with the logo's eyes as the glyph: two 2.5 `ink.secondary` dots
that blink (`motion.blink`) while thinking. Live label "Thinking" shimmers, with elapsed on the
right. Under it, the latest thought as a 3-line clamp (`max_lines(3)`) in `ui` `ink.tertiary`,
indented 22, with a 12 top fade so it reads as a window onto a longer stream. When answer text
starts or a tool runs, the preview collapses (`motion.settle`) and the label hands off
(`motion.handoff`) to "Thought for 12s ›", closed. Open: the full thought as markdown in `ui`
`ink.secondary` on the rail, max 320 then it scrolls.

**Summary row.** Two or more finished tool calls in a row become one row named by what they
did: the main verb, then the rest after " · ". The main verb is "Ran" when any command ran,
else "Explored" for reads, searches and fetches, else "Used": "Ran 3 commands · 2 reads,
1 search ›", "Explored 4 files, 2 searches ›", "Used 3 tools ›". The newest call stays its own
row until it finishes, then joins the summary above; each clause keeps its key, so counts
change in place on `motion.reflow` instead of the row remounting. Edits and failures never
join: "Edited ui.rs  +12 −3" is always its own row, and so is a failed call. Open: the rows
on the rail.

**Task row.** A task the run delegated is one work row that opens the child thread. In place
of the icon lane, a 20 `radius-full` disc in `surface.raised` holds the child's harness mark
at 12 in its own colours, inside a ring that tells the task's state: a turning `ink` arc while
it works (`motion.spin`; static under Reduce Motion), `blush` while it waits for you, `danger`
when it failed, and a 1pt `line.strong` circle once it is done or cancelled. Then the title in
`ink.secondary`, " · ", and the state word in `ink.tertiary` ("Done", "Cancelled", "Waiting for
you", "Failed" in `danger`) or, while it works, the child's newest tool call; the title
truncates first and the word never does. The run's duration sits at the right in `mono-sm`
`ink.tertiary`, ticking while it works. A finished task's result follows its row 12 below as
a plain answer, flush with the disc: the row already says whose words they are, so a rail
would only add a line and an indent.

**Rail.** Whatever opens under a row (a thought, a summary's rows, tool detail) hangs 22 in,
beside a 1pt `line` rail at x = 7 under the row's icon: 50% at rest, full on hover, and a
click on its 14 wide strip closes the row. The strip is not in the tab order. Built as
`el().pin(..).w(1.0).fill(line).group_opacity(0.5, 1.0)` inside a `.hover_group()` strip
with `.on_press(..)` and `.focusable(false)` **[ok]**.

**Tool detail.** `surface.recessed` well, `shadow.well`, `radius-md`, padding 10×12, `mono`,
on the rail, max 280 then scroll. A row has detail when its call carries input, text output
or locations; only then does its chevron show on hover, and a click opens the well. The head
line is in `mono` `ink`: `$ command` for a command (with `exit N` in `mono-sm` `danger` at the
right when a failed call's output names it), the target for a read, search or fetch (`path:12-31`,
`pattern in path`, the URL), or the input as compact JSON in `mono-sm` `ink.secondary`,
clamped to 8 lines, for other tools. The output follows in `mono-sm` `ink.secondary`: the last
12 lines of a command (it sticks to the bottom while it streams), the first 12 of anything else,
then a quiet `Show all N lines` / `Show less`. A finished command with no output says
`No output.` in `ink.tertiary`. Output is plain text for now; `AnsiLogView` with a monochrome
palette **[ok]** (feature `ansi-log`) would add colour.

**Work summary (fold).** When the run ends, the group folds (`motion.settle`, rows below on
`motion.reflow`) into one 24 row above the answer: "Worked for 41s · 9 steps ›" in `ui`
`ink.secondary`, chevron rotating 90° on open, and a 1pt `line` rule under it. Open, it
shows the text written between steps and, for each stretch of steps between two messages, one
group row: an icon lane (the kind's glyph when every call is one kind, else the wrench), a
sentence built from the two kinds that rank first (edits and commands, then reads, searches and
fetches, then other tools), joined with "and" or a serial comma and ended by "performed N other
actions" for the rest ("Changed 1 file, ran 1 command, and performed 1 other action"; counts
of edits and reads are distinct files), and the time the run started at the right in
`caption` `ink.tertiary`. A group row is closed by default and opens to its thoughts and
calls on the rail, one row each, in order. A stretch with only thoughts shows its thought rows
without a group. Only plans and the last reply sit below the rule. A
run with no work items shows no summary. Failed and stopped runs never fold: the last rows
stay so you can see where it stopped. Built from `Collapsible::new(..).ghost().arrow_end()`
**[ok]**.

### 9.7 Run footer

A 24 row, 12 under the answer (7.3), `caption` `ink.tertiary`, items joined by " · ", numbers in
`mono-sm`: harness ("claude-code"), duration ("1m 42s"), steps ("9 steps"), and a stop reason
only when it is not a normal end. Right-aligned on hover: Copy answer and Retry as 24 icon
buttons. Always visible on the latest run; hover-revealed on older runs.

| `StopReason` | Shown | Extra |
|---|---|---|
| `EndTurn` | nothing | |
| `Cancelled` | Run interrupted · Stopped by user | Retry quiet button |
| `MaxTokens` | Hit the token limit | "Continue" ghost button |
| `MaxTurnRequests` | Hit the turn limit | "Continue" ghost button |
| `Refusal` | The model declined | |
| `Other` | Ended | |

### 9.8 Failed run block

Replaces the run footer when `RunState::Failed { message }`.

```
× Failed after 0:12
┌──────────────────────────────────────────────────────────┐
│ harness exited with status 1: could not find Cargo.toml   │
└──────────────────────────────────────────────────────────┘
[ Retry  ⌘R ]   Copy error
```

- Block: `danger.wash`, `radius-lg`, padding 12×16, gap 10.
- First line: 14 cross + "Failed after 0:12" in `ui-strong` `danger`.
- Message: `mono` `ink.secondary` on `surface.recessed`, `radius-md`, padding 8×10, max 160,
  selectable.
- Actions: "Retry" outline sm with keycap `⌘R` (re-sends the prompt as a new run), "Copy error"
  ghost sm.
- This and the usage limit block are the only blocks in the transcript with colour.

**Usage limit block.** Replaces it when `RunState::Limited`.

```
◷ Usage limit reached
Resets 7:00 PM, in 2h 14m
Queued messages are paused.
( Resume at reset ) ( Snooze until reset ) ( Try now )
```

- Block: `signal.connecting` at 10%, otherwise as above.
- First line: 14 clock in `signal.connecting` + the title in `ui-strong` `ink`. The lines under
  it are `ui` `ink.secondary`, 4 apart.
- Actions, sm: "Resume at reset" primary, the others outline. Once pressed the line reads
  "Resumes 7:00 PM" and "Cancel" (outline) is the only action. Without a reset time, or past it,
  "Try now" is.

### 9.9 Status strip

32 tall, attached to the top of the composer as one surface (`surface.float`, one
`shadow.float`, top corners `radius-2xl`, a 1pt `line` seam between strip and editor).
Padding 0×14. It carries what blocks or explains the next send, never a run's progress.

- Harness notice: status glyph · title in `ui` · detail in `caption` `ink.tertiary` · Sign in,
  Refresh, Open provider setup.
- Fresh session: eraser glyph · "Your next message starts a fresh session" over "The agent won't
  see earlier messages in this thread." · Keep the current session. Two lines, so it grows past
  32, and it stacks under either of the others.
- A working run is not shown here: the run's header in the transcript reads "Working for 12s"
  (10.4), and Escape and the Stop button stop it. Enter and exit with `motion.settle` (height
  and fade). Hidden otherwise.

### 9.10 Composer

```
╭──────────────────────────────────────────────────────────────────────╮
│ Reply                                                                │  editor, 1–10 lines
│                                                                      │
│ (claude-code ⌄)  (⎇ fix-reconnect)                            ↩  (↑) │  footer, 40
╰──────────────────────────────────────────────────────────────────────╯
```

- Card: 652 (the column plus 4 a side), `surface.float`, `radius-xl`, `shadow.float` (its
  ring is the outline); 16 above the window bottom.
- Editor: `TextArea::new(&s.draft).auto_grow(1, 10).plain()` **[ok]**, `body` `ink`, padding
  14 top, 12 sides, so typed text starts where the prose does; Return sends, Shift+Return inserts a newline (TextArea default) **[ok]**.
  Placeholder in `ink.tertiary` from the copy table in section 3.
- Footer row: 40 tall, padding 0 8 8 8, 6 gaps. Left: attach. Right: the model chip (harness
  mark, model and effort, "Opus 5.5 High"); in a thread, the context ring and the permission
  chip; then the send button. The placeholder never changes while a run works.
- Suggested prompt: after a turn it takes the placeholder's place, in the same `ink.tertiary`.
- Height: 82 at one line (14 + 22 + 6 + 40), growing 22 a line to 300, then the editor scrolls.
  Growth on `motion.reflow`.
- Focus: no ring on the field; the card's ring turns `focus` while the editor has focus.
- Disabled (offline, closed): the editor is read-only, the draft is kept, the send button is in
  its empty state.
- Closed thread: the editor is replaced by a centred "Reopen to continue" outline button
  **[protocol]** (fallback: a disabled editor with the closed placeholder).

**Send button.** One 32 circle that changes role in place.

| State | When | Fill | Glyph | Behaviour |
|---|---|---|---|---|
| Empty | idle, no draft | `keycap` | 14 up arrow, `ink.disabled` | not focusable, no handler |
| Send | idle, draft | `primary` | 14 up arrow, `on-primary`, stroke 1.75 | hover `primary.hover` and scale 1.04; press 0.97 |
| Stop | running, no draft | `primary` | 10 rounded square (radius 2.5), `on-primary` | tooltip "Stop  esc"; sends `Command::Cancel` |
| Stopping | cancel sent, run still running | `primary` at 40% | square | disabled up to 10s, then back to Stop; a 500ms guard stops a double click |
| Queue | running, draft | `primary` | 14 up arrow, `on-primary` | label "Queue", tooltip "Queue  ↩ · Steer  ⌘↩"; queues the prompt |

Glyph changes hand off (`motion.handoff`), the new glyph growing from 0.9 on `motion.snap`;
the two never overlap.

**Harness chip.** 28 tall, `radius-full`, ghost: a 14 monochrome harness glyph + name in
`ui-strong` `ink.secondary` + 10 chevron. Opens a `Select` **[ok]** popover: 260 wide,
`surface.raised`, `radius-lg`, `shadow.pop`, padding 4; rows 36 with name in `ui-strong`, a
one-line description in `caption` `ink.secondary`, a keycap 1/2/3, and a check on the current
one. ⌘J opens it. Once a thread has a session the chip is locked: no chevron, `ink.tertiary`,
tooltip "This thread uses claude-code". The list comes from `Harness::builtins()` until the
server reports available harnesses **[protocol]**.

**Model picker.** The model chip opens a popover anchored above it, right edges aligned, 6 apart;
it never flips below, so it never covers what sits under the composer (with no room it slides
down inside the window instead). `surface.float`, `radius-lg`, `shadow.pop`; three columns
divided by `line`: a 44 rail, a 316 model list and a 192 Reasoning column, 346 tall, over a
44 footer.

- Rail: Favorites (filled star) on top, then one 36 tile per harness, then "+" (Add provider,
  opens Settings → Providers) pinned at the bottom. The current tile has `fill.selected` and a
  3×20 ink bar on its right edge. Ready harnesses come first; after a hairline, harnesses that
  are not usable (not signed in, needing attention, failed, first check) show their mark at
  40% with a 7 status dot (`blush` for sign in or attention, `danger` for failures,
  `ink.tertiary` while checking) and the status line as their tooltip. Disabled and missing
  harnesses are not listed.
- List: "Search models...", then 32 rows: mark, name, the check on the chosen model, and a 14
  star on the right, outlined in `ink.tertiary` on hover or the highlighted row, filled in
  `ink` on favourites (always shown). Favourites sort first. Four models, the favourites and
  the chosen one show until "Show more" (`body`, `ink.secondary`); then "Show less". Empty
  states: "No favorites yet" (centred), "No models found". An unusable harness shows its
  setup panel instead: mark and name, the status line in `caption` `ink.secondary`, the
  probe message, and one action (its sign-in methods, Re-check, or Open Providers settings).
- Footer: a Standard | Fast segmented control when the harness has a speed option (track
  `fill.hover`, current segment `fill.selected`, 24 segments in `caption`), a quiet "Manage
  providers…", then on the right "Set as default" (hero only) and the mode chip with a 12
  up chevron.

**Context ring.** A 12 circle with a 2 stroke centred in a 28 square, shown once the agent has
reported its context window: a `line.strong` track, filled clockwise from the top in
`ink.secondary`, `signal.connecting` from 80% and `danger` from 90%. It has no hover fill and no
press. Hover or keyboard focus opens a 232 card 6 above it (`surface.float`, `radius-lg`,
`shadow.pop`, padding 12): "Context" and the percentage in `ui-strong`, a 3 bar in the ring's
colour, then rows with the label in `ui` `ink.secondary` and the number in tabular `ui-strong`,
a `line` seam between the window and the last turn.

**Permission chip.** 28 tall, `radius-md`, ghost: a 14 glyph + the mode in `ui-strong`
`ink.secondary` (on the hero, `ui` `ink.tertiary` in the row under the card). The harness's
`mode` option shows under four names by rank: Supervised (lock), Auto-accept edits (pencil),
Auto (shield with a check) and Full access (shield struck through); any other mode keeps the
harness's own name. It opens a 264 popover above it (`surface.float`, `radius-lg`,
`shadow.pop`, padding 12): "Permissions" in `caption` `ink.secondary`, a four-way segmented
control (28 tall segments in a 1pt `line` ring, the chosen one `fill.selected`, one the
harness lacks at 40%), then the chosen name in `ui-strong` and its one-line description in
`caption` `ink.secondary`.

### 9.11 Approval

The most important component. It says what will happen in plain words, sits where the work
that asked for it is, and lets you answer with one key, without ever stealing a keystroke meant
for the composer.

```
◉  Command approval                                                   1 of 3   title + count
┌──────────────────────────────────────────────────────────────────────────┐
│ cargo test -p mikage-server --test reconnect                             │   well
└──────────────────────────────────────────────────────────────────────────┘
This command requires approval                                                  hint
                                      [ Decline ⌘⌫ ]  [ Approve ↩ ]  ⋯          actions
```

- **A card in the transcript.** The pending approval of a running run is a card after the
  run's items, in the transcript column: `radius-lg`, a 1pt `line` border on the page
  background (no fill), padding 12×16, gap 10. The composer stays where it is; its placeholder
  reads "Send feedback to decline this request", and sending declines the thread's approvals
  and queues the text.
- Row 1: ringed blush dot (section 8) + a title by tool kind in `ui-strong` `ink.strong`:
  "Command approval" (execute), "File change approval" (edit, delete, move), "File read
  approval" (read), else the agent's own title. With more than one pending, "1 of 3" in
  `mono-sm` `ink.tertiary` on the right; the card shows the oldest.
- Row 2, the well: the command (from the tool's input, else the title) or the paths, relative
  to the worktree, one per line. `surface.recessed`, `shadow.well`, `radius-md`, padding
  8×10, `mono` `ink.secondary`, max 160, selectable. No well for other kinds.
- Row 3, commands only: "This command requires approval" in `caption` `ink.tertiary`.
- Row 4, actions, right-aligned, 8 gaps, md buttons:

| Button | Sends | Keycap |
|---|---|---|
| Decline, outline | the `RejectOnce` option, else `Declined` | ⌘⌫ |
| Approve, primary | the `AllowOnce` option | ↩ |
| ⋯ → Cancel | `Declined` | |
| ⋯ → Always allow this session | the `AllowAlways` option | ⌘↩ |
| ⋯ → the option's own name | `RejectAlways` and `Other` options | |

  Allow and decline differ by fill, position and words, never by colour.
- **Keys:** ↩ approves only when nothing is focused or the card has focus, so it never
  reaches the composer; ⌘↩ and ⌘⌫ work whenever no text field is focused.
- **Elsewhere:** the sidebar glyph, the Inbox (which shows the same card under the waiting
  row), a toast (9.17) when another thread is open, a system notification when the window is
  unfocused, and the dock badge count.

**Questions.** An approval that takes text (`input`) or whose options are all `Other` is a
question. It docks above the composer like the slash menu (`surface.raised`, `shadow.pop`,
top corners `radius-xl`, overlapping the card by 17):

- Header row, 32: "Question" in `ui` `ink.secondary` and a chevron that collapses the
  panel to "Question · TEXT".
- The question in `body` `ink`, then one 32 radio row per option: a 16 ring
  (`line.strong`), the name in `body`, and a ⌥N keycap on the right for the first nine.
  Clicking a row or pressing ⌥N answers with it.
- The composer stays: its placeholder reads "Choose an option above", or "Type your answer"
  for a text question, which the composer answers; a primary sm "Submit" sits left of the
  send button, which stays Stop while the run works.
- In the transcript the run ends in a 24 work row with a speech-bubble glyph, "Input
  requested", while it waits; its receipt has the question in `ink.secondary` and the answer
  in `ink` on one row.

**Receipts.** A settled approval becomes a work row (9.6) among the run's steps, after the
items the run had when it asked: the speech-bubble glyph, then "Allowed once", "Always
allowed", "Declined", "Always declined" or "Expired", " · " and the command, or the agent's
title for anything else, all in `ink.secondary`. It opens on the rail to a well with the whole
request.

### 9.12 Buttons

All text buttons are pills (`radius-full`) with `ui-strong` labels, `motion.hover` fills and
`motion.press`.

| Variant | Rest | Hover | Press | Use | rune-kit |
|---|---|---|---|---|---|
| primary | `primary` fill, `on-primary` text | `primary.hover` | `primary.press` + `shadow.press` | the one main action on a surface | `ButtonVariant::Contrast` |
| outline | `shadow.ring`, `ink` text | `fill.hover` | `fill.press` | the second choice | `Outline` |
| ghost | none, `ink` text | `fill.hover` | `fill.press` | the third choice, toolbars | `Ghost` |
| quiet | none, `ink.secondary` text | `fill.hover`, `ink` | `fill.press` | low-stakes actions in rows | `GhostMuted` |
| danger | none, `danger` text | `danger.wash` | | destructive actions in menus and dialogs only | `Danger` restyled |

| Size | Height | Padding x | Label | Icon |
|---|---|---|---|---|
| sm | 24 | 10 | `label` | 12 |
| md | 28 | 12 | `ui-strong` | 14 |

- Keycaps inside buttons sit 6 after the label (`Button::shortcut` **[ok]**); on a primary
  button they use `on-primary` at 60% on `on-primary` at 12%.
- Disabled: 40% opacity, handlers dropped.
- One primary per surface.

**Icon buttons.** Squares of 20, 24 or 28 with `radius-sm`, glyph 12, 14 or 16 in
`ink.tertiary` (hover `ink.secondary` on `fill.hover`). Always `.label(..)` and `.help(..)`,
with the shortcut in the help text ("Hide sidebar  ⌘B").

### 9.13 Keycaps

`Keybind::new(&["⌘", "K"])` **[ok]**: 16 tall, min width 16, padding 0×4, `radius-xs`, `keycap`
fill, `micro` in `ink.secondary`, 2 between keys. Platform-aware labels through
`Chord::label()` (⌘ on macOS, Ctrl elsewhere) **[ok]**.

### 9.14 Chips

28 tall (24 in the header), `radius-full`, padding 0×10, `ui-strong` or `mono-sm` in
`ink.secondary`, optional 12 leading glyph and 10 chevron. Ghost at rest, `fill.hover` on hover.
A chip is a trigger (picker or copy), never a toggle.

### 9.15 Menus and popovers

- `rune_kit::Menu`, `Select`, `Popover` **[ok]**, all needing `rune_kit::root(body, layer)` at
  the window root.
- `surface.raised`, `radius-lg`, `shadow.pop`, padding 4. Items 30 tall,
  `radius-sm`, padding 0×8, `ui` `ink`; hover `fill.hover`; a 16 check lane on the left when
  the menu has a current value; keycaps on the right in `ink.secondary`; destructive items in
  `danger`, last, after a `line` divider.
- Open on `motion.snap` from the trigger (scale 0.98 → 1 + fade); close on the `motion.fade`
  exit. Filtering and keyboard movement are instant.
- Native row context menus (`Tx::popup_menu`) are fine where no custom content is needed.

### 9.16 Tooltips

`El::help("text")` everywhere **[ok]** (native timing on macOS). One line, sentence case, with
the shortcut after two spaces: "Stop  esc". Never put essential information only in a tooltip.

### 9.17 Toasts

- Top right of the main pane, 12 under the header and 12 from the right edge (never on the
  composer); 340 wide; at most 3, newest on top, 8 apart. `ToastStack` **[ok]**.
- `surface.raised`, `radius-lg`, `shadow.pop`, padding 12×14; status glyph +
  title in `ui-strong` + one line in `caption` `ink.secondary`; optional sm buttons.
- Enter on `motion.arrive`, dropping 6 from above; exit on `motion.fade`. Auto-dismiss pauses on hover.

| Kind | Glyph | Example | Actions | Lifetime |
|---|---|---|---|---|
| Needs you elsewhere | ringed blush dot | "Fix flaky reconnect wants to run cargo test" | Allow once, Open ⌘⇧A | until answered or opened |
| Failed elsewhere | `danger` cross | thread title + first line of the error | Open | 8s |
| Finished elsewhere | ink dot | thread title | Open | off by default |
| Command error | `danger` cross | the server's message verbatim | | 8s |
| Confirmation | none | "Copied path" | | 1.5s, a 28 pill centred 12 above the composer stack instead of top right |

At most one toast per thread; a newer one replaces it.

### 9.18 Banner

40 tall slot under the header across the column: `surface.soft`, `radius-full`, 8 margin,
padding 0×14, glyph + one sentence in `caption` `ink.secondary` + ghost sm action.

- Offline: hollow ring breathing + "Lost connection to the mikage server. Retrying in 4s." +
  "Retry now  ⌘R". After the server refuses: `danger` cross + "mikage server refused the
  connection." While offline every live glyph becomes `Unknown`, timers freeze, shimmer stops,
  the composer is disabled with the draft kept, and cached state stays readable.
- Closed thread: "This thread is closed." + "Reopen" **[protocol]**.

### 9.19 Inbox view

The operator's home: everything working or waiting, across projects. Opened with ⌘I or the Inbox
row.

- Header: "Inbox" in `title`, and on the right a live summary in `caption` with `mono-sm`
  numbers: "3 working · 2 waiting".
- Body: the wide lane (880), top padding 40, three sections: **Needs you**, **Working**,
  **Recent** (unread, failed and stopped from the last 24h). Section title in `title` + count in
  `mono-sm` `ink.tertiary`, 12 above the rows, 32 between sections. Empty sections are hidden.
- Row: 36 tall, `radius-sm`, padding 0×8. Columns: glyph 14 · 8 · title `ui-strong` (flex,
  `truncate_fade`) · project and harness in `caption` `ink.tertiary` (160) · current step in `ui`
  `ink.secondary` with shimmer on working rows (240, `truncate_fade`) · time in `mono-sm` (56,
  right-aligned).
- The selected Needs-you row expands in place into the approval card (9.11), or the question
  panel with its own answer field; j and k move the selection instantly and expand the next.
- Footer hint row, 28, pinned to the bottom of the pane in `caption` `ink.tertiary`:
  "j k move · ↩ allow once · ⌘↩ always · ⌘⌫ reject · o open".
- Empty: the sleeping logo at 40, "All quiet." in `title`, "Nothing running, nothing waiting."
  in `ui` `ink.secondary`, ghost "New thread  ⌘N".

### 9.20 Command palette

- ⌘K. 576 wide, top at 25% of the window (at most 90% of the window less 420, at least 10%),
  at most 420 tall, `surface.raised`, `radius-xl`, `shadow.overlay`, `scrim` behind.
- Input 48 tall, `body`, placeholder "Search threads, projects and actions" in
  `ink.tertiary`; a `line` under it.
- Rows 36: status glyph + title `ui` + project in `caption` `ink.secondary` + keycap on the
  right. Groups: Threads (attention order, then recency), Projects, Actions. Max 8 visible rows,
  then it scrolls.
- `Combobox` / `PopupList` with `rune_kit::search` **[ok]**. Opens on `motion.snap` from scale
  0.98; filtering is instant. Empty: "Nothing called "foo"." and "New thread "foo"  ↩".
- Actions that open a page end in a chevron: "New thread in..." lists the current project
  first ("Current · ROOT"), then "No project  ⌥⌘N", then the other projects, each with its badge
  and root on a second line. "Add project" lists Sources, each a 16 glyph, a name and a line
  of `caption` `ink.secondary`: "New project", "Open folder…" and "Clone from URL". The first
  and the last are dialogs (480 wide, the Add provider fields): Name and Location, or Git URL and
  Destination, with "Choose…" beside the path, a `caption` line under them ("Creates PATH",
  or the refusal in `danger`), Cancel and "Create" or "Clone" ("Creating…", "Cloning…").
- A clone is a banner row under the header: the breathing ring, "Cloning NAME · Receiving
  objects · 40%" and Cancel; a failed one a `danger` cross, "Failed to clone NAME: MESSAGE"
  and Dismiss; a finished one a check, "Cloned NAME", Dismiss and "Open project".
- "In messages" comes last. A row is the thread's title over "You: …" or "Agent: …" in `caption`
  `ink.secondary`, one line, matches in semibold and never tinted, with the message's age on the
  right.

### 9.21 Inspector and diffs

- `SplitView::inspector`, `bg.page`, a 52 bar holding the tab strip, then maximize, the terminal
  toggle and the panel toggle at the right. The strip has one tab, "Diff" (24 tall, `fill.hover`,
  file-diff glyph that turns into a close cross on hover, "Close Diff"), then a 24 "+" icon
  button, "Add panel surface", whose menu lists Terminal T and Diff D.
- With the Diff tab closed the panel shows the launcher: "Open a surface" in `ui-strong` `ink`,
  centred over a 320 wide list of 32 rows (16 glyph in `ink.secondary`, name in `ui` `ink`,
  keycap at the right): Terminal T opens the terminal drawer, Diff D reopens the tab. The bare
  letters work while nothing editable has focus. Showing the panel again (⌘D) reopens Diff.
- **Diff**: stacked `DiffView` **[ok]** in unified mode, with the changed files as an optional
  pane at its right (`FileTree` in a `Tree` **[ok]**: a `line` rule, 40% of the panel between 160
  and 280, "Files" in `label` with the count and a fold-all button on a 32 row, then `caption`
  rows with chevrons on folders and the header's status glyph on files),
  `mono`, sticky file headers in `label` with counts and a status glyph before the path: file-plus
  in `diff.add` for an added file, file-minus in `diff.del` for a deleted one, file-diff in
  `ink.secondary` otherwise (no square status badges), monochrome colours from 4.6 (set through
  `TextRoles.added/removed` **[ok]**; line fills from the kit **[verify]**, fallback: tinted
  mode). Empty: "No changes yet" in `title` and "The diff appears when an agent edits a file." in
  `ui` `ink.secondary`. **[protocol]** per-worktree diffs.
- **Comments**: pointing at a line shows a 16 plus in the gutter (`primary`, `on-primary`);
  selected lines fill with `surface.soft`. The box sits under them, 12 in from the sides:
  `surface.float`, `radius-md`, a `line.strong` ring that turns `focus` while typing, two to nine
  lines of `ui`, then "⌘↩ to add" in `caption` `ink.tertiary`, Cancel and Comment. A saved comment
  is the same card with a 14 message glyph and a remove cross on hover. In the composer each is a
  28 row like a file's: glyph, file name in `row-strong`, lines in `caption`, remove.
- **Run**: the selected run as a two-column list, keys in `caption` `ink.tertiary`, values in
  `mono-sm` `ink`: session, harness, started, duration, steps, stop reason, tool call ids.

### 9.22 Empty states

Shared shape: logo, one line of `display` or `title`, one line of `body` `ink.secondary`, one
action, one keyboard hint. No illustrations, no starter-prompt grids.

| Where | Logo | Headline | Line | Action |
|---|---|---|---|---|
| No projects | 48, awake | Point me at a folder. | mikage runs coding agents in your projects. Each thread gets its own worktree. | the welcome page (10.1): the sources (9.20) as rows, and Start without a project  ⌥⌘N |
| Inbox, nothing going on | 40, asleep | All quiet. | Nothing running, nothing waiting. | New thread  ⌘N |
| New thread / nothing selected | none | the hero (10.2) | | the composer |
| Inspector, no changes | none | No changes yet | The diff appears when an agent edits a file. | |
| Palette, no results | none | Nothing called "foo". | | New thread "foo"  ↩ |
| Fatal (state failed to load) | 72 at 50% | Something went wrong | the error in a `mono` well | Copy details |

Stack: centred, max 420 wide, at 38% of the pane height; logo, 24, headline, 8, line, 24,
action, 12, hint.

### 9.23 Logo

The ghost in `crates/mikage-ui/src/logo.rs`: a round head, a three-scallop hem, two eyes cut
from the ground, `logo.cheek` cheeks, and a soft shadow (`ink.strong` at 35%) beneath, fitting
the name.

| Size | Where | Behaviour |
|---|---|---|
| 18 | sidebar footer, next to "mikage" | blinks every 5 to 7s while any run is working (the heartbeat); asleep (closed arcs) when offline |
| 40 | Inbox, all quiet | asleep: closed arcs, shadow at 20% |
| 64 | launch (10.9) | awake, still; fades in after 400 ms |
| 48 | welcome (10.1) | awake, still |
| 72 | fatal | awake, one blink on appear, then every 5 to 7s; press squashes to (1.06, 0.94) on `motion.pop` |
| app icon | dock | white ghost and blush cheeks on a black squircle, the same in both themes |

- Colours: body `ink.strong`, eyes = the ground it sits on, cheeks `logo.cheek`. Never
  recoloured, outlined or placed on a fill other than a ground.
- Clear space: 25% of the size on every side. Below 16, drop the shadow and cheeks.
- Wordmark: "mikage", lowercase, `ui-strong` in the sidebar, `display` on the about screen.
- Blinking and sleeping need the eyes as separate elements over the body (`El::cycle` or timed
  `scale_motion`) **[helper]**; ship the static mark first.

### 9.24 Find bar

- ⌘F over a thread. rune-kit's `FindBar` (floating: `surface.raised`, `radius-md`,
  `shadow.pop`) **[ok]**, 340 wide, pinned 12 below the header and 12 from the right edge of
  the main pane.
- Search icon, query (placeholder "Find in thread"), "N of M" or "No matches" in `small`
  tabular figures, then Previous, Next and Close icon buttons with their keys in the tooltip.
- Matches sit on `find.match`, the current one on `find.current`, painted behind the glyphs
  without reflowing text (`TextHighlight`, `Markdown::highlights`). Moving to a match opens
  the fold, row or "Show all" that hides it and centres it unless it is already in view.
- ⌘F with the focus in the diff panel docks the same bar above the patches instead (inline:
  the patches' full width over a `line` hairline, no shadow), with the placeholder "Find in
  diff".

### 9.25 Worktree setup card

The last block of the transcript while a thread's worktree is fetched, checked out and set
up, and after that failed or was cancelled. No surface: it reads as a work group (9.6).

- Header, 24 tall: "Setting up worktree…" in `body`, shimmering; "Worktree setup failed" in
  `danger`; "Worktree setup cancelled" in `ink.secondary`. The time so far, or the time it
  took, sits at the right in `mono-sm` `ink.tertiary`. A `line` hairline follows.
- One 24-tall row per stage: a 16 glyph (check `ink.tertiary` when done, the working arc when
  running, cross `danger` when failed, the stopped bar when cancelled, dashed circle
  `ink.disabled` when it has not run), 6, then "Fetch base branch" or "Check out files" in
  `body`, or the setup command in `mono`; `ink.secondary` when it has run, `ink.tertiary`
  when it has not, shimmering while it runs. Its time is at the right like the header's, in
  tenths under ten seconds.
- Output, under the running command and indented to its text: a well (`surface.recessed`,
  `radius-md`, padding 8×10) of exactly four `mono-sm` lines, `ink.secondary`, each on one
  line and faded at the edge, so the card does not jump as lines arrive.
- A failure's message is a well of its own under the stages.
- "Cancel", outline sm, while it runs.

## 10. Screens

Full ASCII wireframes with dimensions live with the design working files; these recipes are
the rules they follow.

### 10.1 No projects

Sidebar shows the title bar, the nav rows and the footer. Main pane: the welcome page, a
left-aligned column 560 wide that scrolls when the window is short. It is shown whenever
there is no project, and nothing stores that it was seen.

- Logo 48, then "Point me at a folder." in `display` `ink.strong`, the one wink, and under it
  the summary in `body`: "You're set." in `ink` and "2 agents ready." in `ink.secondary`
  ("Set up your agents. Install one or sign in." when none is ready, "Looking for your
  agents…" while the first checks run).
- Sections sit 32 apart under a `label` `ink.tertiary` heading: **Agents**, with a ghost
  "Refresh" on the right, and **Projects**.
- Rows are 40 tall with 12 padding and 12 gaps: an 18 mark, the name in `row-strong`, a
  `caption` `ink.secondary` detail that fades when it runs out of room, and the trailing
  state or action. Agents: a check and "Ready"; "Not signed in" with an outline sm "Sign in";
  a failed check with "Details"; "Checking…". Agents that are not installed fold under
  a 32 tall "N not installed" row and say which program is missing from PATH. The page never shows
  an install command that mikage's own documentation does not give.
- Projects: the line "mikage runs coding agents in your projects. Each thread gets its own
  worktree." in `caption`, then the three sources (9.20) as rows with their glyph, name,
  detail and a chevron, hovering on `fill.hover`; then a quiet "Start without a project"
  with its keycaps.

Dropping a folder on the
window (`El::on_drop_files` **[ok]**) adds it; the 2pt dashed `ink.tertiary` outline inset 8
while dragging is not built.

### 10.2 New thread (hero)

The default view when nothing is selected, using the last project.

- Header shows only the project crumb.
- Headline in `display` `ink.strong`, centred: "What should we build in **mikage**?" The
  project name is an inline picker with a 1pt dotted underline in `ink.tertiary` **[verify]**
  (fallback: solid underline in `line.strong`). Its top sits at 34% of the pane height.
- Composer centred 20 below, column width, placeholder "Ask anything. @ files, / commands",
  footer: attach, model chip, send.
- 6 below the card, a quiet row in `ui` `ink.tertiary`: the workspace chip, folder + "New
  worktree" or "Current checkout", on the left, which opens a 320 menu with a line on each;
  the branch chip (⎇ main, not for a checkout) and the permission chip on the right. Nothing else under it.
- On first send the composer moves to the dock with `motion.morph`
  (`El::matched("composer").matched_motion(..)` **[verify]**) while the headline and the row
  under the card fade out on the `motion.fade` exit. Fallback: cross-fade over 0.3s.

### 10.3 Thread

Header, transcript of runs (7.3), composer stack (7.4). The latest run's footer is visible.

### 10.4 Running run

The last run's work group is open and live: rows appear on `transition_motion` **[ok]**, the
newest in-progress row shimmers, the thinking row shows its preview, the answer streams under
the rows, and the send button is Stop. The run opens with "Working for 12s" in `body`
`ink.secondary` (ticking each second, "Stopping…" or "Not responding to stop" with Force stop
after a stop) over a 1pt rule, the same place "Worked for 12s ›" takes when it finishes; until
the agent's first output a shimmering "Thinking" row sits under the rule. The transcript
is a growth stack and the live answer a streaming row (`motion.stream`), so rows ease in and
words fade in behind a feathered edge.

### 10.5 Pending approval

The approval card sits at the end of the running run (9.11) and the composer stays, its
placeholder "Send feedback to decline this request"; a question docks its panel above the
composer instead. The sidebar row shows `NeedsYou` and floats to the top of its project; the
Inbox count pill appears.

### 10.6 Inbox

See 9.19.

### 10.7 Offline and failed

Offline: banner (9.18) plus every live glyph `Unknown`. Failed run: inline block (9.8). A failed
command: toast (9.17). Never a modal alert, except confirming Close on a thread with a running
run, which uses a `Dialog` with "Stop and close" (danger) and "Cancel".

### 10.8 Settings

A window over the scrim, 40 from the top and bottom edges and at least 40 from the sides, at
most 1280 wide and centred, `radius-xl`: a 240 nav on `bg.sidebar`, a 1pt seam, then the
48 header ("Settings / PANE" and close) over the pane, whose content column is at most 848.

Appearance shows the colour scheme cards over the theme cards. A theme card is 186 wide, four to a
row: an 84-tall preview split between the modes the theme supports, its name with a swatch per mode
(the canvas with the accent in the middle), and a chip per mode with a check when chosen. The card
in use has a 2pt `focus` outline.

### 10.9 Launch

Until the app has connected and applied the replay it shows no sidebar and no empty state, so it
never flashes "Point me at a folder." or a hero. The whole window is `bg.page` and drags the
window. For the first 400 ms that is all, so a fast start goes from a blank frame straight to the
real screen. Then, on `motion.fade`, the 64 logo, centred in the window, and 24 below it the
working arc beside "Starting mikage…" (while it starts a server) or "Connecting…" in `caption`
`ink.tertiary`. Under Reduce Motion the arc holds still. A failure ends it: the banner (9.18)
and the footer's red dot take over.

## 11. Motion

Motion explains state; it never decorates. Things you do get a small response; things the agent
does glide, fade or shimmer; things you repeat many times a day (switching threads, moving a
selection, filtering, hovering) are instant. Every spring has zero bounce; the logo's press is
the one exception.

| Token | Value | Rune | When |
|---|---|---|---|
| `motion.instant` | no animation | `Tx::instant()` | thread switch, keyboard selection, palette filtering, tab switch, sidebar toggle by key, scroll jumps |
| `motion.hover` | instant in and out | `hover_motion_within(Anim::INSTANT, Anim::INSTANT)` on the root | hover fills, hover-revealed actions |
| `motion.fade` | tween 150ms in, 110ms out | `motion::CSS_ENTER` / `CSS_EXIT` | header hairline, menu and toast exits, hero fade-out |
| `motion.handoff` | out 90ms, then in 140ms | `Curve::tween(0.09, Easing::EXIT)`, then `Curve::tween(0.14, Easing::EASE_OUT).delay(0.09)` **[helper]** | one label or glyph replacing another in place: Thinking → Thought for 12s, Working → Stopping…, send ↔ stop, marker → receipt. The old is gone before the new appears |
| `motion.press` | scale 0.97 down instantly, back on `SNAP` | `press_motion` | buttons, chips, send |
| `motion.snap` | Spring(0.25, 0) | `motion::SNAP` | check marks, segmented thumbs, menus and the palette opening |
| `motion.settle` | Spring(0.30, 0) | `motion::SETTLE` | disclosure height, fold to summary, status strip, chevron turn |
| `motion.arrive` | Spring(0.30, 0), 6 rise + fade | `motion::SETTLE` + `Transition::offset(0.0, 6.0)` | the needs-you glyph appearing, toasts in |
| `motion.reflow` | Spring(0.40, 0) | `motion::REFLOW` | sidebar re-sort, rows below a fold sliding, composer growing, summary counts |
| `motion.glide` | Spring(0.32, 0), exit `GLIDE_EXIT` | `motion::GLIDE` | sidebar and inspector open and close by pointer |
| `motion.morph` | Spring(0.40, 0); faces: in 6 rise + fade on Spring(0.40, 0), out fade on Spring(0.15, 0) | `Spring::new(0.4, 0.0)`; faces `Transition::asymmetric(..).springs(..)` **[ok]** | hero composer to dock |
| `motion.stream` | growth Spring(0.32, 0), 24 feathered edge, 180ms word fade | `El::growth(GrowthSpec::default())` on the transcript, `.streaming(live).adaptive_stream(8.0)` on the live answer, `Markdown::reveal(0.18)` **[ok]** | streamed answers and arriving rows |
| `motion.pop` | Spring(0.25, 0.15) | `motion::POP` | logo press only: the one bounce |

Rune's own `motion::MORPH` and `motion::POP` bounce; use them only where this table says.

Loops (all stop off screen, under Reduce Motion, and while offline):

| Token | Spec | Rune |
|---|---|---|
| `motion.shimmer` | a 48 bright band sweeping left to right at 190 per second, so every label sweeps at the same speed; dim `ink.tertiary` to lit `ink.strong` | `El::looping(LoopSpec::slide(..).easing(Easing::LINEAR))` + `clip_fade_x` over a dim copy of the label **[helper]**, after `rune/src/runtime/tests/shimmer.rs` |
| `motion.spin` | the working arc, 0.9s per turn, linear | `rune_kit::Spinner` restyled, or a canvas arc with `looping` **[ok]** |
| `motion.breathe` | opacity 0.35 ↔ 1, 1.6s | `El::cycle(Cycle { .. })` **[ok]** |
| `motion.blink` | eyes scale y to 0.1 and back over 120ms, every 5 to 7s (jittered); 2s while thinking | `El::cycle` on the eye elements **[helper]** |
| `motion.tick` | live timers update once a second without rebuilding the view | `Live<T>` + `live_text` **[ok]** |

Rules:

- Nothing animates on the first frame (`El::motion` guarantees it) **[ok]**.
- Animate transform, opacity, fill and layout only. Never animate text size or weight.
- Exits are faster than entrances.
- Two labels never show at once in one place: they hand off.
- Streamed text fades in by word, never by character, and never behind a caret.
- Reduce Motion (`cx.is_reduced_motion()`): every travel becomes `REDUCED_FADE`, streamed words
  appear at once (`reveal(0.0)`), the shimmer becomes static `ink.secondary` text with a
  trailing "…", the arc becomes a static three-quarter ring, breathing and blinking stop.

## 12. Keyboard

Bound through `Keymap::new().bind(..).bind_when(.., context, ..)` with contexts set by
`El::key_context`: `Sidebar`, `Transcript`, `Composer`, `Approval`, `Inbox`, `Palette` **[ok]**.
`mod` is ⌘ on macOS and Ctrl elsewhere.

| Action | Keys |
|---|---|
| Command palette | ⌘K |
| Find in thread / next / previous match | ⌘F / ↩ or ⌘G / ⇧↩ or ⇧⌘G |
| Inbox | ⌘I |
| Thread 1 to 9 in sidebar order | ⌘1 … ⌘9 |
| Previous / next thread | ⇧⌘[ / ⇧⌘] (↑ / ↓ move the focus ring in the Sidebar) |
| Back / forward | ⌘[ / ⌘] |
| Rename thread | F2 |
| Next thing that needs you | ⌘⇧A |
| New thread / in another project | ⌘N / ⌘⇧N |
| Focus composer | ⌘L, or any printable key when nothing has focus |
| Harness picker | ⌘J |
| Send / newline | ↩ / ⇧↩ |
| Queue / steer while running | ↩ / ⌘↩ |
| Stop run | esc (composer empty or unfocused), ⌘. |
| Allow once / always allow / reject | ↩ (approval focused) / ⌘↩ / ⌘⌫ |
| Open from Inbox | o |
| Diff inspector / inspector | ⌘D / ⌥⌘I |
| Open worktree in editor / copy path | ⌘E / ⌘⇧C |
| Retry failed run | ⌘R |
| Close thread | ⌘W (undo toast for 5s) |
| Toggle sidebar | ⌘B |
| Zoom in / zoom out / actual size | ⌘= / ⌘- / ⌘0 |
| Keyboard sheet | ? (outside text fields) |

Shortcuts are always shown somewhere: on the button (keycap), in the menu (right column) or in
the tooltip.

## 13. Accessibility

- **Contrast.** All text is at least 4.5:1 against the surface it sits on, in both themes.
  Measured minimums across `bg.sidebar`, `bg.page`, every `surface.*`, and hovered and selected rows: `ink.strong`
  16.3 / 16.2, `ink` 13.7 / 14.2, `ink.secondary` 6.8 / 6.4, `ink.tertiary` 5.3 / 4.9,
  `blush` 7.9 / 4.9, `danger` 6.3 / 4.8, `on-primary` on `primary` 17.4 / 18.9 (dark / light).
  The tinted diff pairs are at least 5.2 on their washes.
- **Non-text contrast.** The focus ring (`focus`) is at least 4.4:1 against every surface.
  Status glyphs differ by shape, not only colour. `ink.disabled` is only for disabled controls.
- **The contrast test.** `theme::tests::contrast` computes the WCAG ratio for every text token on
  every surface token, and hovered and selected rows, for every built-in theme and mode, and fails
  under 4.5. It also checks syntax hues on the page and `on-primary` on `primary`. Any palette
  change must keep it green. Colours a theme file sets itself are not checked.
- **Never colour alone.** Status has a glyph and a word; diffs have `+` and `−` gutters;
  approve and reject differ by fill, order and words.
- **Focus.** Keyboard focus shows a 2pt `focus` ring with 2pt offset and matching radius
  (`El::focus_ring`, `keyboard_focus_only`) **[ok]**; pointer focus shows none. Focus order
  follows reading order: sidebar, header, transcript, composer stack.
- **Labels.** Icon-only controls always carry `.label(..)` and `.help(..)`. Status glyphs carry
  the status word. Every element a test or script drives carries a stable `.key(..)`.
- **Hit targets.** At least 24 × 24; rows are 30 and 36.
- **Text size.** Nothing under 11; `micro` is for keycaps and badges only. Prose is 14.
- **Motion.** Honour Reduce Motion (section 11). No looping motion outside the status
  vocabulary, the shimmer and the logo.
- **Announcements.** A new approval and a failed run are announced to assistive technology
  **[verify]** (fallback: the toast and the window title carry it).
- **Selection.** Prompts, answers, commands and errors are selectable and copyable.

## 14. Do and don't

| Do | Don't |
|---|---|
| Keep the reading column at 644 and let code break out to 880 | Stretch prose across the whole pane |
| Put the user in a bubble and the agent on the page | Give the agent a bubble, an avatar or a name label |
| Name each finished step in one line ("Thought for 4s", "Ran 3 commands") and fold the run into "Worked for 41s · 9 steps" | Leave every tool call expanded after the run ends |
| Use blush only for "needs you" | Use blush for running, selected, new or success |
| Tell status by glyph, motion and a word | Tell status by colour alone, or add a new status colour |
| Use `ink.secondary` for machinery and `ink` for content | Make tool rows as loud as the answer |
| Shimmer the one active row | Put spinners in the transcript |
| Show the keycap next to the action | Ship a shortcut nobody can discover |
| Make keyboard navigation instant | Animate thread switches or list selection |
| Use one primary button per surface | Put two filled buttons side by side |
| Turn the composer into the approval while one is pending | Show approvals in a modal or let them scroll out of reach |
| Take focus for an approval only when the composer is empty | Let a half-typed ↩ approve a command |
| Outline shapes with 0.5 rings and get depth from the surface ladder | Draw 1pt borders around cards, or shadows on cards that do not float |
| Let springs land without a bounce, and hand one label off to the next | Bounce working UI, or cross-fade two labels over each other |
| Use the token names from `tokens.json` | Write raw hex, raw sizes or `tok::accent(..)` in view code |
| Write sentence case, verbs first, exact numbers | Use Title Case, "OK", exclamation marks or "Oops" |
| Keep the logo to empty states, the footer and the thinking eyes | Scatter the mascot or illustrations through the working UI |
| Override every rune-kit accent role | Let a blue default leak into focus, links or the unread dot |

## 15. Protocol needs

The design works with today's protocol through the fallbacks above. These additions unlock the
rest:

| Need | Unlocks |
|---|---|
| Timestamps on records (`Record { at, .. }`) | durations after restart, "waiting 0:34", relative ages, Inbox's Recent section |
| Tool call kind and raw input | icons without guessing, grouping, the approval command well |
| Worktree branch name and diff summary | worktree chip, diff chip, edit counts, the inspector |
| Thread rename and reopen | inline rename, the closed-thread composer |
| Available harnesses from the server | the harness picker list |
| Reject with feedback | typing into the composer to reject with a note |

## 16. Rust mapping

### 16.1 Dependencies

- Add `rune-kit` with `cargo add`, from the **same git URL and rev** as `rune`, with
  `default-features = false, features = ["markdown", "syntax"]` (plus `ansi-log` when tool output
  lands). Two revs means two copies of Rune.
- Add `serde_json` as a dev-dependency of `mikage-ui` for the token sync test.
- Move `lib.rs` from `rune::run(AppSpec)` to
  `rune::App::new(spec).chrome(Chrome { .. }).keymap(keymap()).run()`.

### 16.2 Modules

One type per file, named after the type. View functions live in a file named after their
component. `lib.rs` declares `mod theme;` and `mod component;` and imports their common names
in its top-level `use` block so child modules inherit them with `use super::*`.

```
crates/mikage-ui/src/
  theme.rs                     Theme, mod declarations, tests
  theme/gallery.rs             Gallery: the built-in themes and the ones read from files
  theme/skin.rs                Skin: a named theme, with a Look per mode it supports
  theme/look.rs                Look: the Palette, Kit, syntax and terminal colours of one mode
  theme/seed.rs                Seed: derives a Palette from a canvas, an accent and overrides
  theme/theme_file.rs          ThemeFile: a theme as JSON, with HexColor for its colours
  theme/tone.rs                Tone: dark or light
  theme/swatch.rs              Swatch { dark, light }
  theme/color.rs               one Swatch const per colour token, and ALL
  theme/palette.rs             Palette: every colour for one mode
  theme/kit.rs                 the rune_kit::Kit built from a Palette
  theme/syntax.rs              the SyntaxTheme built from a Palette
  theme/ansi.rs                the terminal colours built from a Palette
  theme/typography.rs          one TextStyle const per type style
  theme/space.rs               one f32 const per spacing token
  theme/radius.rs              one f32 const per radius token
  theme/shadow.rs              one fn per shadow token, ring and well
  theme/elevate.rs             Elevate: puts a shadow token on an El
  theme/motion.rs              one const per motion token, and face()
  component.rs                 mod declarations
  component/<type>.rs          Activity, Button, ButtonSize, ButtonVariant, ComposerFace,
                               ComposerMode, Meta, Placement, SendState, Status, ThreadRow,
                               WorkKind (16.4)
  component/<view>.rs          sidebar, header, user_message, answer, work, rail, shimmer,
                               keycap, chip, icon_button, run_footer, composer, approval,
                               toast, banner, now, command_palette, inspector, empty_state
  logo.rs, mood.rs             the mark and its Mood
  view.rs                      composition only: shell, routing between hero, thread and Inbox
```

### 16.3 Theme

A theme (`Skin`) has a `Look` for each mode it supports, built once and kept for the life of the
app. Each is built in one direction: a `Palette`, then the `Kit`, syntax and terminal colours made
from it. The palette is Ink's, `tokens.json` → `color` consts → `Palette`, or one derived by `Seed`
from a canvas and an accent. `Theme` borrows the look for the mode in use, so choosing another
theme takes effect on the next frame. Views take `&Theme` and never resolve a colour themselves.

`Seed` steps the surfaces from the canvas in OKLab, tints the inks with the canvas's hue, and
makes `primary`, `focus`, `link` and `selection` from the accent. `blush`, `danger` and the diff
hues keep their meaning in every theme. Each text colour is moved until it is readable on
every surface and on a selected row. A theme's `colors` then replace single tokens by name.

Token names map to Rust names mechanically: drop the family prefix where Rust already has one,
replace `.` and `-` with `_`, and upper-case consts (`ink.secondary` → `color::INK_SECONDARY`
and `Palette::ink_secondary`; `space-2.5` → `space::SPACE_2_5`; `radius-lg` → `radius::LG`;
`mono-sm` → `typography::MONO_SM`; `shadow.float` → `shadow::float`).

`color.rs` holds one `Swatch { dark, light }` per token, packed `0xRRGGBBAA` with the same
values as `tokens.json`, plus `ALL`, pairing each with its token name for the sync test.
`Palette` has one `Color` field per token, and the `Tone` it is for (four colours shown):

```rust
#[derive(Debug)]
pub(crate) struct Palette {
  pub(crate) bg_page: Color,
  pub(crate) bg_sidebar: Color,
  pub(crate) ink: Color,
  pub(crate) ink_secondary: Color,
  pub(crate) tone: Tone,
}

impl Palette {
  pub(crate) fn tokens(tone: Tone) -> Self {
    Self {
      bg_page: color::BG_PAGE.resolve(tone.dark()),
      bg_sidebar: color::BG_SIDEBAR.resolve(tone.dark()),
      ink: color::INK.resolve(tone.dark()),
      ink_secondary: color::INK_SECONDARY.resolve(tone.dark()),
      tone,
    }
  }
}
```

`kit::build` makes a `Kit` from the palette so rune-kit widgets paint
with mikage's roles and no blue default survives:

```rust
pub(crate) fn build(p: &Palette) -> Kit {
  let mut kit = Kit::from_palette_focus(
    PaletteSeed {
      accent: p.ink,
      bg: p.bg_page,
      fg: p.ink,
    },
    PaletteFocus::Ink,
  );

  let c = &mut kit.c;
  (c.bg_accent, c.icon_accent, c.text_accent) = (p.primary, p.ink, p.ink);
  (c.border_base, c.border_focus, c.border_strong) =
    (p.line, p.focus, p.line_strong);
  (c.hover, c.pressed, c.scrim) = (p.fill_hover, p.fill_press, p.scrim);

  kit.elevation.floating = shadow::pop(p).to_vec();
  kit.elevation.overlay = shadow::overlay(p).to_vec();
  kit.elevation.raised = shadow::float(p).to_vec();
  kit.motion.hover = Some((Anim::INSTANT, Anim::INSTANT));
  kit.motion.overlay = motion::SNAP;
  kit.radius = Radius {
    lg: radius::LG,
    md: radius::MD,
    sm: radius::SM,
    xl: radius::XL,
    xs: radius::XS,
  };

  kit
}
```

Point `c.info`, `roles.link`, `roles.added` and `roles.removed` at ink the same way. `Theme`
is then six plain fields:

```rust
#[derive(Clone, Copy)]
pub(crate) struct Theme {
  pub(crate) ansi: &'static Ansi,
  pub(crate) dark: bool,
  pub(crate) kit: &'static Kit,
  pub(crate) palette: &'static Palette,
  pub(crate) reduced_motion: bool,
  pub(crate) syntax: &'static SyntaxTheme,
}

impl Theme {
  pub(crate) fn from_cx(cx: &Cx<State>, s: &State) -> Self {
    let tone = Tone::of(s.preferences.appearance.dark(cx.system_dark()));

    Self::new(s.look(tone), cx.is_reduced_motion())
  }
}
```

Type styles are consts, `TextStyle::new(size, weight).lh(line)`, with `.tracking(..)`,
`.family(Family::SystemMono)` and `.features("'tnum' 1")` where section 5 says
(`UI = TextStyle::new(13.0, 400.0).lh(16.0)`, `BODY = TextStyle::new(14.0, 400.0).lh(22.0)`).

Shadows are fixed arrays, back to front, so a view never allocates for one. Each floating token
is `[far, near, ring, top]`; in light mode the top edge is `Shadow::default()`, which draws
nothing. `ring` and `well` build the 0.5 hairlines:

```rust
pub(crate) fn ring(color: Color) -> Shadow {
  Shadow {
    color,
    spread: 0.5,
    ..Shadow::default()
  }
}

pub(crate) trait Elevate {
  fn elevate(self, shadows: &[Shadow]) -> Self;
}

impl Elevate for El {
  fn elevate(self, shadows: &[Shadow]) -> Self {
    shadows.iter().copied().fold(self, El::box_shadow)
  }
}
```

so a view writes `.elevate(&shadow::float(theme.palette))`. `well` is `ring` with `inset: true`.

`theme/motion.rs` re-exports rune's zero-bounce `SNAP`, `SETTLE`, `REFLOW` and `GLIDE`, and
defines the rest, including the approval's face swap:

```rust
pub(crate) const FACE_IN: Spring = Spring::new(0.4, 0.0);
pub(crate) const FACE_OUT: Spring = Spring::new(0.15, 0.0);
pub(crate) const FACE_RISE: f32 = 6.0;
pub(crate) const MORPH: Spring = Spring::new(0.4, 0.0);
pub(crate) const SHIMMER_SPEED: f32 = 190.0;
pub(crate) const WORD_FADE: f32 = 0.18;

pub(crate) fn face() -> Transition {
  Transition::asymmetric(
    Transition::offset(0.0, FACE_RISE).combined(Transition::opacity()),
    Transition::opacity(),
  )
  .springs(SpringPair::new(FACE_IN, FACE_OUT))
}
```

### 16.4 Components

Every view function takes `&Theme` first and returns `El`, reaching rune-kit through
`theme.kit`. Only the top-level views (`sidebar`, `composer`, `inbox`, `automations`, `command_palette`,
`inspector`) read `&State`, and no component owns a handler it cannot name: the caller adds
`.on_press(..)` with a `State` method. Keys follow section 9.

Variants, fields and methods are alphabetical (the `arbitrary_source_item_ordering` lint), so
an order that matters is a method, never a derived `Ord`.

| Type | Shape |
|---|---|
| `Activity` | counts per `WorkKind` for a summary row; `label()` → "Ran 3 commands · 2 reads" |
| `Button<'a>` | builder: `new(key, label)`, `disabled`, `keys`, `size`, `variant`, then `build(&Theme)` |
| `ButtonSize` | `Md`, `Sm` |
| `ButtonVariant` | `Danger`, `Ghost`, `Outline`, `Primary`, `Quiet` |
| `ComposerFace` | `Approval(ApprovalId)`, `Editor`: what the composer's surface shows |
| `ComposerMode` | `Docked`, `Hero` |
| `Meta` | `Age(String)`, `Elapsed(LiveText)`, `Waited(LiveText)` |
| `Placement` | `Composer`, `Inbox`: where an approval face is drawn |
| `SendState` | `Empty`, `Queue`, `Send`, `Stop`, `Stopping` |
| `Status` | `Failed`, `Idle`, `Limited`, `NeedsYou`, `Stopped`, `Unknown`, `Unread`, `Working`; `of_thread`, `rank` (section 8's priority), `word` |
| `Tally` | calls per `WorkKind` in first-seen order for a work-log group row; `Display` → "Changed 1 file and ran 1 command" |
| `ThreadRow` | `id`, `meta`, `selected`, `status`, `title` |
| `WorkKind` | `Edit`, `Fetch`, `Other`, `Read`, `Run`, `Search`; `infer(title)` |

Pure logic is unit-tested without Rune: `Status::of_thread`, `Status::rank`,
`WorkKind::infer`, `Activity::label`, `Tally`'s sentence, `ComposerFace` choice (including focus safety),
`option_order` and elapsed formatting.

### 16.5 Tests and scenes

- `theme::tests::tokens` parses `etc/design/tokens.json` (`include_str!("../../../etc/design/tokens.json")`)
  and asserts every colour, type, spacing, radius, shadow and motion token equals its Rust
  constant, and that no constant is missing from the file. Shadow strings go through
  `rune_kit::css::box_shadows` and compare to the arrays, ignoring empty layers.
- `theme::tests::contrast` checks every text token on every surface at 4.5:1, for every built-in
  theme (section 13).
- Each component gets a scene for the headless tooling, in both themes:
  `hero`, `thread`, `running`, `thinking`, `approval`, `question`, `question-input`,
  `question-answered`, `failed`, `limited`,
  `offline`, `inbox`, `automations`, `automations-picker`, `loading`, `no-projects`, `palette`, `inspector`, `review`, `launcher`, `worklog`,
  `picker`, `picker-setup`,
  `sidebar` (grouped, one project collapsed), `sidebar-flat`, `themes` and `palette-themes`.
  Check them with `mikage --snap out.png --scene NAME --theme dark --settle`, and with
  `MIKAGE_THEME=moss`, or another built-in theme, to see one under that theme.
- Headless tests drive components by key (`runtime.find("approval-{id}/allow-once")`) and assert
  state changes, never pixels.

## 17. How this system was chosen

Three directions were drawn and scored from 1 to 10.

| Direction | Elegance | Intuitiveness | Many agents | Feasible in Rune | Total |
|---|---|---|---|---|---|
| Calm: a centred letter, blush only for "needs you" | 9 | 9 | 6 | 7 | 31 |
| Operator: a console with Now, glyph vocabulary, keys everywhere | 7 | 7 | 10 | 8 | 32 |
| Native: macOS materials, system font, blush for live and needs-you | 8 | 8 | 6 | 5 | 27 |

Operator totals one point more, but Calm is the base: elegance and intuitiveness are the
hardest qualities to add later, and Operator's power features graft cleanly onto a calm base
while the reverse does not hold. From Operator it takes the status vocabulary, attention ordering, the Now view (now the Inbox), visible keycaps,
approval focus safety, the status strip attached to the composer, monochrome diffs and the
inspector. From Native it takes the logo's eyes as the thinking glyph, scrolling a new prompt to
the top, native tooltips and menus, folder drop, and notifications with a dock badge. It leaves
behind system materials, a system font and squircle corners, which Rune cannot yet do well or
snapshot, and blush as a "working" signal, which would make the one hue mean two things.

A later pass compared the system with a shipping agent app built on Rune and took what was
clearly better there: 0.5 ring hairlines instead of borders, 13/16 chrome against 14/22 prose,
the 16/20/32 rhythm, summary rows before detail, the composer turning into the approval,
zero-bounce springs with hand-offs, and streamed words fading in behind a feathered edge. It
kept the ink-only palette, blush as the one hue, and no blue.

## 18. Parity and divergences

Three layers decide how a screen looks. A higher layer wins.

1. **The owner's decisions.** The table below lists every deliberate departure
   from the reference app. Only the owner adds a row; an agent that wants a
   new departure proposes it in its report and builds the reference app's way
   until it is accepted.
2. **The reference app's layout and behaviour.** Structure, information
   architecture, what lives where, interactions, controls, states and copy
   follow the reference app. Start every visible change from a screenshot of
   its equivalent screen.
3. **mikage's look and feel.** Colour (§4), type (§5), space, radius and
   depth (§6), icons, the logo (§9.23), motion (§11) and voice (§3) are
   mikage's own. Matching the reference app never means taking its colours,
   fonts or brand.

| Date | Where | Decision |
| --- | --- | --- |
| 2026-12-21 | Thread details | A full-height sidebar instead of a floating card. It ends with the machine's CPU, memory and disk; usage limits are only on the Usage page. |
| 2026-12-20 | Automations | Automations are created and changed only through agents: describing one starts a thread that sets it up, and opening one goes to its thread or a new one to say what to change. There is no task form. The list and templates follow agent-first automations: template rows under "Recommended", then one quiet row per automation with its schedule and next run, Pause, Resume, Run now and Delete behind "…". |
| 2026-12-20 | Sidebar | New thread, Inbox and Scheduled rows at the top; search is a magnifier beside the collapse button. |
| 2026-12-20 | Sidebar | Unsettled threads are grouped by project by default; a setting shows one flat list. Settled threads stay on the Settled shelf. |
| 2026-12-20 | Icons | No square placeholder glyphs: tool groups use the wrench, and threads without a project use a dashed folder. |
| 2026-12-20 | Inbox | The attention view (formerly Now) is the Inbox. |
| 2026-12-20 | Settings | Each section is one bordered list with dividers, on the page background, on every pane. |
| 2026-12-20 | Settings | Everything is configurable, and agents may change any setting the app can, risky ones through an approval. |
| 2026-12-19 | Transcript | Colour is allowed in the transcript: diffs, syntax and status. |
| 2026-12-19 | Status bar | The connection dot is green when connected, yellow while connecting and red when disconnected. |
| 2026-12-19 | Projects | Opening a folder uses the native folder picker. |
| 2026-12-20 | Transcript | A finished run keeps no steps under its fold, not even edits and failures; "Worked for" opens them. |
| 2026-12-20 | Launch | Launch shows nothing for 400 ms, then the logo with a working arc and the startup phase, instead of a bare logo. |
