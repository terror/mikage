use super::*;

pub(crate) fn history(project: ProjectId, now: i64) -> Vec<Event> {
  let harnesses = [
    ("claude-code", "claude-opus-5-5", 1_000_000),
    ("codex", "gpt-6.3-astra", 258_400),
    ("pi", "deepseek-flash", 0),
  ];

  let mut seed = 0x2545_f491_u64;

  let mut random = |range: u64| {
    seed = seed
      .wrapping_mul(6_364_136_223_846_793_005)
      .wrapping_add(1_442_695_040_888_963_407);

    (seed >> 33) % range
  };

  let mut events = Vec::new();

  for (index, (harness, model, size)) in harnesses.into_iter().enumerate() {
    let thread = ThreadId::generate();

    let session = SessionId::generate();

    events.push(Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project,
      title: "Earlier work".into(),
      worktree: "/src/mikage".into(),
    });

    events.push(Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: harness.parse().unwrap(),
      id: session,
      native: None,
      since: None,
      thread,
    });

    for day in 0..90_i64 {
      let busy = [5, 4, 2][index];

      let runs = random(busy) + u64::from(day < 3);

      for run in 0..runs {
        let id = RunId::generate();

        let at = now
          - day * 24 * HOUR
          - i64::try_from(run * 2 + 1 + random(2)).unwrap_or_default() * HOUR
          - i64::try_from(random(60)).unwrap_or_default() * MINUTE;

        let input = 2_000 + random(30_000);

        let cache_read = 40_000 + random(400_000);

        let cache_write = 4_000 + random(40_000);

        let output = 800 + random(12_000);

        #[expect(clippy::cast_precision_loss)]
        let (tokens, cost) = match index {
          0 => (
            Tokens {
              cache_read,
              cache_write,
              input: input / 100,
              output,
              reasoning: 0,
            },
            Some(
              (input / 100) as f64 * 5e-6
                + cache_read as f64 * 0.5e-6
                + cache_write as f64 * 6.25e-6
                + output as f64 * 25e-6,
            ),
          ),
          1 => (
            Tokens {
              cache_read,
              cache_write: 0,
              input,
              output,
              reasoning: output / 3,
            },
            None,
          ),
          _ => (
            Tokens {
              cache_read: cache_read / 4,
              cache_write: 0,
              input: input / 2,
              output: output / 2,
              reasoning: 0,
            },
            Some(
              (input / 2) as f64 * 0.3e-6
                + (cache_read / 4) as f64 * 0.03e-6
                + (output / 2) as f64 * 1.2e-6,
            ),
          ),
        };

        events.extend([
          Event::RunStarted {
            id,
            prompt: "foo".into(),
            session,
          },
          Event::UsageRecorded {
            at: Timestamp::from(at),
            run: id,
            usage: Usage {
              context: (size > 0).then(|| ContextWindow {
                size,
                used: (cache_read + input).min(size),
              }),
              cost: cost.map(|amount| Cost {
                amount,
                currency: "USD".into(),
              }),
              model: Some(model.into()),
              tokens,
            },
          },
          Event::RunCompleted {
            id,
            stop_reason: StopReason::EndTurn,
            transcript: Transcript::default(),
          },
        ]);
      }
    }

    let meter =
      |id: &str, label: &str, used: f64, window: u64, resets: i64| QuotaMeter {
        id: id.into(),
        label: Some(label.into()),
        remaining: None,
        resets: Some(Timestamp::from(now + resets)),
        unit: None,
        used: Some(used),
        window: Some(window),
      };

    let pools = match index {
      0 => vec![
        QuotaPool {
          description: None,
          id: "plan".into(),
          label: Some("Plan usage".into()),
          meters: vec![
            meter(
              "session",
              "Session",
              34.0,
              5 * 3_600,
              3 * HOUR + 37 * MINUTE,
            ),
            meter("weekly", "Weekly limit", 61.0, 7 * 86_400, 85 * HOUR),
          ],
          state: Some(QuotaState::Available),
        },
        QuotaPool {
          description: Some("Turned off for this account".into()),
          id: "extra".into(),
          label: Some("Extra usage".into()),
          meters: Vec::new(),
          state: Some(QuotaState::Unavailable),
        },
      ],
      1 => vec![
        QuotaPool {
          description: None,
          id: "codex".into(),
          label: None,
          meters: vec![
            meter("primary", "5h limit", 92.0, 5 * 3_600, HOUR + 12 * MINUTE),
            meter("secondary", "Weekly limit", 46.0, 7 * 86_400, 98 * HOUR),
          ],
          state: None,
        },
        QuotaPool {
          description: None,
          id: "credits".into(),
          label: Some("Credits".into()),
          meters: vec![QuotaMeter {
            id: "balance".into(),
            label: Some("Balance".into()),
            remaining: Some(33_621.33),
            resets: None,
            unit: Some("credits".into()),
            used: None,
            window: None,
          }],
          state: Some(QuotaState::Available),
        },
      ],
      _ => Vec::new(),
    };

    if !pools.is_empty() {
      events.push(Event::QuotaUpdated {
        at: Timestamp::from(now - 4 * MINUTE),
        quota: Quota { pools },
        session,
      });
    }

    events.extend([
      Event::SessionEnded { id: session },
      Event::ThreadDeleted { id: thread },
    ]);
  }

  events
}
