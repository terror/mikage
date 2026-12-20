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

const DESCRIPTION: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

const BODY: f32 = 160.0;

const CHROME: f32 = 256.0;

const DIALOG: f32 = 576.0;

const HEADING: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

const LABEL: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

const SHORT: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

const WEEK: [usize; 7] = [1, 2, 3, 4, 5, 6, 0];

const WIDTH: f32 = 720.0;

pub(crate) fn automations(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let now = unix_ms();

  let header = row()
    .w_full()
    .center_y()
    .child(settings::heading(theme, "Automations").grow(1.0))
    .child(
      row()
        .key("automation-new")
        .h(28.0)
        .px(space::SPACE_2_5)
        .gap(space::SPACE_1_5)
        .center_y()
        .radius(radius::MD)
        .hover_fill(p.fill_hover)
        .press_fill(p.fill_press)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .label("New automation")
        .child(icon(&glyph::PLUS, 14.0).color(p.ink_secondary))
        .child(
          text("New automation")
            .font(typography::UI)
            .color(p.ink_secondary),
        )
        .on_press(|s: &mut State| s.automation = AutomationForm::new(true)),
    );

  let automations = s.model.automations();

  let content = if automations.is_empty() {
    empty(theme, now)
  } else {
    settings::group(
      theme,
      automations
        .iter()
        .map(|(id, automation)| entry(s, theme, *id, automation, now)),
    )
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
        .child(header)
        .child(content),
    )
    .scroll(ScrollSpec::default())
    .grow(1.0)
    .shrink()
    .min_h(0.0)
}

fn card(theme: &Theme, key: String) -> El {
  col()
    .key(key)
    .grow(1.0)
    .flex_basis(0.0)
    .min_w(0.0)
    .px(space::SPACE_3)
    .py(space::SPACE_3)
    .gap(space::SPACE_1)
    .radius(radius::LG)
    .box_shadow(shadow::ring(theme.palette.line))
}

pub(crate) fn clock(hour: u32, minute: u32) -> String {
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

pub(crate) fn dialog(
  s: &State,
  theme: &Theme,
  width: f32,
  height: f32,
) -> Option<El> {
  let form = &s.automation;

  if !form.open {
    return None;
  }

  let p = theme.palette;

  let (title, save) = if form.editing.is_some() {
    ("Edit automation", "Save automation")
  } else {
    ("New automation", "Create automation")
  };

  let project = s.automation_project();

  let harness = s.automation_harness();

  let header = col()
    .w_full()
    .px(space::SPACE_6)
    .pt(space::SPACE_6)
    .pb(space::SPACE_4)
    .gap(space::SPACE_2)
    .child(
      row()
        .w_full()
        .center_y()
        .child(text(title).font(HEADING).color(p.ink).grow(1.0))
        .child(
          icon_button::icon_button(
            theme,
            "automation-close",
            &glyph::CROSS,
            28.0,
            "Close",
          )
          .radius(radius::MD)
          .on_press(|s: &mut State| s.automation = AutomationForm::default()),
        ),
    )
    .child(
      text(
        "Run a prompt automatically on an interval, at a fixed time or once \
         at a set date.",
      )
      .font(DESCRIPTION)
      .color(p.ink_secondary)
      .wrap()
      .w_full(),
    );

  let threads = project.map_or_else(Vec::new, |project| {
    s.model
      .threads()
      .iter()
      .rev()
      .filter(|(_, thread)| {
        thread.project == project && thread.state == ThreadState::Open
      })
      .map(|(id, thread)| (*id, thread.title.clone()))
      .collect::<Vec<(ThreadId, String)>>()
  });

  let (destination, help) = match form.destination {
    Destination::NewThread => (
      "New thread each run".to_owned(),
      "Each run starts a new thread in its own worktree, with the harness \
       and options below.",
    ),
    Destination::Thread { thread } => (
      s.model
        .threads()
        .get(&thread)
        .map_or_else(|| thread.to_string(), |thread| thread.title.clone()),
      "Each run sends the prompt to this thread, after any run already \
       queued there.",
    ),
  };

  let destinations = threads.iter().fold(
    PopupMenu::new()
      .item(
        PopupItem::new("new-thread", "New thread each run")
          .checked(form.destination == Destination::NewThread),
      )
      .separator(),
    |menu, (thread, title)| {
      menu.item(
        PopupItem::new(thread.to_string(), format!("Continue {title}"))
          .checked(form.destination == Destination::Thread { thread: *thread }),
      )
    },
  );

  let projects = s.projects().into_iter().fold(PopupMenu::new(), |menu, id| {
    menu.item(
      PopupItem::new(id.to_string(), name(s, id)).checked(project == Some(id)),
    )
  });

  let harnesses =
    s.listed().into_iter().fold(PopupMenu::new(), |menu, name| {
      let label = s.unready(name).map_or_else(
        || s.label(name),
        |probe| format!("{} · {}", s.label(name), providers::status(probe)),
      );

      menu
        .item(PopupItem::new(name.to_string(), label).checked(*name == harness))
    });

  let options = (form.destination == Destination::NewThread)
    .then(|| options(s, theme, &harness, project))
    .flatten();

  let error = form.error.as_ref().map(|error| {
    text(error.clone())
      .key("automation-error")
      .font(typography::CAPTION)
      .color(p.danger)
      .wrap()
      .w_full()
  });

  let body = col()
    .w_full()
    .px(space::SPACE_6)
    .pb(space::SPACE_6)
    .gap(space::SPACE_5)
    .child(labelled(
      theme,
      "Name",
      field(
        theme,
        &form.title,
        "automation-title",
        "e.g. Check for failing tests",
        |s| &mut s.automation.title,
      )
      .w_full(),
    ))
    .child(labelled(
      theme,
      "Destination",
      col()
        .w_full()
        .gap(space::SPACE_2)
        .child(select(
          theme,
          "automation-destination",
          destination,
          destinations,
          |s, picked| {
            s.automation.destination = picked
              .parse::<ThreadId>()
              .map_or(Destination::NewThread, |thread| Destination::Thread {
                thread,
              });
          },
        ))
        .child(
          text(help)
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .wrap()
            .w_full(),
        ),
    ))
    .child(
      row()
        .w_full()
        .gap(space::SPACE_3)
        .child(
          labelled(
            theme,
            "Project",
            select(
              theme,
              "automation-project",
              project.map_or_else(String::new, |project| name(s, project)),
              projects,
              |s, picked| {
                if let Ok(project) = picked.parse::<ProjectId>() {
                  s.automation.project = Some(project);
                  s.automation.destination = Destination::NewThread;
                }
              },
            ),
          )
          .grow(1.0)
          .flex_basis(0.0)
          .min_w(0.0),
        )
        .child(
          labelled(
            theme,
            "Harness",
            select(
              theme,
              "automation-harness",
              s.label(&harness),
              harnesses,
              |s, picked| {
                if let Ok(harness) = picked.parse::<HarnessName>() {
                  s.automation.harness = Some(harness);
                  s.automation.config.clear();
                }
              },
            ),
          )
          .grow(1.0)
          .flex_basis(0.0)
          .min_w(0.0),
        ),
    )
    .child(labelled(theme, "Prompt", prompt(theme, form)))
    .children(options)
    .child(schedule(s, theme))
    .children(error);

  let footer = row()
    .w_full()
    .px(space::SPACE_6)
    .py(space::SPACE_4)
    .gap(space::SPACE_2)
    .justify_end()
    .fill(p.ink.alpha(0.022))
    .child(
      Button::new("automation-cancel", "Cancel")
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(|s: &mut State| s.automation = AutomationForm::default()),
    )
    .child(
      Button::new("automation-save", save)
        .variant(ButtonVariant::Primary)
        .build(theme)
        .on_press(|s: &mut State| s.submit_automation()),
    );

  let card = col()
    .key("automation-form")
    .w(DIALOG.min(width - space::SPACE_8))
    .radius(radius::XL)
    .clip_rounded(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .child(header)
    .child(
      col()
        .w_full()
        .max_h((height - CHROME).max(BODY))
        .child(body)
        .scroll(ScrollSpec::default()),
    )
    .child(hairline(p.line))
    .child(footer);

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("automation-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.automation = AutomationForm::default()),
      )
      .child(card),
  )
}

fn empty(theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let section = |title: &str, cards: Vec<El>| {
    col()
      .w_full()
      .gap(space::SPACE_3)
      .child(
        text(title.to_owned())
          .font(DESCRIPTION)
          .color(p.ink_secondary),
      )
      .child(row().w_full().gap(space::SPACE_3).children(cards))
  };

  let templates = Template::ALL
    .into_iter()
    .enumerate()
    .map(|(index, template)| {
      card(theme, format!("automation-template-{index}"))
        .hover_fill(p.fill_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .label(template.title())
        .child(
          row()
            .w_full()
            .center_y()
            .child(icon(template.glyph(), 14.0).color(p.ink_secondary))
            .child(el().grow(1.0))
            .child(
              text(words(&template.schedule(), now))
                .font(typography::LABEL)
                .color(p.ink_secondary),
            ),
        )
        .child(
          text(template.title())
            .font(TITLE)
            .color(p.ink)
            .pt(space::SPACE_2),
        )
        .child(
          text(template.prompt())
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .wrap()
            .w_full(),
        )
        .child(
          row()
            .pt(space::SPACE_2)
            .gap(space::SPACE_1)
            .center_y()
            .child(text("Use template").font(typography::LABEL).color(p.ink))
            .child(icon(&glyph::CHEVRON, 12.0).color(p.ink)),
        )
        .on_press(move |s: &mut State| {
          s.automation = AutomationForm::template(template);
        })
    })
    .collect::<Vec<El>>();

  let steps = [
    (
      &glyph::CLOCK,
      "On schedule",
      "An automation starts at its time while the mikage server is running.",
    ),
    (
      &glyph::BRANCH,
      "In its worktree",
      "Each run gets a fresh worktree, with the harness and options you chose.",
    ),
    (
      &glyph::COMPOSE,
      "As a thread",
      "It lands in the sidebar as a thread, like any other run.",
    ),
  ]
  .into_iter()
  .enumerate()
  .map(|(index, (glyph, title, description))| {
    card(theme, format!("automation-step-{index}"))
      .child(
        row()
          .gap(space::SPACE_2)
          .center_y()
          .child(icon(glyph, 14.0).color(p.ink_secondary))
          .child(text(title).font(TITLE).color(p.ink)),
      )
      .child(
        text(description)
          .font(typography::CAPTION)
          .color(p.ink_secondary)
          .wrap()
          .w_full(),
      )
  })
  .collect::<Vec<El>>();

  col()
    .w_full()
    .gap(space::SPACE_8)
    .child(
      col()
        .key("automations-empty")
        .w_full()
        .px(space::SPACE_6)
        .py(space::SPACE_8)
        .gap(space::SPACE_2)
        .items_center()
        .radius(radius::LG)
        .box_shadow(shadow::ring(p.line))
        .child(
          el()
            .size(36.0, 36.0)
            .center()
            .radius(radius::MD)
            .box_shadow(shadow::ring(p.line_strong))
            .child(icon(&glyph::CLOCK, 18.0).color(p.ink_secondary)),
        )
        .child(
          text("No automations yet")
            .font(typography::HEADING)
            .color(p.ink)
            .pt(space::SPACE_2),
        )
        .child(
          text(
            "An automation runs a prompt on a schedule, in a new worktree or \
             a thread, and shows up in the sidebar as a thread when it runs.",
          )
          .font(DESCRIPTION)
          .color(p.ink_secondary)
          .align(Align::Center)
          .wrap()
          .max_w(440.0),
        ),
    )
    .child(section("Start from an example", templates))
    .child(section("How a run works", steps))
}

fn entry(
  s: &State,
  theme: &Theme,
  id: AutomationId,
  automation: &Automation,
  now: i64,
) -> El {
  let p = theme.palette;

  let spec = &automation.spec;

  let runs = match automation.runs.len() {
    0 => None,
    1 => Some("1 run".to_owned()),
    runs => Some(format!("{runs} runs")),
  };

  let meta = [
    Some(words(&spec.schedule, now)),
    Some(upcoming(automation, now)),
    runs,
    Some(name(s, spec.project)),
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

  let (toggle, verb) = if automation.paused {
    (AutomationAction::Resume, "Resume")
  } else {
    (AutomationAction::Pause, "Pause")
  };

  let anchor = format!("automation-{id}/menu");

  let menu = PopupMenu::new()
    .item(PopupItem::new("edit", "Edit"))
    .item(PopupItem::new("run", "Run now"))
    .separator()
    .item(PopupItem::new("delete", "Delete"));

  row()
    .key(format!("automation-{id}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_4)
    .center_y()
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_1)
        .child(text(spec.title.clone()).font(TITLE).color(p.ink))
        .child(
          text(spec.prompt.lines().next().unwrap_or_default().to_owned())
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .truncate_fade()
            .w_full(),
        )
        .child(
          text(meta)
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .w_full(),
        )
        .children(skipped),
    )
    .child(
      switch(
        theme,
        format!("automation-{id}/toggle"),
        !automation.paused,
        &format!("{verb} {}", spec.title),
      )
      .on_press(move |s: &mut State| s.automate(id, toggle)),
    )
    .child(
      icon_button::icon_button(
        theme,
        anchor.clone(),
        &glyph::MORE,
        28.0,
        &format!("Actions for {}", spec.title),
      )
      .radius(radius::MD)
      .on_press(move |_: &mut State, tx: &mut Tx| {
        tx.popup_menu(
          menu.clone(),
          &anchor,
          move |s: &mut State, picked, _| {
            if let Some(picked) = picked {
              pick(s, id, picked);
            }
          },
        );
      }),
    )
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
    .h(32.0)
    .px(space::SPACE_2_5)
    .center_y()
    .radius(radius::MD)
    .box_shadow(shadow::ring(p.line_strong))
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

fn labelled(theme: &Theme, label: &str, content: El) -> El {
  col()
    .w_full()
    .gap(space::SPACE_2)
    .child(text(label.to_owned()).font(LABEL).color(theme.palette.ink))
    .child(content)
}

fn name(s: &State, project: ProjectId) -> String {
  s.model
    .projects()
    .get(&project)
    .map_or_else(String::new, |project| project.name.clone())
}

fn options(
  s: &State,
  theme: &Theme,
  harness: &HarnessName,
  project: Option<ProjectId>,
) -> Option<El> {
  let p = theme.palette;

  let catalog = s.catalog(harness);

  if catalog.is_empty() {
    return None;
  }

  let defaults = s.model.settings().config(project, harness);

  let buttons = catalog.iter().map(|option| {
    let current = s
      .automation
      .config
      .get(&option.id)
      .or_else(|| defaults.get(&option.id))
      .unwrap_or(&option.current)
      .clone();

    let label = option
      .values
      .iter()
      .find(|value| value.value == current)
      .map_or_else(|| current.clone(), |value| value.name.clone());

    let menu = option.values.iter().fold(PopupMenu::new(), |menu, value| {
      menu.item(
        PopupItem::new(value.value.clone(), value.name.clone())
          .checked(value.value == current),
      )
    });

    let key = format!("automation-option-{}", option.id);

    let anchor = key.clone();

    let id = option.id.clone();

    inspector::menu_button(theme, &key, &label, p.ink, Color::TRANSPARENT)
      .h(28.0)
      .px(space::SPACE_2_5)
      .box_shadow(shadow::ring(p.line_strong))
      .help(option.name.clone())
      .on_press(move |_: &mut State, tx: &mut Tx| {
        let id = id.clone();

        tx.popup_menu(
          menu.clone(),
          &anchor,
          move |s: &mut State, picked, _| {
            if let Some(picked) = picked {
              s.automation.config.insert(id.clone(), picked.to_owned());
            }
          },
        );
      })
  });

  Some(labelled(
    theme,
    "Options",
    row().gap(space::SPACE_2).children(buttons),
  ))
}

fn pick(s: &mut State, id: AutomationId, picked: &str) {
  match picked {
    "delete" => s.automate(id, AutomationAction::Delete),
    "edit" => s.edit_automation(id),
    "run" => s.automate(id, AutomationAction::Run),
    _ => {}
  }
}

fn prompt(theme: &Theme, form: &AutomationForm) -> El {
  let p = theme.palette;

  el()
    .w_full()
    .px(space::SPACE_2_5)
    .py(space::SPACE_2)
    .radius(radius::MD)
    .box_shadow(shadow::ring(p.line_strong))
    .focus_within_ring(0.5, -0.5, p.focus)
    .child(auto_grow(
      text_input(&form.prompt, typography::UI)
        .key("automation-prompt")
        .label("Prompt")
        .placeholder(
          "What should the agent do each time this runs?",
          p.ink_tertiary,
        )
        .color(p.ink)
        .w_full()
        .return_inserts_newline(true)
        .on_edit(|s: &mut State| &mut s.automation.prompt),
      3,
      8,
    ))
}

fn schedule(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let form = &s.automation;

  let caption = |label: &str| {
    text(label.to_owned())
      .font(typography::UI)
      .color(p.ink_secondary)
  };

  let kinds = ScheduleKind::ALL.into_iter().map(|kind| {
    settings::choice(
      theme,
      format!("automation-kind-{}", kind.slug()),
      kind.name(),
      kind == form.kind,
    )
    .on_press(move |s: &mut State| s.automation.kind = kind)
  });

  let detail = match form.kind {
    ScheduleKind::Cron => row()
      .w_full()
      .gap(space::SPACE_2)
      .center_y()
      .child(caption("Expression"))
      .child(
        field(
          theme,
          &form.schedule,
          "automation-schedule",
          "0 9 * * 1-5",
          |s| &mut s.automation.schedule,
        )
        .grow(1.0)
        .shrink()
        .min_w(0.0),
      )
      .child(caption("server time")),
    ScheduleKind::Daily => row()
      .w_full()
      .gap(space::SPACE_2)
      .center_y()
      .child(caption("Run at"))
      .child(
        field(theme, &form.time, "automation-time", "9:00 AM", |s| {
          &mut s.automation.time
        })
        .w(112.0),
      )
      .child(caption("on"))
      .child(segmented(
        theme,
        WEEK.into_iter().map(|day| {
          settings::choice(
            theme,
            format!("automation-day-{day}"),
            SHORT[day],
            form.days[day],
          )
          .on_press(move |s: &mut State| {
            s.automation.days[day] = !s.automation.days[day];
          })
        }),
      )),
    ScheduleKind::Interval => row()
      .w_full()
      .gap(space::SPACE_2)
      .center_y()
      .child(caption("Run every"))
      .child(
        field(theme, &form.schedule, "automation-schedule", "60", |s| {
          &mut s.automation.schedule
        })
        .w(96.0),
      )
      .child(caption("minutes")),
    ScheduleKind::Once => row()
      .w_full()
      .gap(space::SPACE_2)
      .center_y()
      .child(caption("Run on"))
      .child(
        field(
          theme,
          &form.schedule,
          "automation-schedule",
          "2026-01-01T09:00:00Z",
          |s| &mut s.automation.schedule,
        )
        .w(240.0),
      ),
  };

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(
      row()
        .w_full()
        .center_y()
        .child(text("Schedule").font(LABEL).color(p.ink).grow(1.0))
        .child(segmented(theme, kinds)),
    )
    .child(detail)
}

fn segmented(theme: &Theme, choices: impl IntoIterator<Item = El>) -> El {
  row()
    .px(2.0)
    .py(2.0)
    .gap(space::SPACE_0_5)
    .radius(radius::MD)
    .box_shadow(shadow::ring(theme.palette.line))
    .children(choices)
}

fn select(
  theme: &Theme,
  key: &str,
  label: String,
  menu: PopupMenu,
  pick: impl Fn(&mut State, &str) + Clone + 'static,
) -> El {
  let p = theme.palette;

  let anchor = key.to_owned();

  row()
    .key(key.to_owned())
    .w_full()
    .h(32.0)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::MD)
    .box_shadow(shadow::ring(p.line_strong))
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(label.clone())
    .child(
      text(label)
        .font(typography::UI)
        .color(p.ink)
        .truncate_fade()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(icon(&glyph::CHEVRON_DOWN, 14.0).color(p.ink_secondary))
    .on_press(move |_: &mut State, tx: &mut Tx| {
      let pick = pick.clone();

      tx.popup_menu(menu.clone(), &anchor, move |s: &mut State, picked, _| {
        if let Some(picked) = picked {
          pick(s, picked);
        }
      });
    })
}

fn switch(theme: &Theme, key: String, on: bool, label: &str) -> El {
  let p = theme.palette;

  let track = row()
    .key(key)
    .w(32.0)
    .h(18.0)
    .px(2.0)
    .center_y()
    .radius(radius::FULL)
    .label(label.to_owned())
    .help(label.to_owned());

  let track = if on {
    track.justify_end().fill(p.primary)
  } else {
    track.box_shadow(shadow::ring(p.line_strong))
  };

  track.child(el().size(14.0, 14.0).radius(radius::FULL).fill(if on {
    p.on_primary
  } else {
    p.ink_secondary
  }))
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
    case("0 9 * * 1,3,5", "Mon, Wed, Fri at 9:00 AM");
    case("*/5 * * * *", "Cron */5 * * * *");
    case("0 9 1 * *", "Cron 0 9 1 * *");
  }
}
