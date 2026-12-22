---
name: pull-request
description: Open or update a mikage pull request the way this repository likes them, with one focused change, a minimal description, and a before and after or a video for anything visible. Use when asked to open, write, describe or update a pull request.
---

# Pull request

A reviewer should know what changed from the title and see it from the video.

## Scope

- One change per pull request, in one commit. If the description needs "also",
  split it.
- Branch from `origin/master`, never from another open pull request.
- Run the checks AGENTS.md lists for the change, under Changes.

## Title

Say what the change does, as an instruction in sentence case, with no prefix or
full stop. It becomes the commit on master and a line in the changelog.

| Good | Bad |
| --- | --- |
| Keep dialogs open when a click misses their controls | fix: dialog bug |
| Rank permission modes with a type | Refactor access.rs and update call sites |

## Description

One or two short sentences: what is different now, and why if the title leaves
it unclear. For a fix, say what went wrong before. For a refactor, say what it
makes simpler.

No headings, bullet lists, file names to tour, test plans or check results. The
diff and CI show those.

> Clicking an empty part of Settings, Usage, the palette or a dialog closed it.
> Now only a click outside does.

## Show it

Anything a user can see needs a visual, and nothing else does.

| Change | Attach |
| --- | --- |
| Something behaves, moves or flows differently | Before and after videos |
| Something only looks different | Before and after screenshots |
| Something new, with no before | One video of it being used |

- Before is `origin/master` and after is the branch, with the same steps, size,
  theme and data.
- For the app, record with the `record-demo` skill. For a still, run
  `MIKAGE_CONFIG=$(mktemp -d) target/debug/mikage-desktop --at 1 --scene NAME
  --size 1440x900 --scale 2 --theme dark --snap after.png`.
- For the site, build it, serve it with `bunx vite preview --port 0`, and
  record a headless browser using the page. Add a phone-width still if the
  layout changes there.
- Keep videos to 5 to 10 seconds of one change, as mp4. Look at the frames
  before attaching them.
- Use demo data, never real threads, paths or tokens, and never commit the
  recordings.

## Open it

Write the description to a file beside the recordings:

```md
Clicking an empty part of a dialog closed it. Now only a click outside does.

| Before | After |
| --- | --- |
| [before](before.mp4) | [after](after.mp4) |
```

```sh
gh pr create --base master --title TITLE --body-file body.md \
  --attach before.mp4 --attach after.mp4
```

GitHub plays only bare video URLs, so replace each `[name](URL)` with `URL`
through `gh pr edit --body-file`. `gh` can print hints beside the body it reads
back; keep them out of the description.

## Finish

- Read the pull request once as a reviewer: the title, the description, the
  video, then the diff.
- Follow CI with `gh pr checks N --watch` and fix what fails.
- When the change grows, update the title, description and recordings to match.
- Merge only when you were asked to or told you may, with a squash.
