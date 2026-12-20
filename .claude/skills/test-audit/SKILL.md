---
name: test-audit
description: Audit mikage's tests for low value, redundancy, brittleness and cost, and remove or fold what does not earn its place. Use when asked to audit, prune or tidy tests, when the suite has grown, or before adding tests to a crowded area.
---

# Test audit

The bar a test must clear is in AGENTS.md under Testing. This skill applies it
to tests that already exist.

## Modes

- **Review only** (default): report findings; change nothing.
- **Edit**: when asked to prune, remove or fold tests, by owner (one crate or
  one `tests/` file at a time), never to hit a quota.

## Find candidates

1. Take a baseline: `cargo nextest run --workspace` (count and wall time) and
   the slowest twenty (`--message-format libtest-json-plus` with
   `NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1`, sorted by `exec_time`).
2. For each test in scope, name the behaviour it guarantees and the realistic
   regression that would fail it. If you cannot, it is a candidate.
3. Look for these patterns:
   - Duplicate proof: the same guarantee checked at two layers with no
     distinct failure mode (a `State` rule re-proved through `Fixture` and
     again through `tests/`).
   - Assertions that restate the code or check what the type system already
     guarantees.
   - Mocks or fixtures that supply the very result being asserted.
   - `case` rows that take the same branch as another row.
   - Coupling to private structure that breaks on a rename without a
     behaviour change.
   - Test-only seams in production code that exist for one test.
   - Copy, styling or layout assertions that a scene or screenshot proves
     better.
   - `tests/ui.rs` flows that a `State` or `view` test already covers.
4. Keep, even when slow or static: the event log and `State` rules,
   invariants in AGENTS.md, protocol and adapter contracts (`conformance`),
   storage, credentials and approvals, git and worktree safety, and every test
   cited in `docs/flows.md`.

## Before deleting

- Read the test's history (`git log -L` or `git log -S`) and its callers.
  If it was added for a bug, keep it unless another test fails on that bug.
- Prove the guarantee survives: name the test that still fails if the
  behaviour breaks, and check it with a deliberate break when unsure.
- Remove a production seam together with the only test that needed it.
- If `docs/flows.md` cites the test, update the citation (`bin/flows`
  checks it).

## Report

- Findings: test, pattern, the guarantee it claimed, and the action (delete,
  fold into which test, move to which layer, keep and why).
- Numbers: tests and wall time before and after; lines of test code removed.
- What still guards each removed guarantee.
