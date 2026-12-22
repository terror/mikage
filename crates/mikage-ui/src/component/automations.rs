use super::*;

const DAYS: [&str; 7] = [
  "Sundays",
  "Mondays",
  "Tuesdays",
  "Wednesdays",
  "Thursdays",
  "Fridays",
  "Saturdays",
];

const WIDTH: f32 = 720.0;

pub(crate) fn automations(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let now = unix_ms();

  let automations = s.model.automations();

  let body = if automations.is_empty() {
    templates(theme)
  } else {
    scheduled(s, theme, now)
  };

  col()
    .key("automations")
    .w_full()
    .px(space::SPACE_6)
    .pt(space::SPACE_10)
    .pb(space::SPACE_6)
    .items_center()
    .child(
      col()
        .w_full()
        .max_w(WIDTH)
        .gap(space::SPACE_3)
        .child(
          col()
            .w_full()
            .gap(space::SPACE_1)
            .pb(space::SPACE_2)
            .child(settings::heading(theme, "Scheduled"))
            .child(
              text("Ask an agent to run work on a schedule. Open one to change it.")
                .font(typography::ROW)
                .color(p.ink_secondary)
                .wrap()
                .px(space::SPACE_4),
            ),
        )
        .child(composer::composer(s, theme, now))
        .child(body.pt(space::SPACE_6)),
    )
    .scroll(ScrollSpec::default())
    .grow(1.0)
    .shrink()
    .min_h(0.0)
}

fn clock(hour: u32, minute: u32) -> String {
  let meridiem = if hour < 12 { "AM" } else { "PM" };

  let hour = match hour % 12 {
    0 => 12,
    hour => hour,
  };

  format!("{hour}:{minute:02} {meridiem}")
}

fn cron(expression: &str) -> String {
  let number = |field: &str| field.parse::<u32>().ok();

  let words = match expression.split(' ').collect::<Vec<&str>>().as_slice() {
    [minute, "*", "*", "*", "*"] => {
      number(minute).map(|minute| format!("Hourly at :{minute:02}"))
    }
    [minute, hour, "*", "*", day] => {
      number(minute).zip(number(hour)).and_then(|(minute, hour)| {
        let clock = clock(hour, minute);

        match *day {
          "*" => Some(format!("Daily at {clock}")),
          "1-5" => Some(format!("Weekdays at {clock}")),
          day => days(day).map(|days| format!("{days} at {clock}")),
        }
      })
    }
    _ => None,
  };

  words.unwrap_or_else(|| format!("Cron {expression}"))
}

fn days(field: &str) -> Option<String> {
  let days = field
    .split(',')
    .map(|day| day.parse::<usize>().ok().filter(|day| *day <= 7))
    .collect::<Option<Vec<usize>>>()?;

  match days.as_slice() {
    [day] => Some(DAYS[day % 7].into()),
    days => Some(
      days
        .iter()
        .map(|day| &DAYS[day % 7][..3])
        .collect::<Vec<&str>>()
        .join(", "),
    ),
  }
}

fn entry(
  s: &State,
  theme: &Theme,
  id: AutomationId,
  automation: &Automation,
  now: i64,
) -> El {
  let spec = &automation.spec;

  let running = automation
    .runs
    .last()
    .and_then(|run| s.model.runs().get(run))
    .is_some_and(|run| {
      matches!(run.state, RunState::Queued | RunState::Running)
    });

  let schedule = words(&spec.schedule, now);

  let status = if running && !automation.paused {
    "Running now".to_owned()
  } else {
    upcoming(automation, now)
  };

  let (glyph, first, second) = if automation.paused {
    (&glyph::PAUSE, status, schedule)
  } else {
    (&glyph::CLOCK, schedule, status)
  };

  let meta = [
    Some(first),
    Some(second),
    automation
      .skipped
      .as_ref()
      .map(|_| "Skipped the last run".to_owned()),
    Some(name(s, spec.project)),
  ]
  .into_iter()
  .flatten()
  .collect::<Vec<String>>()
  .join(" · ");

  let paused = automation.paused;

  let verb = if paused { "Resume" } else { "Pause" };

  let anchor = format!("automation-{id}/menu");

  let menu = PopupMenu::new()
    .item(PopupItem::new("run", "Run now"))
    .item(PopupItem::new("toggle", verb))
    .separator()
    .item(PopupItem::new("delete", "Delete").destructive(true));

  let more = icon_button::icon_button(
    theme,
    anchor.clone(),
    &glyph::MORE,
    28.0,
    &format!("Actions for {}", spec.title),
  )
  .radius(radius::MD)
  .group_opacity(0.0, 1.0)
  .on_press(move |_: &mut State, tx: &mut Tx| {
    tx.popup_menu(menu.clone(), &anchor, move |s: &mut State, picked, _| {
      match picked {
        Some("delete") => {
          s.run(Command::DeleteAutomation { automation: id });
        }
        Some("run") => {
          s.run(Command::RunAutomation { automation: id });
        }
        Some("toggle") => {
          s.run(Command::PauseAutomation {
            automation: id,
            paused: !paused,
          });
        }
        _ => {}
      }
    });
  });

  let entry = item(
    theme,
    format!("automation-{id}"),
    glyph,
    (line::flatten(&spec.title), meta),
    automation.paused,
    more,
  )
  .label(spec.title.clone());

  let entry = match &automation.skipped {
    Some(reason) => entry.help(format!("Skipped: {reason}")),
    None => entry,
  };

  entry.on_press(move |s: &mut State, tx: &mut Tx| {
    s.open_automation(id);
    tx.focus_when_shown("composer", false);
  })
}

fn filters(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("automation-filter")
    .gap(space::SPACE_1)
    .center_y()
    .children(AutomationFilter::ALL.map(|filter| {
      let selected = s.automation_filter == filter;

      let (font, ink, fill) = if selected {
        (typography::UI_STRONG, p.ink, p.fill_selected)
      } else {
        (typography::UI, p.ink_secondary, Color::TRANSPARENT)
      };

      el()
        .key(format!("automation-filter-{}", filter.key()))
        .h(28.0)
        .px(space::SPACE_3)
        .center()
        .radius(radius::FULL)
        .fill(fill)
        .hover_fill(if selected {
          p.fill_selected
        } else {
          p.fill_hover
        })
        .press_fill(p.fill_press)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .label(filter.name())
        .child(text(filter.name()).font(font).color(ink))
        .on_press(move |s: &mut State| s.automation_filter = filter)
    }))
}

fn item(
  theme: &Theme,
  key: String,
  glyph: &'static Icon,
  (title, meta): (String, String),
  muted: bool,
  trailing: El,
) -> El {
  let p = theme.palette;

  let (ink, quiet) = if muted {
    (p.ink_secondary, p.ink_tertiary)
  } else {
    (p.ink, p.ink_secondary)
  };

  row()
    .key(key)
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_4)
    .center_y()
    .radius(radius::LG)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .hover_group()
    .child(icon(glyph, 16.0).color(quiet))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_0_5)
        .child(
          text(title)
            .font(typography::ROW_STRONG)
            .color(ink)
            .truncate_fade()
            .w_full(),
        )
        .child(
          text(meta)
            .font(typography::UI)
            .color(quiet)
            .truncate_fade()
            .w_full(),
        ),
    )
    .child(trailing)
}

fn list(theme: &Theme, rows: impl IntoIterator<Item = El>) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .children(rows.into_iter().enumerate().flat_map(|(index, row)| {
      (index > 0)
        .then(|| el().h(1.0).mx(space::SPACE_4).fill(p.line))
        .into_iter()
        .chain([row])
    }))
}

pub(crate) fn name(s: &State, project: ProjectId) -> String {
  s.model
    .projects()
    .get(&project)
    .map_or_else(String::new, |project| project.name.clone())
}

fn scheduled(s: &State, theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let filter = s.automation_filter;

  let rows = s
    .model
    .automations()
    .iter()
    .filter(|(_, automation)| filter.keep(automation))
    .map(|(id, automation)| entry(s, theme, *id, automation, now))
    .collect::<Vec<El>>();

  let body = if rows.is_empty() {
    let (title, description) = filter.empty();

    col()
      .key("automations-none")
      .w_full()
      .px(space::SPACE_4)
      .py(space::SPACE_3)
      .gap(space::SPACE_0_5)
      .child(
        text(title)
          .font(typography::ROW_STRONG)
          .color(p.ink_secondary),
      )
      .child(
        text(description)
          .font(typography::UI)
          .color(p.ink_tertiary)
          .wrap()
          .w_full(),
      )
  } else {
    list(theme, rows)
  };

  col()
    .w_full()
    .gap(space::SPACE_2)
    .child(
      row()
        .w_full()
        .pl(space::SPACE_4)
        .center_y()
        .child(
          text("Tasks")
            .font(typography::UI_STRONG)
            .color(p.ink_secondary)
            .grow(1.0),
        )
        .child(filters(s, theme)),
    )
    .child(body)
}

fn templates(theme: &Theme) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .gap(space::SPACE_2)
    .child(
      text("Recommended")
        .font(typography::UI_STRONG)
        .color(p.ink_secondary)
        .px(space::SPACE_4),
    )
    .child(list(
      theme,
      Example::ALL
        .into_iter()
        .enumerate()
        .map(|(index, example)| {
          item(
            theme,
            format!("automation-example-{index}"),
            example.glyph(),
            (example.title().to_owned(), example.text().to_owned()),
            false,
            icon(&glyph::PLUS, 16.0).color(p.ink_tertiary),
          )
          .label(example.title())
          .on_press(move |s: &mut State, tx: &mut Tx| {
            s.composed_mut().text = TextEdit::new(example.text());
            tx.focus("automation-request", false);
          })
        }),
    ))
}

fn upcoming(automation: &Automation, now: i64) -> String {
  if automation.paused {
    return "Paused".into();
  }

  let Some(next) = automation.next else {
    return "Not scheduled".into();
  };

  let seconds = u64::try_from((i64::from(next) - now) / 1000).unwrap_or(0);

  if seconds < 60 {
    "Next run in under a minute".into()
  } else {
    format!("Next run in {}", Elapsed(seconds).ago())
  }
}

pub(crate) fn words(schedule: &Schedule, now: i64) -> String {
  match schedule {
    Schedule::Cron { expression } => cron(&expression.to_string()),
    Schedule::Interval { minutes } => match minutes.get() {
      1 => "Every minute".into(),
      60 => "Every hour".into(),
      1440 => "Every day".into(),
      minutes if minutes % 1440 == 0 => {
        format!("Every {} days", minutes / 1440)
      }
      minutes if minutes % 60 == 0 => format!("Every {} hours", minutes / 60),
      minutes => format!("Every {minutes} minutes"),
    },
    Schedule::Once { at } => {
      format!("Once at {}", Stamp::new(i64::from(*at), now).long())
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn upcoming() {
    #[track_caller]
    fn case(paused: bool, next: Option<i64>, expected: &str) {
      let automation = Automation {
        next: next.map(|next| Timestamp::from(1_000_000 + next * 1000)),
        paused,
        runs: Vec::new(),
        skipped: None,
        spec: AutomationSpec {
          config: BTreeMap::new(),
          harness: "foo".parse().unwrap(),
          project: ProjectId::generate(),
          prompt: "bar".into(),
          schedule: Schedule::Interval {
            minutes: NonZeroU32::MIN,
          },
          title: "baz".into(),
        },
        thread: None,
      };

      assert_eq!(super::upcoming(&automation, 1_000_000), expected);
    }

    case(true, Some(60), "Paused");
    case(false, None, "Not scheduled");
    case(false, Some(59), "Next run in under a minute");
    case(false, Some(60), "Next run in 1m");
    case(false, Some(7200), "Next run in 2h");
  }

  #[test]
  fn words() {
    #[track_caller]
    fn case(schedule: &str, expected: &str) {
      let schedule = match schedule.parse::<u32>() {
        Ok(minutes) => Schedule::Interval {
          minutes: NonZeroU32::new(minutes).unwrap(),
        },
        Err(_) => Schedule::Cron {
          expression: schedule.parse().unwrap(),
        },
      };

      assert_eq!(super::words(&schedule, 0), expected);
    }

    case("1", "Every minute");
    case("45", "Every 45 minutes");
    case("60", "Every hour");
    case("360", "Every 6 hours");
    case("1440", "Every day");
    case("2880", "Every 2 days");
    case("5 * * * *", "Hourly at :05");
    case("0 9 * * *", "Daily at 9:00 AM");
    case("0 12 * * *", "Daily at 12:00 PM");
    case("30 14 * * 1-5", "Weekdays at 2:30 PM");
    case("0 0 * * 1", "Mondays at 12:00 AM");
    case("0 0 * * 7", "Sundays at 12:00 AM");
    case("0 9 * * 1,3,5", "Mon, Wed, Fri at 9:00 AM");
    case("*/5 * * * *", "Cron */5 * * * *");
    case("0 9 1 * *", "Cron 0 9 1 * *");
  }
}
