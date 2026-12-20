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

const LABEL: f32 = 72.0;

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

const WIDTH: f32 = 720.0;

pub(crate) fn automations(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let now = unix_ms();

  let header = row()
    .w_full()
    .center_y()
    .child(settings::heading(theme, "Scheduled prompts").grow(1.0))
    .children((!s.automation.open).then(|| {
      Button::new("automation-new", "New automation")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(|s: &mut State| s.automation.open = true)
    }));

  let automations = s.model.automations();

  let empty = (automations.is_empty() && !s.automation.open).then(|| {
    text("No automations yet. Schedule a prompt to run in a new thread.")
      .font(typography::UI)
      .color(p.ink_tertiary)
      .px(space::SPACE_4)
  });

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
        .child(header)
        .children(s.automation.open.then(|| form(s, theme)))
        .children(empty)
        .children(
          automations
            .iter()
            .map(|(id, automation)| card(s, theme, *id, automation, now)),
        ),
    )
    .scroll(ScrollSpec::default())
    .grow(1.0)
    .shrink()
    .min_h(0.0)
}

fn card(
  s: &State,
  theme: &Theme,
  id: AutomationId,
  automation: &Automation,
  now: i64,
) -> El {
  let p = theme.palette;

  let spec = &automation.spec;

  let project = s
    .model
    .projects()
    .get(&spec.project)
    .map_or("", |project| project.name.as_str());

  let runs = match automation.runs.len() {
    0 => None,
    1 => Some("1 run".to_owned()),
    runs => Some(format!("{runs} runs")),
  };

  let meta = [
    Some(words(&spec.schedule, now)),
    Some(upcoming(automation, now)),
    runs,
    Some(project.to_owned()),
    Some(s.label(&spec.harness)),
  ]
  .into_iter()
  .flatten()
  .collect::<Vec<String>>()
  .join(" · ");

  let skipped = automation.skipped.as_ref().map(|reason| {
    text(format!("Skipped: {reason}"))
      .font(typography::CAPTION)
      .color(p.ink_secondary)
      .wrap()
      .w_full()
  });

  let (toggle, label) = if automation.paused {
    (AutomationAction::Resume, "Resume")
  } else {
    (AutomationAction::Pause, "Pause")
  };

  row()
    .key(format!("automation-{id}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_4)
    .center_y()
    .radius(radius::LG)
    .fill(p.surface_soft)
    .box_shadow(shadow::ring(p.line))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_1)
        .child(text(spec.title.clone()).font(TITLE).color(p.ink))
        .child(
          text(spec.prompt.clone())
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .max_lines(2)
            .w_full(),
        )
        .child(
          text(meta)
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .w_full(),
        )
        .children(skipped),
    )
    .child(
      row()
        .gap(space::SPACE_1)
        .child(
          Button::new(format!("automation-{id}/run"), "Run now")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Outline)
            .build(theme)
            .on_press(move |s: &mut State| {
              s.automate(id, AutomationAction::Run);
            }),
        )
        .child(
          Button::new(format!("automation-{id}/toggle"), label)
            .size(ButtonSize::Sm)
            .build(theme)
            .on_press(move |s: &mut State| s.automate(id, toggle)),
        )
        .child(
          Button::new(format!("automation-{id}/delete"), "Delete")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Danger)
            .build(theme)
            .on_press(move |s: &mut State| {
              s.automate(id, AutomationAction::Delete);
            }),
        ),
    )
}

fn choice(theme: &Theme, key: String, label: &str, chosen: bool) -> El {
  let p = theme.palette;

  el()
    .key(key)
    .h(28.0)
    .px(space::SPACE_2_5)
    .center()
    .radius(radius::MD)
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
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(
      text(label.to_owned())
        .font(typography::UI)
        .color(if chosen { p.ink } else { p.ink_secondary }),
    )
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
          day => number(day).map(|day| {
            format!(
              "{} at {clock}",
              DAYS[usize::try_from(day % 7).unwrap_or_default()]
            )
          }),
        }
      })
    }
    _ => None,
  };

  words.unwrap_or_else(|| format!("Cron {expression}"))
}

fn field(
  theme: &Theme,
  edit: &TextEdit,
  key: &str,
  placeholder: &str,
  lens: fn(&mut State) -> &mut TextEdit,
) -> El {
  let p = theme.palette;

  row()
    .w_full()
    .h(32.0)
    .px(space::SPACE_2_5)
    .center_y()
    .radius(radius::MD)
    .fill(p.fill_hover)
    .focus_within_ring(0.5, -0.5, p.focus)
    .child(
      text_input(edit, typography::UI)
        .key(key.to_owned())
        .label(placeholder.to_owned())
        .placeholder(placeholder.to_owned(), p.ink_tertiary)
        .color(p.ink)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .on_edit(lens)
        .on_submit(|s: &mut State, _| s.submit_automation()),
    )
}

fn form(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let form = &s.automation;

  let labelled = |label: &str, content: El| {
    row()
      .w_full()
      .gap(space::SPACE_3)
      .center_y()
      .child(
        text(label.to_owned())
          .font(typography::UI)
          .color(p.ink_secondary)
          .w(LABEL),
      )
      .child(content.grow(1.0).shrink().min_w(0.0))
  };

  let chosen = s.automation_project();

  let projects = s.projects().into_iter().map(|project| {
    let name = s
      .model
      .projects()
      .get(&project)
      .map_or("", |project| project.name.as_str());

    choice(
      theme,
      format!("automation-project-{project}"),
      name,
      chosen == Some(project),
    )
    .on_press(move |s: &mut State| s.automation.project = Some(project))
  });

  let harness = s.automation_harness();

  let harnesses = s.listed().into_iter().map(|name| {
    let picked = name.clone();

    choice(
      theme,
      format!("automation-harness-{name}"),
      &s.label(name),
      *name == harness,
    )
    .on_press(move |s: &mut State| s.automation.harness = Some(picked.clone()))
  });

  let kinds = ScheduleKind::ALL.into_iter().map(|kind| {
    choice(
      theme,
      format!("automation-kind-{}", kind.name().to_lowercase()),
      kind.name(),
      kind == form.kind,
    )
    .on_press(move |s: &mut State| s.automation.kind = kind)
  });

  let error = form.error.as_ref().map(|error| {
    text(error.clone())
      .key("automation-error")
      .font(typography::CAPTION)
      .color(p.danger)
      .wrap()
      .w_full()
  });

  col()
    .key("automation-form")
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_4)
    .gap(space::SPACE_3)
    .radius(radius::LG)
    .fill(p.surface_soft)
    .box_shadow(shadow::ring(p.line))
    .child(labelled(
      "Title",
      field(
        theme,
        &form.title,
        "automation-title",
        "Defaults to the prompt's first line",
        |s| &mut s.automation.title,
      ),
    ))
    .child(labelled(
      "Prompt",
      field(
        theme,
        &form.prompt,
        "automation-prompt",
        "What each run asks the agent to do",
        |s| &mut s.automation.prompt,
      ),
    ))
    .child(labelled(
      "Project",
      row().gap(space::SPACE_1).children(projects),
    ))
    .child(labelled(
      "Harness",
      row().gap(space::SPACE_1).children(harnesses),
    ))
    .child(labelled(
      "Schedule",
      row()
        .gap(space::SPACE_2)
        .center_y()
        .child(row().gap(space::SPACE_1).children(kinds))
        .child(
          field(
            theme,
            &form.schedule,
            "automation-schedule",
            form.kind.placeholder(),
            |s| &mut s.automation.schedule,
          )
          .grow(1.0)
          .shrink()
          .min_w(0.0),
        ),
    ))
    .children(error)
    .child(
      row()
        .w_full()
        .gap(space::SPACE_2)
        .center_y()
        .child(
          text("Each run starts a new thread.")
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .grow(1.0),
        )
        .child(
          Button::new("automation-cancel", "Cancel")
            .size(ButtonSize::Sm)
            .build(theme)
            .on_press(|s: &mut State| s.automation = AutomationForm::default()),
        )
        .child(
          Button::new("automation-create", "Create")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Primary)
            .build(theme)
            .on_press(|s: &mut State| s.submit_automation()),
        ),
    )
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
          destination: Destination::NewThread,
          harness: "foo".parse().unwrap(),
          project: ProjectId::generate(),
          prompt: "bar".into(),
          schedule: Schedule::Interval {
            minutes: NonZeroU32::MIN,
          },
          title: "baz".into(),
        },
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
    case("*/5 * * * *", "Cron */5 * * * *");
    case("0 9 1 * *", "Cron 0 9 1 * *");
  }
}
