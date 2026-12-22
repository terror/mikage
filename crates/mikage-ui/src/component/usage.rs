use super::*;

const CHART: f32 = 192.0;

const CONTENT: f32 = 1040.0;

const FIGURE: TextStyle = TextStyle::new(36.0, 600.0)
  .lh(44.0)
  .tracking(-0.5)
  .features("'tnum' 1");

const INSET: f32 = 40.0;

const MAX_WIDTH: f32 = 1280.0;

const MONTHS: [&str; 12] = [
  "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov",
  "Dec",
];

const NUMBERS: TextStyle = typography::UI.features("'tnum' 1");

const OVERVIEW: f32 = 288.0;

pub(crate) const SECTION: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

const STRONG_NUMBERS: TextStyle = typography::UI_STRONG.features("'tnum' 1");

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

fn bar_chart(
  report: &Report,
  view: &UsageView,
  theme: &Theme,
  offset: i32,
) -> El {
  let p = theme.palette;

  let metric = view.metric;

  let peak = report.peak(metric);

  let order = report
    .harnesses
    .iter()
    .map(|usage| usage.harness.clone())
    .collect::<Vec<HarnessName>>();

  let gap = if report.buckets.len() > 40 { 1.0 } else { 2.0 };

  let columns = report.buckets.iter().enumerate().map(|(index, bucket)| {
    let value = bucket.value(metric);

    #[expect(clippy::cast_possible_truncation)]
    let height = if peak > 0.0 {
      (value / peak) as f32 * CHART
    } else {
      0.0
    };

    let segments =
      order
        .iter()
        .enumerate()
        .rev()
        .filter_map(|(rank, harness)| {
          let part = metric.value(bucket.totals.get(harness)?);

          (part > 0.0).then(|| {
            #[expect(clippy::cast_possible_truncation)]
            let share = (part / value) as f32;

            el()
              .w_full()
              .h((height * share).max(1.0))
              .fill(series(theme, rank))
          })
        });

    col()
      .key(format!("usage-bar-{index}"))
      .grow(1.0)
      .flex_basis(0.0)
      .min_w(0.0)
      .h_full()
      .justify_end()
      .radius(radius::XS)
      .hover_fill(p.fill_hover)
      .help(format!(
        "{} · {}",
        bucket_label(bucket.start, view.period, offset),
        figure(metric, &total(bucket.totals.values())),
      ))
      .children(segments)
  });

  let last = report.buckets.len().saturating_sub(1);

  let label = |index: usize| {
    text(
      report
        .buckets
        .get(index)
        .map_or_else(String::new, |bucket| {
          bucket_label(bucket.start, view.period, offset)
        }),
    )
    .font(typography::CAPTION)
    .color(p.ink_tertiary)
  };

  col()
    .key("usage-chart")
    .w_full()
    .gap(space::SPACE_2)
    .child(
      row()
        .w_full()
        .h(CHART)
        .gap(gap)
        .items_end()
        .children(columns),
    )
    .child(hairline(p.line))
    .child(
      row()
        .w_full()
        .child(label(0))
        .child(el().grow(1.0))
        .child(label(last / 2))
        .child(el().grow(1.0))
        .child(label(last)),
    )
}

fn breakdown(
  s: &State,
  report: &Report,
  view: &UsageView,
  theme: &Theme,
  offset: i32,
) -> El {
  let p = theme.palette;

  let options = [
    (Breakdown::Model, "Model"),
    (
      Breakdown::Time,
      if view.period.hourly() { "Hour" } else { "Day" },
    ),
  ]
  .map(|(breakdown, name)| {
    segment(
      theme,
      format!(
        "usage-breakdown-{}",
        match breakdown {
          Breakdown::Model => "model",
          Breakdown::Time => "time",
        }
      ),
      name,
      view.breakdown == breakdown,
      None,
    )
    .on_press(move |s: &mut State| {
      if let Some(view) = s.usage_mut() {
        view.breakdown = breakdown;
      }
    })
  });

  let table = match view.breakdown {
    Breakdown::Model => models(s, report, view, theme),
    Breakdown::Time => times(s, report, view, theme, offset),
  };

  col()
    .key("usage-breakdown")
    .w_full()
    .gap(space::SPACE_3)
    .child(
      row()
        .w_full()
        .center_y()
        .child(text("Breakdown").font(SECTION).color(p.ink).grow(1.0))
        .child(segmented(theme, options)),
    )
    .child(table)
}

fn bucket_label(start: i64, period: Period, offset: i32) -> String {
  let local = LocalTime::at_offset(start, offset);

  if period.hourly() {
    let hour = local.hour % 12;

    format!(
      "{} {}",
      if hour == 0 { 12 } else { hour },
      if local.hour < 12 { "AM" } else { "PM" },
    )
  } else {
    format!(
      "{} {}",
      MONTHS[(local.month as usize).saturating_sub(1)],
      local.day
    )
  }
}

fn cell(content: El, width: f32) -> El {
  row().w(width).justify_end().child(content)
}

pub(crate) fn compact(tokens: u64) -> String {
  #[expect(clippy::cast_precision_loss)]
  let value = tokens as f64;

  let (scaled, suffix) = if tokens >= 1_000_000_000 {
    (value / 1e9, "B")
  } else if tokens >= 1_000_000 {
    (value / 1e6, "M")
  } else if tokens >= 1_000 {
    (value / 1e3, "K")
  } else {
    return tokens.to_string();
  };

  let digits = usize::from(scaled < 100.0);

  let formatted = format!("{scaled:.digits$}");

  format!(
    "{}{suffix}",
    formatted.strip_suffix(".0").unwrap_or(&formatted)
  )
}

fn figure(metric: Metric, total: &UsageTotal) -> String {
  match metric {
    Metric::Cost => money(&total.cost),
    Metric::Tokens => compact(total.tokens.total()),
  }
}

fn header(s: &State, view: &UsageView, theme: &Theme) -> El {
  let p = theme.palette;

  let periods = Period::ALL.map(|period| {
    segment(
      theme,
      format!("usage-period-{}", period.key()),
      period.name(),
      view.period == period,
      Some(period.keys()),
    )
    .on_press(move |s: &mut State| {
      if let Some(view) = s.usage_mut() {
        view.period = period;
      }
    })
  });

  let metrics = Metric::ALL.map(|metric| {
    segment(
      theme,
      format!("usage-metric-{}", metric.key()),
      metric.name(),
      view.metric == metric && view.limits == Visibility::Hidden,
      Some(metric.keys()),
    )
    .on_press(move |s: &mut State| {
      if let Some(view) = s.usage_mut() {
        view.metric = metric;
        view.limits = Visibility::Hidden;
      }
    })
  });

  let limits = segment(
    theme,
    "usage-metric-limits".into(),
    "Limits",
    view.limits == Visibility::Shown,
    Some(&["l"]),
  )
  .on_press(|s: &mut State| {
    if let Some(view) = s.usage_mut() {
      view.limits = Visibility::Shown;
    }
  });

  row()
    .key("usage-header")
    .w_full()
    .h(48.0)
    .pl(space::SPACE_5)
    .pr(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .center_y()
    .child(text("Usage").font(TITLE).color(p.ink_secondary))
    .child(text("/").font(TITLE).color(p.ink_tertiary))
    .child(providers(s, view, theme))
    .child(el().grow(1.0))
    .children(
      (view.limits == Visibility::Hidden).then(|| segmented(theme, periods)),
    )
    .child(segmented(theme, metrics.into_iter().chain([limits])))
    .child(
      icon_button::icon_button(
        theme,
        "usage-close",
        &glyph::CROSS,
        28.0,
        "Close",
      )
      .radius(radius::MD)
      .on_press(|s: &mut State| s.modal = None),
    )
}

fn harnesses(
  s: &State,
  report: &Report,
  view: &UsageView,
  theme: &Theme,
) -> impl Iterator<Item = El> {
  let p = theme.palette;

  let metric = view.metric;

  let whole = metric.value(&report.total);

  report
    .harnesses
    .iter()
    .enumerate()
    .map(move |(rank, usage)| {
      let value = metric.value(&usage.total);

      let unavailable = metric == Metric::Cost && usage.total.cost.is_empty();

      let share = if whole > 0.0 { value / whole } else { 0.0 };

      let detail = match (metric, unavailable) {
        (Metric::Cost, true) => format!(
          "Cost unavailable · {} tokens",
          compact(usage.total.tokens.total())
        ),
        (Metric::Cost, false) => format!(
          "{} of cost · {} tokens",
          percent(share),
          compact(usage.total.tokens.total())
        ),
        (Metric::Tokens, _) => format!(
          "{} of tokens · {}",
          percent(share),
          if usage.total.cost.is_empty() {
            "cost unavailable".into()
          } else {
            money(&usage.total.cost)
          }
        ),
      };

      col()
        .key(format!("usage-harness-{}", usage.harness))
        .w_full()
        .gap(space::SPACE_1)
        .child(
          row()
            .w_full()
            .gap(space::SPACE_2)
            .center_y()
            .child(
              el()
                .size(8.0, 8.0)
                .radius(radius::FULL)
                .fill(series(theme, rank)),
            )
            .child(brand::mark(theme, &usage.harness, 16.0))
            .child(
              text(s.label(&usage.harness))
                .font(typography::UI)
                .color(p.ink)
                .truncate_fade(),
            )
            .child(
              text(sessions(usage.sessions))
                .font(typography::CAPTION)
                .color(p.ink_tertiary)
                .grow(1.0),
            )
            .child(if unavailable {
              text("Unavailable")
                .font(typography::UI)
                .color(p.ink_tertiary)
            } else {
              text(figure(metric, &usage.total))
                .font(STRONG_NUMBERS)
                .color(p.ink)
            }),
        )
        .child(
          text(detail)
            .font(typography::CAPTION)
            .color(p.ink_secondary),
        )
    })
}

pub(crate) fn key(s: &mut State, event: &KeyEvent, tx: &Tx) -> bool {
  let Some(view) = s.usage_mut() else {
    return false;
  };

  if event.key == Key::Escape {
    if view.filter == Visibility::Shown {
      view.filter = Visibility::Hidden;
    } else {
      s.modal = None;
    }
    return true;
  }

  let mods = event.mods;

  let digit = tx
    .key_base()
    .or(match &event.key {
      Key::Command(c) => Some(*c),
      Key::Text(text) => text.chars().next(),
      _ => None,
    })
    .and_then(|key| key.to_digit(10));

  let period = match (mods.cmd, mods.shift, mods.alt, digit) {
    (true, true, false, Some(1)) => Some(Period::Day),
    (true, true, false, Some(2)) => Some(Period::Week),
    (true, false, true, Some(3)) => Some(Period::Month),
    (true, false, true, Some(4)) => Some(Period::Quarter),
    _ => None,
  };

  if let Some(period) = period
    && view.limits == Visibility::Hidden
  {
    view.period = period;
    return true;
  }

  if mods.cmd || mods.alt || tx.text_focused() {
    return false;
  }

  let Key::Text(text) = &event.key else {
    return false;
  };

  if text == "l" {
    view.limits = Visibility::Shown;
    return true;
  }

  let Some(metric) = Metric::ALL
    .into_iter()
    .find(|metric| metric.keys() == [text.as_str()])
  else {
    return false;
  };

  view.metric = metric;

  view.limits = Visibility::Hidden;

  true
}

fn models(s: &State, report: &Report, view: &UsageView, theme: &Theme) -> El {
  let p = theme.palette;

  let metric = view.metric;

  let peak = report
    .models
    .iter()
    .map(|usage| metric.value(&usage.total))
    .fold(0.0, f64::max);

  let whole = metric.value(&report.total);

  let head = row()
    .w_full()
    .py(space::SPACE_2)
    .gap(space::SPACE_6)
    .child(
      text("#")
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .w(20.0)
        .pl(space::SPACE_2),
    )
    .child(
      text("Model")
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .grow(1.0),
    )
    .children(["Cost", "Share", "Tokens"].map(|name| {
      cell(
        text(name).font(typography::CAPTION).color(p.ink_tertiary),
        80.0,
      )
    }))
    .child(el().w(0.0).pr(space::SPACE_2));

  let rows = report.models.iter().enumerate().map(|(index, usage)| {
    let value = metric.value(&usage.total);

    let share = if metric == Metric::Cost && usage.total.cost.is_empty() {
      String::new()
    } else if whole > 0.0 {
      percent(value / whole)
    } else {
      String::new()
    };

    #[expect(clippy::cast_possible_truncation)]
    let bar = (peak > 0.0 && value > 0.0).then(|| {
      row().w_full().max_w(192.0).child(
        el()
          .w_frac((value / peak) as f32)
          .min_w(8.0)
          .h(2.0)
          .radius(radius::FULL)
          .fill(series(
            theme,
            report
              .harnesses
              .iter()
              .position(|harness| harness.harness == usage.harness)
              .unwrap_or_default(),
          )),
      )
    });

    col()
      .key(format!("usage-model-{index}"))
      .w_full()
      .child(
        row()
          .w_full()
          .py(space::SPACE_2_5)
          .gap(space::SPACE_6)
          .center_y()
          .hover_fill(p.fill_hover)
          .child(
            text((index + 1).to_string())
              .font(typography::CAPTION)
              .color(p.ink_tertiary)
              .w(20.0)
              .pl(space::SPACE_2),
          )
          .child(
            col()
              .grow(1.0)
              .min_w(0.0)
              .gap(space::SPACE_1_5)
              .child(
                row()
                  .gap(space::SPACE_2)
                  .center_y()
                  .help(s.label(&usage.harness))
                  .child(brand::mark(theme, &usage.harness, 14.0))
                  .child(
                    text(usage.model.clone())
                      .font(typography::UI)
                      .color(p.ink)
                      .truncate_fade(),
                  ),
              )
              .children(bar),
          )
          .child(cell(
            if usage.total.cost.is_empty() {
              text("Unpriced").font(typography::UI).color(p.ink_tertiary)
            } else {
              text(money(&usage.total.cost)).font(NUMBERS).color(p.ink)
            },
            80.0,
          ))
          .child(cell(text(share).font(NUMBERS).color(p.ink_secondary), 80.0))
          .child(cell(
            text(compact(usage.total.tokens.total()))
              .font(NUMBERS)
              .color(p.ink_secondary),
            80.0,
          ))
          .child(el().w(0.0).pr(space::SPACE_2)),
      )
      .child(hairline(p.line))
  });

  col()
    .key("usage-models")
    .w_full()
    .child(head)
    .child(hairline(p.line_strong))
    .children(rows)
    .children(report.models.is_empty().then(|| no_activity(theme)))
}

pub(crate) fn money(cost: &BTreeMap<String, f64>) -> String {
  if cost.is_empty() {
    return "$0.00".into();
  }

  cost
    .iter()
    .map(|(currency, amount)| {
      let amount = thousands(*amount);

      if currency == "USD" {
        format!("${amount}")
      } else {
        format!("{amount} {currency}")
      }
    })
    .collect::<Vec<String>>()
    .join(" + ")
}

fn no_activity(theme: &Theme) -> El {
  row()
    .key("usage-empty")
    .w_full()
    .py(space::SPACE_6)
    .justify_center()
    .child(
      text("No activity in this window.")
        .font(typography::UI)
        .color(theme.palette.ink_tertiary),
    )
}

fn overview(
  s: &State,
  report: &Report,
  view: &UsageView,
  theme: &Theme,
  offset: i32,
) -> El {
  let p = theme.palette;

  let metric = view.metric;

  let note = (metric == Metric::Cost && report.total.unpriced > 0).then(|| {
    format!(
      " · {} tokens without a reported cost",
      compact(report.total.unpriced)
    )
  });

  let heading = match (view.period.hourly(), metric) {
    (true, Metric::Cost) => "Hourly cost",
    (true, Metric::Tokens) => "Hourly processed tokens",
    (false, Metric::Cost) => "Daily cost",
    (false, Metric::Tokens) => "Daily processed tokens",
  };

  row()
    .key("usage-overview")
    .w_full()
    .gap(space::SPACE_6)
    .child(
      col()
        .w(OVERVIEW)
        .gap(space::SPACE_5)
        .child(
          col()
            .w_full()
            .gap(space::SPACE_1)
            .child(
              text(figure(metric, &report.total))
                .key("usage-figure")
                .font(FIGURE)
                .color(p.ink),
            )
            .child(
              text(format!(
                "{}{}",
                sessions(report.sessions),
                note.unwrap_or_default()
              ))
              .key("usage-sessions")
              .font(typography::CAPTION)
              .color(p.ink_secondary)
              .wrap()
              .w_full(),
            ),
        )
        .children(harnesses(s, report, view, theme)),
    )
    .child(
      col()
        .grow(1.0)
        .min_w(0.0)
        .gap(space::SPACE_3)
        .child(text(heading).font(SECTION).color(p.ink))
        .child(bar_chart(report, view, theme, offset)),
    )
}

pub(crate) fn percent(share: f64) -> String {
  let percent = share * 100.0;

  if percent > 0.0 && percent < 1.0 {
    "<1%".into()
  } else {
    format!("{percent:.0}%")
  }
}

fn providers(s: &State, view: &UsageView, theme: &Theme) -> El {
  let p = theme.palette;

  let known = s
    .model
    .usage()
    .iter()
    .map(|entry| entry.harness.clone())
    .collect::<BTreeSet<HarnessName>>();

  let shown = known
    .iter()
    .filter(|harness| !view.hidden.contains(*harness))
    .collect::<Vec<&HarnessName>>();

  let label = if view.hidden.is_empty() {
    "All providers".into()
  } else if let [harness] = shown.as_slice() {
    s.label(harness)
  } else {
    format!("{} providers", shown.len())
  };

  let trigger = row()
    .key("usage-providers")
    .h(28.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_1)
    .center_y()
    .radius(radius::MD)
    .fill(if view.filter == Visibility::Shown {
      p.fill_hover
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(label.clone())
    .child(text(label).font(TITLE).color(p.ink))
    .child(icon(&glyph::CHEVRON_DOWN, 14.0).color(p.ink_tertiary))
    .on_press(|s: &mut State| {
      if let Some(view) = s.usage_mut() {
        view.filter = view.filter.toggle();
      }
    });

  if view.filter == Visibility::Hidden {
    return trigger;
  }

  let rows = known.into_iter().map(|harness| {
    let chosen = !view.hidden.contains(&harness);

    let label = s.label(&harness);

    row()
      .key(format!("usage-provider-{harness}"))
      .w_full()
      .h(32.0)
      .px(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .radius(radius::MD)
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
      .label(label.clone())
      .child(brand::mark(theme, &harness, 16.0))
      .child(text(label).font(typography::UI).color(p.ink).grow(1.0))
      .children(chosen.then(|| icon(&glyph::CHECK, 14.0).color(p.ink)))
      .on_press(move |s: &mut State| {
        if let Some(view) = s.usage_mut()
          && !view.hidden.remove(&harness)
        {
          view.hidden.insert(harness.clone());
        }
      })
  });

  let menu = col()
    .key("usage-providers-menu")
    .w(240.0)
    .padding(space::SPACE_1)
    .gap(space::SPACE_0_5)
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.dark))
    .anchored("usage-providers", Side::Bottom, Align::Start, 6.0)
    .on_press(|_: &mut State| {})
    .children(rows);

  let scrim = el()
    .key("usage-providers-scrim")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .on_press(|s: &mut State| {
      if let Some(view) = s.usage_mut() {
        view.filter = Visibility::Hidden;
      }
    });

  el()
    .child(trigger)
    .portal("overlay", scrim)
    .portal("overlay", menu)
}

fn segment(
  theme: &Theme,
  key: String,
  name: &'static str,
  chosen: bool,
  keys: Option<&'static [&'static str]>,
) -> El {
  let p = theme.palette;

  let segment = el()
    .key(key)
    .h(24.0)
    .px(space::SPACE_2)
    .center()
    .radius(radius::SM)
    .fill(if chosen {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(if chosen {
      p.fill_selected
    } else {
      p.fill_hover
    })
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(name)
    .child(text(name).font(typography::UI).color(if chosen {
      p.ink
    } else {
      p.ink_secondary
    }));

  match keys {
    Some(keys) => {
      segment.help(format!("{name}  {}", keys.concat().to_uppercase()))
    }
    None => segment,
  }
}

fn segmented(theme: &Theme, segments: impl IntoIterator<Item = El>) -> El {
  row()
    .padding(2.0)
    .gap(space::SPACE_0_5)
    .radius(radius::MD)
    .box_shadow(shadow::ring(theme.palette.line))
    .children(segments)
}

fn series(theme: &Theme, rank: usize) -> Color {
  let p = theme.palette;

  let mix = [1.0, 0.62, 0.38, 0.22];

  p.bg_page.mix(p.ink, mix[rank.min(mix.len() - 1)])
}

fn sessions(count: usize) -> String {
  if count == 1 {
    "1 session".into()
  } else {
    format!("{count} sessions")
  }
}

pub(crate) fn thousands(amount: f64) -> String {
  let fixed = format!("{amount:.2}");

  let (whole, cents) = fixed.split_once('.').unwrap_or((&fixed, "00"));

  let digits = whole.chars().rev().collect::<Vec<char>>();

  let grouped = digits
    .chunks(3)
    .map(|chunk| chunk.iter().rev().collect::<String>())
    .rev()
    .collect::<Vec<String>>()
    .join(",");

  format!("{grouped}.{cents}")
}

fn times(
  s: &State,
  report: &Report,
  view: &UsageView,
  theme: &Theme,
  offset: i32,
) -> El {
  let p = theme.palette;

  let head = row()
    .w_full()
    .py(space::SPACE_2)
    .gap(space::SPACE_4)
    .child(
      text(if view.period.hourly() { "Hour" } else { "Day" })
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .grow(1.0)
        .pl(space::SPACE_2),
    )
    .children(report.harnesses.iter().map(|usage| {
      cell(
        text(s.label(&usage.harness))
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
        96.0,
      )
    }))
    .child(cell(
      text("Total")
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
      96.0,
    ))
    .children((view.metric == Metric::Cost).then(|| {
      cell(
        text("Tokens")
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
        96.0,
      )
    }))
    .child(el().w(0.0).pr(space::SPACE_2));

  let active = report
    .buckets
    .iter()
    .rev()
    .filter(|bucket| !bucket.totals.is_empty())
    .collect::<Vec<&Bucket>>();

  let rows = active.iter().map(|bucket| {
    col()
      .key(format!("usage-time-{}", bucket.start))
      .w_full()
      .child(
        row()
          .w_full()
          .py(space::SPACE_2)
          .gap(space::SPACE_4)
          .hover_fill(p.fill_hover)
          .child(
            text(bucket_label(bucket.start, view.period, offset))
              .font(typography::UI)
              .color(p.ink)
              .grow(1.0)
              .pl(space::SPACE_2),
          )
          .children(report.harnesses.iter().map(|usage| {
            cell(
              text(
                bucket
                  .totals
                  .get(&usage.harness)
                  .map_or_else(String::new, |total| figure(view.metric, total)),
              )
              .font(NUMBERS)
              .color(p.ink_secondary),
              96.0,
            )
          }))
          .child(cell(
            text(figure(view.metric, &total(bucket.totals.values())))
              .font(NUMBERS)
              .color(p.ink),
            96.0,
          ))
          .children((view.metric == Metric::Cost).then(|| {
            cell(
              text(compact(total(bucket.totals.values()).tokens.total()))
                .font(NUMBERS)
                .color(p.ink_secondary),
              96.0,
            )
          }))
          .child(el().w(0.0).pr(space::SPACE_2)),
      )
      .child(hairline(p.line))
  });

  col()
    .key("usage-times")
    .w_full()
    .child(head)
    .child(hairline(p.line_strong))
    .children(rows)
    .children(active.is_empty().then(|| no_activity(theme)))
}

fn total<'a>(totals: impl Iterator<Item = &'a UsageTotal>) -> UsageTotal {
  totals.fold(UsageTotal::default(), |mut sum, total| {
    sum.tokens += total.tokens;

    sum.unpriced += total.unpriced;

    for (currency, amount) in &total.cost {
      *sum.cost.entry(currency.clone()).or_default() += amount;
    }

    sum
  })
}

fn totals(report: &Report, theme: &Theme) -> El {
  let p = theme.palette;

  let tokens = report.total.tokens;

  let metric = |label: &'static str, value: u64| {
    col()
      .grow(1.0)
      .flex_basis(0.0)
      .min_w(0.0)
      .gap(space::SPACE_1)
      .child(text(label).font(typography::CAPTION).color(p.ink_secondary))
      .child(text(compact(value)).font(SECTION).color(p.ink))
  };

  col()
    .key("usage-totals")
    .w_full()
    .gap(space::SPACE_2)
    .child(text("Totals").font(SECTION).color(p.ink))
    .child(
      row()
        .w_full()
        .py(space::SPACE_1)
        .gap(space::SPACE_6)
        .child(metric("Processed tokens", tokens.total()))
        .child(metric("Cached input", tokens.cache_read))
        .child(metric("Uncached input", tokens.input + tokens.cache_write))
        .child(metric("Output", tokens.output)),
    )
}

fn types(report: &Report, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let tokens = report.total.tokens;

  let whole = tokens.total();

  if whole == 0 {
    return None;
  }

  let segments = [
    ("Input", tokens.input, 0.6),
    ("Cache read", tokens.cache_read, 0.3),
    ("Cache write", tokens.cache_write, 0.72),
    ("Output", tokens.output, 1.0),
  ];

  #[expect(clippy::cast_precision_loss)]
  let bar = segments.iter().filter(|(_, value, _)| *value > 0).map(
    |(_, value, mix)| {
      el()
        .grow(*value as f32)
        .flex_basis(0.0)
        .min_w(4.0)
        .h_full()
        .radius(radius::XS)
        .fill(p.bg_page.mix(p.ink, *mix))
    },
  );

  let legend = segments.iter().map(|(label, value, mix)| {
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(
        el()
          .size(8.0, 8.0)
          .radius(radius::XS)
          .fill(p.bg_page.mix(p.ink, *mix)),
      )
      .child(
        text(*label)
          .font(typography::CAPTION)
          .color(p.ink_secondary),
      )
      .child(text(compact(*value)).font(typography::CAPTION).color(p.ink))
  });

  Some(
    col()
      .key("usage-types")
      .w_full()
      .gap(space::SPACE_2_5)
      .child(text("Tokens by type").font(SECTION).color(p.ink))
      .child(row().w_full().h(8.0).gap(2.0).children(bar))
      .child(row().w_full().gap(space::SPACE_4).children(legend)),
  )
}

pub(crate) fn usage(
  s: &State,
  theme: &Theme,
  width: f32,
  height: f32,
) -> Option<El> {
  let Some(Modal::Usage(view)) = &s.modal else {
    return None;
  };

  let p = theme.palette;

  let narrow = width < sidebar::NARROW;

  let now = unix_ms();

  let offset = LocalTime::at(now).offset;

  let content = col().w_full().max_w(CONTENT).gap(space::SPACE_8);

  let content = if view.limits == Visibility::Shown {
    content.child(limits::limits(s, view, theme))
  } else {
    let report = Report::new(&s.model, view, now, offset);

    content
      .child(overview(s, &report, view, theme, offset))
      .child(totals(&report, theme))
      .children(
        (view.metric == Metric::Tokens)
          .then(|| types(&report, theme))
          .flatten(),
      )
      .child(breakdown(s, &report, view, theme, offset))
  };

  let (inset, corner) = if narrow {
    (0.0, 0.0)
  } else {
    (INSET, radius::XL)
  };

  let card_width = (width - inset * 2.0).clamp(0.0, MAX_WIDTH);

  let card = col()
    .key("usage-dialog")
    .role("dialog")
    .on_press(|_: &mut State| {})
    .w(card_width)
    .h((height - inset * 2.0).max(0.0))
    .radius(corner)
    .fill(p.bg_page)
    .elevate(&shadow::overlay(theme.dark))
    .pin(Some((width - card_width) / 2.0), Some(inset), None, None)
    .clip_rounded(corner)
    .child(header(s, view, theme))
    .child(hairline(p.line))
    .child(
      col()
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .px(if narrow {
          space::SPACE_4
        } else {
          space::SPACE_12
        })
        .py(space::SPACE_8)
        .items_center()
        .child(content)
        .scroll(ScrollSpec::default()),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .modal_trap()
      .child(
        el()
          .key("usage-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.modal = None),
      )
      .child(card),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn formatting() {
    #[track_caller]
    fn case(tokens: u64, expected: &str) {
      assert_eq!(compact(tokens), expected);
    }

    case(999, "999");
    case(1_000, "1K");
    case(1_260, "1.3K");
    case(123_456, "123K");
    case(4_500_000, "4.5M");
    case(2_000_000_000, "2B");

    assert_eq!(money(&BTreeMap::new()), "$0.00");

    assert_eq!(
      money(&[("EUR".into(), 2.5), ("USD".into(), 1_234_567.891)].into()),
      "2.50 EUR + $1,234,567.89",
    );

    assert_eq!(percent(0.004), "<1%");
    assert_eq!(percent(0.5), "50%");
  }
}
