use super::*;

const NUMBERS: TextStyle = typography::UI_STRONG.features("'tnum' 1");

pub(crate) fn bar(
  theme: &Theme,
  fill: f64,
  tick: Option<f64>,
  tone: Color,
  height: f32,
) -> El {
  let p = theme.palette;

  let fill = fill.clamp(0.0, 100.0);

  #[expect(clippy::cast_possible_truncation)]
  let track = row()
    .w_full()
    .h(height)
    .radius(radius::FULL)
    .fill(p.fill_hover)
    .clip_rounded(radius::FULL)
    .children((fill > 0.0).then(|| {
      el()
        .grow(fill as f32)
        .flex_basis(0.0)
        .h_full()
        .radius(radius::FULL)
        .fill(tone)
    }))
    .child(el().grow((100.0 - fill) as f32).flex_basis(0.0));

  #[expect(clippy::cast_possible_truncation)]
  let tick = tick.map(|tick| {
    row()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .child(el().grow(tick as f32).flex_basis(0.0))
      .child(
        el()
          .w(2.0)
          .h_full()
          .radius(radius::FULL)
          .fill(p.ink_secondary),
      )
      .child(el().grow((100.0 - tick) as f32).flex_basis(0.0))
  });

  el()
    .w_full()
    .h(height + 6.0)
    .center_y()
    .child(track)
    .children(tick)
}

pub(crate) fn gauge(theme: &Theme, limit: Limit, height: f32) -> El {
  let left = limit.left.unwrap_or_default();

  bar(
    theme,
    left,
    limit.window,
    if left <= 10.0 {
      theme.palette.danger
    } else {
      theme.palette.ink
    },
    height,
  )
}

pub(crate) fn help(label: &str, limit: Limit, meter: &QuotaMeter) -> String {
  let mut lines = Vec::new();

  if let Some(left) = limit.left {
    lines.push(match limit.window {
      Some(window) => format!(
        "{label}: {}% left · {}% of the window left",
        whole(left),
        whole(window),
      ),
      None => format!("{label}: {}% left", whole(left)),
    });
  }

  if limit.window.is_some() {
    lines.push(
      if limit.ahead() {
        "Ahead of pace: spending faster than the window elapses."
      } else {
        "Under pace: headroom left for the rest of the window."
      }
      .into(),
    );

    lines.push("The line is where even spending would be.".into());
  }

  if let (Some(resets), Some(resets_in)) = (meter.resets, limit.resets_in()) {
    let local = LocalTime::at(i64::from(resets));

    let hour = local.hour % 12;

    lines.push(format!(
      "Resets {}:{:02} {} · in {resets_in}",
      if hour == 0 { 12 } else { hour },
      local.minute,
      if local.hour < 12 { "AM" } else { "PM" },
    ));
  }

  lines.join("\n")
}

pub(crate) fn label(meter: &QuotaMeter) -> String {
  meter.label.clone().unwrap_or_else(|| meter.id.clone())
}

pub(crate) fn limits(s: &State, view: &UsageView, theme: &Theme) -> El {
  let p = theme.palette;

  let now = unix_ms();

  let harnesses = s
    .model
    .quotas()
    .iter()
    .filter(|(harness, _)| !view.hidden.contains(*harness))
    .map(|(harness, entry)| {
      let pools = entry.quota.pools.iter().map(|pool| {
        let state = match pool.state {
          Some(QuotaState::Exhausted) => Some("Exhausted"),
          Some(QuotaState::Unavailable) => Some("Unavailable"),
          Some(QuotaState::Available) | None => None,
        };

        col()
          .key(format!("usage-pool-{harness}-{}", pool.id))
          .w_full()
          .gap(space::SPACE_2)
          .children((pool.label.is_some() || state.is_some()).then(|| {
            row()
              .w_full()
              .gap(space::SPACE_2)
              .center_y()
              .child(
                text(pool.label.clone().unwrap_or_else(|| s.label(harness)))
                  .font(typography::UI_STRONG)
                  .color(p.ink),
              )
              .children(state.map(|state| {
                text(state).font(typography::UI).color(p.ink_tertiary)
              }))
          }))
          .children(pool.description.clone().map(|description| {
            text(description)
              .font(typography::CAPTION)
              .color(p.ink_tertiary)
          }))
          .children(pool.meters.iter().map(|meter| row_for(theme, meter, now)))
      });

      col()
        .key(format!("usage-limits-{harness}"))
        .w_full()
        .gap(space::SPACE_4)
        .child(
          row()
            .w_full()
            .gap(space::SPACE_2)
            .center_y()
            .child(brand::mark(theme, harness, 16.0))
            .child(text(s.label(harness)).font(usage::SECTION).color(p.ink))
            .child(el().grow(1.0))
            .child(
              text(format!(
                "Updated {}",
                match Elapsed::between(i64::from(entry.at), now).ago().as_str()
                {
                  "now" => "just now".to_owned(),
                  ago => format!("{ago} ago"),
                }
              ))
              .font(typography::CAPTION)
              .color(p.ink_tertiary),
            ),
        )
        .children(pools)
    })
    .collect::<Vec<El>>();

  let empty = harnesses.is_empty().then(|| {
    row()
      .key("usage-limits-empty")
      .w_full()
      .py(space::SPACE_6)
      .justify_center()
      .child(
        text("No harness has reported its limits yet.")
          .font(typography::UI)
          .color(p.ink_tertiary),
      )
  });

  col()
    .key("usage-limits")
    .w_full()
    .gap(space::SPACE_8)
    .children(harnesses)
    .children(empty)
}

fn row_for(theme: &Theme, meter: &QuotaMeter, now: i64) -> El {
  let p = theme.palette;

  let limit = Limit::new(meter, now);

  let label = label(meter);

  let value = match (limit.left, meter.remaining) {
    (Some(left), _) => format!("{}% left", whole(left)),
    (None, Some(remaining)) => format!(
      "{} {}",
      usage::thousands(remaining),
      meter.unit.as_deref().unwrap_or_default(),
    )
    .trim_end()
    .to_owned(),
    (None, None) => String::new(),
  };

  row()
    .key(format!("usage-meter-{}", meter.id))
    .w_full()
    .gap(space::SPACE_4)
    .center_y()
    .child(
      row()
        .w(208.0)
        .gap(space::SPACE_2)
        .center_y()
        .child(
          text(label.clone())
            .font(typography::UI)
            .color(p.ink_secondary)
            .truncate_fade()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .child(text(value).font(NUMBERS).color(p.ink)),
    )
    .child(
      el().grow(1.0).shrink().min_w(0.0).children(
        limit
          .left
          .map(|_| gauge(theme, limit, 6.0).help(help(&label, limit, meter))),
      ),
    )
    .child(
      row()
        .w(112.0)
        .gap(space::SPACE_1_5)
        .center_y()
        .justify_end()
        .children(limit.resets_in().map(|resets_in| {
          text(resets_in)
            .font(typography::CAPTION.features("'tnum' 1"))
            .color(p.ink_tertiary)
        })),
    )
}

pub(crate) fn whole(percent: f64) -> String {
  format!("{percent:.0}")
}
