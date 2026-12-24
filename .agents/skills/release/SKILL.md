---
name: release
description: Cut a mikage release, from the version bump and changelog to the plain-language notes on the site's changelog page, the published tag and the Homebrew cask. Use when asked to release, ship or publish a version, prepare a release, or write or edit the site's changelog.
---

# Release

A release has two sets of notes with different readers:

| File | Reader | Holds |
| --- | --- | --- |
| `CHANGELOG.md` | Developers; also the GitHub release notes | Every change, linked to its pull request |
| `www/src/lib/releases.ts` | Anyone who uses the app, technical or not | Only what they will notice, in plain words |

Asked only for site notes, do step 3 alone.

## 1. Collect

- Start from an up-to-date `origin/master` with green CI.
- List the changes: `git log --reverse --pretty='- %s' LAST..origin/master`,
  where `LAST` is the newest `X.Y.Z` tag.
- Use the version you were given. Otherwise propose one: minor when users get
  something new, patch when they only get fixes.

## 2. Changelog

- `just bump X.Y.Z`.
- Add `## [X.Y.Z](https://github.com/terror/mikage/releases/tag/X.Y.Z) -
  YYYY-MM-DD` at the top of `CHANGELOG.md`, with the changes under `### Added`,
  `### Fixed` and `### Misc`. Leave out empty sections.
- End each entry with `(#N)`, then run `cargo run -p mikage-changelog` to link
  them.

## 3. Site notes

Add the release at the top of `RELEASES`: a one-sentence `summary`, and a
`title` and `detail` per change.

- **Include** new features, visible improvements, fixes to problems people
  could have hit in an earlier release, and speed, size or battery wins.
- **Leave out** refactors, tests, CI, dependencies, docs, and fixes to
  anything that never shipped.
- **Read the change, not its subject line.** A commit that sounds like a fix
  may only touch a test. Check behaviour against `etc/flows.md`.
- **Say what people can do now**, not what was built. No worktree, harness,
  MCP, event log, flag, file or crate names. Say "conversation" for thread,
  "agent" for harness and "its own copy of your project" for worktree.
- **Numbers are measured.** "Opening a conversation is 20% faster" needs a
  before and after from the two releases, on the same machine, with the
  commands and results in the pull request. Without them, leave the number out;
  if you cannot show it is faster at all, leave the change out.
- **Group and rank.** Several commits are often one change. Put what matters
  most first, and stop at about a dozen.
- Titles are a few words in sentence case; details are one or two short
  sentences. The voice is in `etc/design/README.md` §3.
- If nothing is noticeable, say so in the `summary` and leave `changes` empty.
  Never pad.

| Commit | Site |
| --- | --- |
| Fork a thread from a response into its own worktree | **Explore another idea.** Start a new conversation from any finished reply. The original stays as it was. |
| Build release archives with fat LTO again | **A lighter download.** mikage is about 6 MB smaller to download on Mac and Linux. |
| Merge each type's inherent impl blocks into one | Left out |

Check with `bun run format-check`, `bun run lint` and `bun run build` in
`www/`, and look at `/changelog/` at desktop and phone widths.

## 4. Land

- Run `just ci`, then open one pull request titled `Release X.Y.Z`. Show the
  user the site notes before merging: the site deploys on merge.

## 5. Publish

Publishing cannot be undone: a crates.io version can never be replaced. Run
this only when the user asked to publish, not just to prepare.

- After the merge, run `just publish` straight away, since the site's Download
  link works only once the release exists. It tags `origin/master`, so check
  that nothing else landed after the release commit.
- Follow the Release workflow with `gh run watch`. If it fails, report the
  failing job; do not move or delete the tag.
- The release job signs the update manifest with the `MIKAGE_UPDATE_KEY`
  secret (`CONTRIBUTING`, Signing), then has the released app check it
  against the primary public key in `crates/mikage-ui/src/public_key.rs`. If
  it fails at `Manifest` or `Verify Manifest`, nothing was published: once
  the secret is right, `gh run rerun --failed`. A manifest signed by another
  key is ignored by every installed copy, so never replace the secret without
  shipping the new public key first.
- Done when `gh release view X.Y.Z` lists a `.dmg` and an `.app.zip` for each
  Mac target, a `.tar.gz` for every target and `latest.json`, crates.io shows
  the version, and `curl -fsSL
  https://github.com/terror/mikage/releases/latest/download/latest.json | jq
  .release.version` prints `"X.Y.Z"`.

## 6. Homebrew

`brew install terror/tap/mikage` keeps installing the old version until
[terror/homebrew-tap](https://github.com/terror/homebrew-tap) is updated, so do
this for every release, once the tag exists.

- Work in a fresh clone in a temporary directory, on a branch named
  `mikage-X.Y.Z`.
- In `Casks/mikage.rb`, set `version`, and set each `sha256` to what
  `curl -fsSL URL | shasum -a 256` prints for that architecture's `.dmg` in
  the release.
- Check that `app` and `binary` still name what `bin/package` puts in the
  bundle, and that `depends_on macos` matches `LSMinimumSystemVersion`.
- Update the version in the `README.md` table.
- Open a pull request titled `` Update `mikage` to X.Y.Z `` with a one-sentence
  body. Its CI audits, installs and uninstalls the cask; fix what fails.
- Merge only when you were asked to. Report the link.
