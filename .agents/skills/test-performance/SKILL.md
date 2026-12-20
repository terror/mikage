---
name: test-performance
description: Profile mikage's test suite and make it faster without losing coverage. Use when the suite, `just check` or CI feels slow, when a test is reported SLOW, or when a budget in AGENTS.md is at risk.
---

# Test performance

## Baseline first

Measure before changing anything, on a quiet machine, and repeat each
measurement twice; a difference smaller than the run-to-run spread is no
difference.

- Whole suite, warm: `cargo build --tests --workspace`, then
  `time cargo nextest run --workspace`.
- Per test: `NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1 cargo nextest run
  --workspace --message-format libtest-json-plus`, keep the `ok` events and
  sort by `exec_time`.
- Build versus run: `cargo build --tests --workspace --timings` shows where
  compile time goes; the HTML report lands in `target/cargo-timings`.
- `just check` end to end with `time`.

## Usual causes in mikage

- Waiting on a real interval: the orchestrator's stream flush and effect
  poll, reconnect backoff, retry delays. Inject the interval or use paused
  Tokio time instead of waiting it out.
- Polling loops and sleeps in tests or the process harness. Wait on the event,
  the committed sequence or the child's exit.
- Starting `mikage serve` or a fake agent per test where a `Fixture` or a
  `State` test would show the same behaviour.
- Real git work in many tests: share one helper that builds the smallest
  repository the test needs.
- Heavy setup repeated per test (building a large `State`, seeding a long
  log) that a smaller seed would cover.

## Changing tests

- Keep every guarantee. Moving a check to a cheaper layer is fine when the
  cheaper test fails on the same break; prove it with a deliberate break.
- Never trade determinism for speed: no shorter timeouts as a fix, no
  retries.
- Production code may gain an injected interval or clock; it must not gain a
  test-only branch.

## Report

| Measure | Before | After |
| --- | --- | --- |
| Suite wall time | | |
| Slowest test | | |
| `just check` | | |

Then list what changed and why each guarantee still holds.
