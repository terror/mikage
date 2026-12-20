use super::*;

const VISIBLE: usize = 9;

const WIDTH: f32 = 576.0;

fn footer(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let hint = |keys: &[&str], label: &str| {
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(keycap::keycap(theme, keys))
      .child(
        text(label.to_owned())
          .font(typography::UI)
          .color(p.ink_secondary),
      )
  };

  row()
    .key("palette-footer")
    .w_full()
    .h(40.0)
    .px(space::SPACE_4)
    .gap(space::SPACE_3)
    .center_y()
    .child(hint(&["↑", "↓"], "Navigate"))
    .child(hint(&["Enter"], "Select"))
    .children(s.page.map(|_| hint(&["Backspace"], "Back")))
    .child(hint(
      &["Esc"],
      if s.page.is_some() { "Back" } else { "Close" },
    ))
}

fn group(s: &State, entry: Entry) -> &'static str {
  if let Some(page) = s.page {
    return page.name();
  }

  match entry {
    Entry::Action(_) | Entry::Appearance(_) | Entry::Create => "Actions",
    Entry::Project(_) => "Projects",
    Entry::Setting(_) => "Settings",
    Entry::Thread(..) => "Threads",
  }
}

fn item(
  s: &State,
  theme: &Theme,
  entry: Entry,
  index: usize,
  chosen: bool,
) -> El {
  let p = theme.palette;

  let (leading, title, inline, detail, trailing, keys) = match entry {
    Entry::Action(action) => (
      icon(action.glyph(), 16.0).color(p.ink_secondary),
      action.name(s),
      action.detail(s),
      None,
      None,
      action.keys().iter().map(|key| (*key).to_owned()).collect(),
    ),
    Entry::Appearance(appearance) => (
      icon(appearance.glyph(), 16.0).color(p.ink_secondary),
      appearance.name().to_owned(),
      None,
      None,
      (s.appearance == appearance).then(|| {
        text("Current")
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
      }),
      Vec::new(),
    ),
    Entry::Create => (
      icon(&glyph::COMPOSE, 16.0).color(p.ink_secondary),
      format!("New thread \"{}\"", s.query.text.trim()),
      None,
      None,
      None,
      vec!["Enter".to_owned()],
    ),
    Entry::Project(project) => (
      icon(&glyph::FOLDER, 16.0).color(p.ink_secondary),
      s.model.projects()[&project].name.clone(),
      None,
      None,
      None,
      Vec::new(),
    ),
    Entry::Setting(pane) => (
      icon(&glyph::SETTINGS, 16.0).color(p.ink_secondary),
      pane.setting().to_owned(),
      Some(pane.name().to_owned()),
      None,
      None,
      Vec::new(),
    ),
    Entry::Thread(id, status) => {
      let position = (0..9).find(|n| s.numbered(*n) == Some(id));

      let thread = &s.model.threads()[&id];

      let project = s
        .model
        .projects()
        .get(&thread.project)
        .map_or("", |project| project.name.as_str());

      let word = match status {
        Status::Idle => thread
          .harness
          .as_ref()
          .map_or_else(|| "New".to_owned(), ToString::to_string),
        status => status.word().to_owned(),
      };

      let current = s.thread() == Some(id);

      let detail = row()
        .gap(space::SPACE_1_5)
        .center_y()
        .child(sidebar::badge(theme, project))
        .child(
          text(
            [project.to_owned(), word]
              .into_iter()
              .chain(current.then(|| "Current thread".to_owned()))
              .collect::<Vec<String>>()
              .join(" · "),
          )
          .font(typography::CAPTION)
          .color(p.ink_secondary)
          .truncate_fade()
          .shrink()
          .min_w(0.0),
        );

      (
        el()
          .size(16.0, 16.0)
          .center()
          .child(status_glyph::status_glyph(theme, status)),
        thread.title.clone(),
        None,
        Some(detail),
        Some(
          text(format!(
            "{} ago",
            Elapsed::between(s.active_at(id), unix_ms()).ago()
          ))
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
        ),
        position
          .map_or_else(Vec::new, |n| vec!["⌘".to_owned(), (n + 1).to_string()]),
      )
    }
  };

  let keys = keys.iter().map(String::as_str).collect::<Vec<&str>>();

  let two = detail.is_some();

  row()
    .key(format!("palette-{index}"))
    .w_full()
    .h(if two { 46.0 } else { 32.0 })
    .px(space::SPACE_2)
    .gap(space::SPACE_2_5)
    .center_y()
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
    .child(el().size(16.0, 16.0).center().child(leading))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_0_5)
        .child(
          row()
            .w_full()
            .gap(space::SPACE_1_5)
            .center_y()
            .child(
              text(title)
                .font(typography::BODY)
                .color(p.ink)
                .truncate_fade()
                .shrink()
                .min_w(0.0),
            )
            .children(inline.map(|inline| {
              text(inline)
                .font(typography::CAPTION)
                .color(p.ink_tertiary)
                .truncate_fade()
                .shrink()
                .min_w(0.0)
            })),
        )
        .children(detail),
    )
    .children(trailing)
    .children((!keys.is_empty()).then(|| keycap::keycap(theme, &keys)))
    .on_press(move |s: &mut State, tx: &mut Tx| s.choose(entry, tx))
}

pub(crate) fn palette(
  s: &State,
  theme: &Theme,
  width: f32,
  height: f32,
) -> Option<El> {
  if s.palette == Visibility::Hidden {
    return None;
  }

  let p = theme.palette;

  let entries = s.entries();

  let choice = s
    .choice
    .get(&s.query.text)
    .min(entries.len().saturating_sub(1));

  let start = choice.saturating_sub(VISIBLE - 1);

  let field = text_input(&s.query, typography::BODY)
    .key("palette-input")
    .label("Search")
    .placeholder(
      if s.page.is_some() {
        "Search..."
      } else {
        "Search commands, projects, and threads..."
      },
      p.ink_tertiary,
    )
    .color(p.ink)
    .w_full()
    .on_edit(|s: &mut State| &mut s.query);

  let mut list = col().w_full().px(space::SPACE_2).pb(space::SPACE_2);

  let mut previous = None;

  for (index, entry) in entries.iter().enumerate().skip(start).take(VISIBLE) {
    let heading = group(s, *entry);

    if previous != Some(heading) {
      list = list.child(
        el()
          .key(format!("palette-group-{heading}"))
          .w_full()
          .h(28.0)
          .px(space::SPACE_2)
          .center_y()
          .child(text(heading).font(typography::LABEL).color(p.ink_secondary)),
      );
      previous = Some(heading);
    }

    list = list.child(item(s, theme, *entry, index, index == choice));
  }

  let query = s.query.text.trim();

  let missing =
    (entries.is_empty() || entries == [Entry::Create]) && !query.is_empty();

  let empty = missing.then(|| {
    el().w_full().h(36.0).px(space::SPACE_4).center_y().child(
      text(format!("Nothing called \"{query}\"."))
        .font(typography::UI)
        .color(p.ink_secondary),
    )
  });

  let card = col()
    .key("palette")
    .w(WIDTH)
    .max_h((height - 140.0).max(200.0))
    .radius(radius::XL)
    .clip_x()
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .pin(
      Some(((width - WIDTH) / 2.0).max(0.0)),
      Some(100.0),
      None,
      None,
    )
    .child(
      row()
        .w_full()
        .h(50.0)
        .px(space::SPACE_4)
        .gap(space::SPACE_2_5)
        .center_y()
        .child(match s.page {
          Some(_) => el()
            .key("palette-back")
            .size(16.0, 16.0)
            .center()
            .label("Back")
            .child(icon(&glyph::ARROW_LEFT, 16.0).color(p.ink_secondary))
            .on_press(|s: &mut State, tx: &mut Tx| s.open_palette(None, tx)),
          None => icon(&glyph::SEARCH, 16.0).color(p.ink_tertiary),
        })
        .child(el().grow(1.0).shrink().min_w(0.0).child(field)),
    )
    .children(empty)
    .child(list)
    .child(hairline(p.line))
    .child(footer(s, theme));

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .child(
        el()
          .key("palette-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.close_palette()),
      )
      .child(card),
  )
}
