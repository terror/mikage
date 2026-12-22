---
name: record-demo
description: Record a polished demo video of the mikage desktop app for a pull request description, with a visible cursor and clicks, captions, keycaps, zooms and fades. Use when a PR changes what the app shows and needs a demo or a before and after. Only for PR descriptions, not for the site, the README, docs or release posts.
---

# Record a demo

`record.py` plays a JSON timeline through the headless app, then adds the
window frame, cursor, clicks, keycaps, captions and camera with ffmpeg. Nothing
appears on screen. It needs macOS, `ffmpeg` and ImageMagick.

```sh
cargo build -p mikage-desktop
.agents/skills/record-demo/record.py demo.json after.mp4
```

Keep timelines and videos in a temporary directory; never commit them.

## Timeline

```json
{
  "steps": [
    {"t": 0.4, "type": "caption", "text": "Open another thread", "until": 2.4},
    {"t": 1.4, "type": "tap", "key": "thread-*/title/Write release notes"},
    {"t": 2.6, "type": "zoom", "key": "composer-card", "until": 5.6},
    {"t": 3.3, "type": "tap", "key": "composer"},
    {"t": 3.6, "type": "type", "text": "Mention the new sidebar too"},
    {"t": 4.9, "type": "key", "name": "Enter"},
    {"t": 6.8, "type": "key", "name": "k", "cmd": true}
  ]
}
```

- `caption` shows `text` under the window until `until`. Captions cannot
  overlap.
- `zoom` moves the camera to `key` over 0.7 s and back out at `until`. `scale`
  overrides the fit. A zoom that starts within 0.7 s of the last one's `until`
  pans straight to it.
- Every other step is a UI script event (`docs/flows.md`, UI script setup):
  `tap`, `double-click`, `secondary-click`, `move`, `drag` (`dx`, `dy`, `dur`),
  `type`, `key`. The cursor glides to each target, clicks ripple, and keys show
  as keycaps.
- `key` is an element key or a glob. Ids change on each launch, so match them
  with `*`. A key that matches nothing lists the ones on screen.

| Field | Default | |
| --- | --- | --- |
| `scene` | the scripted demo server | a `--scene` name, for a state the demo cannot reach |
| `realtime` | `false` | use the server in `MIKAGE_ADDRESS` and `MIKAGE_DATA`; keys must be exact |
| `duration` | 1.2 s after the last step | seconds |
| `fade` | `[0, 0.4]` | seconds in and out; GitHub's thumbnail is the first frame, so keep the first at 0 |
| `size`, `theme` | `[1200, 750]`, `dark` | |

With `realtime`, start `mikage serve` on a temporary data directory with a fake
agent (`docs/flows.md`, e2e setup). Never record the real data directory.

## Make it good

- Show one change in 5 to 10 seconds, starting just before it.
- Write captions of two to six words that say what the viewer gets.
- Zoom once or twice, only where the change is small. Leave 0.5 s between a
  result appearing and the next step.
- For a before and after, copy `target/debug/mikage-desktop` aside before
  changing the code, then play the same timeline through both with `--app`.
- Look at the contact sheet written beside the video (`after.png`) and fix what
  is wrong before attaching it.

## Attach it

Put `[before](before.mp4)` and `[after](after.mp4)` in a `| Before | After |`
table, or a lone `[demo](demo.mp4)`, and pass each file with `--attach` to
`gh pr create --body-file`. `gh` uploads them and rewrites the links. GitHub only
plays bare URLs, so then use `gh pr edit --body-file` to replace each
`[name](URL)` with `URL`.
