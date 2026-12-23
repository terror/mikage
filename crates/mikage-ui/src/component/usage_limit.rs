use super::*;

fn choice(
  theme: &Theme,
  key: String,
  label: &str,
  variant: ButtonVariant,
  thread: ThreadId,
  when: ResumeWhen,
) -> El {
  Button::new(key, label)
    .variant(variant)
    .size(ButtonSize::Sm)
    .build(theme)
    .on_press(move |s: &mut State| {
      s.run(Command::ResumeLimited { thread, when });
    })
}

fn choices(
  s: &State,
  theme: &Theme,
  run: RunId,
  thread: ThreadId,
  limit: UsageLimit,
  now: i64,
) -> Vec<El> {
  let try_now = |variant| {
    choice(
      theme,
      format!("run-{run}/try-now"),
      "Try now",
      variant,
      thread,
      ResumeWhen::Now,
    )
  };

  match limit {
    UsageLimit::Resets { at } if i64::from(at) > now => {
      let snooze =
        Button::new(format!("run-{run}/snooze"), "Snooze until reset")
          .variant(ButtonVariant::Outline)
          .size(ButtonSize::Sm)
          .build(theme)
          .on_press(move |s: &mut State| {
            s.bulk(Bulk::Snooze, &[thread], Some(at));
          });

      let snoozed = Bulk::Snooze.targets(s, &[thread], Some(at)).is_empty();

      [choice(
        theme,
        format!("run-{run}/resume-at-reset"),
        "Resume at reset",
        ButtonVariant::Primary,
        thread,
        ResumeWhen::AtReset,
      )]
      .into_iter()
      .chain((!snoozed).then_some(snooze))
      .chain([try_now(ButtonVariant::Outline)])
      .collect()
    }
    UsageLimit::Resets { .. } | UsageLimit::Unknown => {
      vec![try_now(ButtonVariant::Outline)]
    }
    UsageLimit::Resuming { .. } => vec![choice(
      theme,
      format!("run-{run}/cancel-resume"),
      "Cancel",
      ButtonVariant::Outline,
      thread,
      ResumeWhen::Never,
    )],
  }
}

pub(crate) fn time(limit: UsageLimit, now: i64) -> Option<String> {
  let at = i64::from(limit.at()?);

  let stamp = Stamp::new(at, now);

  Some(match limit {
    UsageLimit::Resuming { .. } => format!("Resumes {stamp}"),
    _ if at <= now => format!("Reset {stamp}"),
    _ => {
      format!("Resets {stamp}, in {}", Elapsed::between(now, at).rough())
    }
  })
}

pub(crate) fn usage_limit(
  s: &State,
  theme: &Theme,
  id: RunId,
  thread: ThreadId,
  message: &str,
  resets: Option<Timestamp>,
  now: i64,
) -> El {
  let p = theme.palette;

  let current = s
    .model
    .limit(thread)
    .filter(|(limited, _)| *limited == id)
    .map(|(_, limit)| limit);

  let limit = current.unwrap_or_else(|| {
    resets.map_or(UsageLimit::Unknown, |at| UsageLimit::Resets { at })
  });

  let held = (current.is_some() && !s.queued(thread).is_empty())
    .then(|| "Queued messages are paused.".to_owned());

  let line = |line: String| {
    text(line)
      .font(typography::UI)
      .color(p.ink_secondary)
      .shrink()
      .min_w(0.0)
  };

  col()
    .key(format!("run-{id}/limited"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2_5)
    .radius(radius::LG)
    .fill(p.signal_connecting.alpha(0.1))
    .child(
      col()
        .w_full()
        .gap(space::SPACE_1)
        .child(
          row()
            .gap(space::SPACE_1_5)
            .center_y()
            .child(icon(&glyph::CLOCK, 14.0).color(p.signal_connecting))
            .child(
              text("Usage limit reached")
                .font(typography::UI_STRONG)
                .color(p.ink),
            ),
        )
        .child(line(time(limit, now).unwrap_or_else(|| message.to_owned())))
        .children(held.map(line)),
    )
    .children(current.map(|limit| {
      row()
        .flex_wrap()
        .gap(space::SPACE_2)
        .children(choices(s, theme, id, thread, limit, now))
    }))
}
