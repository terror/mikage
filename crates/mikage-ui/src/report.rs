use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Report {
  pub(crate) buckets: Vec<Bucket>,
  pub(crate) harnesses: Vec<HarnessUsage>,
  pub(crate) models: Vec<ModelUsage>,
  pub(crate) sessions: usize,
  pub(crate) total: UsageTotal,
}

impl Report {
  const DAY: i64 = 24 * Self::HOUR;

  const HOUR: i64 = 60 * 60 * 1000;

  pub(crate) fn new(
    model: &mikage_protocol::State,
    view: &UsageView,
    now: i64,
    offset: i32,
  ) -> Self {
    let step = if view.period.hourly() {
      Self::HOUR
    } else {
      Self::DAY
    };

    let offset = i64::from(offset) * 1000;

    let count = view.period.buckets();

    let end = (now + offset).div_euclid(step) * step - offset + step;

    let start = end - count * step;

    let mut buckets = (0..count)
      .map(|index| Bucket {
        start: start + index * step,
        totals: BTreeMap::new(),
      })
      .collect::<Vec<Bucket>>();

    let mut harnesses =
      BTreeMap::<HarnessName, (BTreeSet<SessionId>, UsageTotal)>::new();

    let mut models = BTreeMap::<(HarnessName, String), UsageTotal>::new();

    let mut sessions = BTreeSet::new();

    let mut total = UsageTotal::default();

    for entry in
      model.usage_between(Timestamp::from(start), Timestamp::from(end))
    {
      if view.hidden.contains(&entry.harness) {
        continue;
      }

      let index = (i64::from(entry.at) - start) / step;

      if let Some(bucket) = usize::try_from(index)
        .ok()
        .and_then(|index| buckets.get_mut(index))
      {
        bucket
          .totals
          .entry(entry.harness.clone())
          .or_default()
          .add(&entry.usage);
      }

      let (harness_sessions, harness_total) =
        harnesses.entry(entry.harness.clone()).or_default();

      harness_sessions.insert(entry.session);

      harness_total.add(&entry.usage);

      models
        .entry((
          entry.harness.clone(),
          entry
            .usage
            .model
            .clone()
            .unwrap_or_else(|| "Unknown model".into()),
        ))
        .or_default()
        .add(&entry.usage);

      sessions.insert(entry.session);

      total.add(&entry.usage);
    }

    let metric = view.metric;

    let mut harnesses = harnesses
      .into_iter()
      .map(|(harness, (sessions, total))| HarnessUsage {
        harness,
        sessions: sessions.len(),
        total,
      })
      .collect::<Vec<HarnessUsage>>();

    harnesses.sort_by(|a, b| {
      metric
        .value(&b.total)
        .total_cmp(&metric.value(&a.total))
        .then_with(|| a.harness.cmp(&b.harness))
    });

    let mut models = models
      .into_iter()
      .map(|((harness, model), total)| ModelUsage {
        harness,
        model,
        total,
      })
      .collect::<Vec<ModelUsage>>();

    models.sort_by(|a, b| {
      metric
        .value(&b.total)
        .total_cmp(&metric.value(&a.total))
        .then_with(|| b.total.tokens.total().cmp(&a.total.tokens.total()))
        .then_with(|| a.model.cmp(&b.model))
    });

    Self {
      buckets,
      harnesses,
      models,
      sessions: sessions.len(),
      total,
    }
  }

  pub(crate) fn peak(&self, metric: Metric) -> f64 {
    self
      .buckets
      .iter()
      .map(|bucket| bucket.value(metric))
      .fold(0.0, f64::max)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    const HOUR: i64 = 60 * 60 * 1000;

    let mut model = mikage_protocol::State::default();

    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let (foo, bar) = (SessionId::generate(), SessionId::generate());

    model
      .apply(&Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      })
      .unwrap();

    model
      .apply(&Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/foo".into(),
      })
      .unwrap();

    let now = 10 * 24 * HOUR + 12 * HOUR;

    for (session, harness, at, model_name, cost) in [
      (foo, "foo", now - 30 * 24 * HOUR, "baz", Some(8.0)),
      (foo, "foo", now - HOUR, "baz", Some(1.0)),
      (foo, "foo", now - 2 * 24 * HOUR, "qux", Some(2.0)),
      (bar, "bar", now, "bob", None),
    ] {
      if model.sessions().get(&session).is_none() {
        model
          .apply(&Event::SessionStarted {
            capabilities: Capabilities::default(),
            harness: harness.parse().unwrap(),
            id: session,
            native: None,
            since: None,
            thread,
          })
          .unwrap();
      }

      let run = RunId::generate();

      for event in [
        Event::RunStarted {
          id: run,
          prompt: "foo".into(),
          session,
        },
        Event::UsageRecorded {
          at: Timestamp::from(at),
          run,
          usage: Usage {
            context: None,
            cost: cost.map(|amount| Cost {
              amount,
              currency: "USD".into(),
            }),
            model: Some(model_name.into()),
            tokens: Tokens {
              input: 10,
              ..Tokens::default()
            },
          },
        },
        Event::RunCompleted {
          id: run,
          stop_reason: StopReason::EndTurn,
          transcript: Transcript::default(),
        },
      ] {
        model.apply(&event).unwrap();
      }
    }

    let view = UsageView {
      period: Period::Week,
      ..UsageView::default()
    };

    let report = Report::new(&model, &view, now, 3600);

    assert_eq!(
      report
        .buckets
        .iter()
        .map(|bucket| (bucket.start, bucket.value(Metric::Tokens)))
        .collect::<Vec<(i64, f64)>>(),
      (4..11)
        .map(|day| (
          day * 24 * HOUR - HOUR,
          [0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 20.0]
            [usize::try_from(day - 4).unwrap()]
        ))
        .collect::<Vec<(i64, f64)>>(),
    );

    assert_eq!(
      report
        .harnesses
        .iter()
        .map(|usage| (usage.harness.to_string(), usage.sessions))
        .collect::<Vec<(String, usize)>>(),
      [("foo".into(), 1), ("bar".into(), 1)],
    );

    assert_eq!(
      report
        .models
        .iter()
        .map(|usage| usage.model.as_str())
        .collect::<Vec<&str>>(),
      ["qux", "baz", "bob"],
    );

    assert_eq!(
      report.total,
      UsageTotal {
        cost: [("USD".into(), 3.0)].into(),
        tokens: Tokens {
          input: 30,
          ..Tokens::default()
        },
        unpriced: 10,
      },
    );

    assert_eq!(report.peak(Metric::Cost), 2.0);

    let view = UsageView {
      hidden: ["foo".parse().unwrap()].into(),
      ..view
    };

    assert_eq!(Report::new(&model, &view, now, 3600).sessions, 1);
  }
}
