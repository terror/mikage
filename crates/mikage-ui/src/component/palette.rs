use super::*;

const FIELD: f32 = 50.0;

const FOOTER: f32 = 40.0;

const HEADING: f32 = 28.0;

const MAX_HEIGHT: f32 = 420.0;

const VISIBLE: usize = 9;

const WIDTH: f32 = 576.0;

fn footer(theme: &Theme, page: Option<Page>) -> El {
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
    .h(FOOTER)
    .px(space::SPACE_4)
    .gap(space::SPACE_3)
    .center_y()
    .child(hint(&["↑", "↓"], "Navigate"))
    .child(hint(&["Enter"], "Select"))
    .children(page.map(|_| hint(&["Backspace"], "Back")))
    .child(hint(
      &["Esc"],
      if page.is_some() { "Back" } else { "Close" },
    ))
}

fn group(page: Option<Page>, entry: &Entry) -> &'static str {
  if let Entry::Theme(_, Some(tone)) = entry {
    return match tone {
      Tone::Dark => "For dark mode",
      Tone::Light => "For light mode",
    };
  }

  if let Some(page) = page {
    return page.name();
  }

  match entry {
    Entry::Action(_)
    | Entry::Appearance(_)
    | Entry::Create
    | Entry::CustomSnooze
    | Entry::Snooze(_)
    | Entry::Source(_)
    | Entry::Theme(..) => "Actions",
    Entry::File(_) => "Files",
    Entry::Message(_) => "In messages",
    Entry::Project(_) | Entry::Scope(_) | Entry::Scratch => "Projects",
    Entry::Setting(_) => "Settings",
    Entry::Thread(..) => "Threads",
  }
}

fn row_height(page: Option<Page>, entry: &Entry) -> f32 {
  match entry {
    Entry::Project(_) if page == Some(Page::Projects) => 46.0,
    Entry::Message(_) | Entry::Source(_) | Entry::Thread(..) => 46.0,
    Entry::Action(_)
    | Entry::Appearance(_)
    | Entry::Create
    | Entry::CustomSnooze
    | Entry::File(_)
    | Entry::Project(_)
    | Entry::Scope(_)
    | Entry::Scratch
    | Entry::Setting(_)
    | Entry::Snooze(_)
    | Entry::Theme(..) => 32.0,
  }
}

fn item(
  s: &State,
  theme: &Theme,
  palette: &CommandPalette,
  entry: &Entry,
  index: usize,
  chosen: bool,
) -> El {
  let p = theme.palette;

  let blocked = if let Entry::Action(action) = entry {
    action.blocked(s)
  } else {
    None
  };

  let (glyph, ink) = if blocked.is_some() {
    (p.ink_disabled, p.ink_disabled)
  } else {
    (p.ink_secondary, p.ink)
  };

  let (leading, title, inline, detail, trailing, keys) = match *entry {
    Entry::Action(action) => (
      Some(icon(action.spec().glyph, 16.0).color(glyph)),
      action.name(s),
      blocked.map(Into::into).or_else(|| action.detail(s)),
      None,
      None,
      s.keymap.keys(action),
    ),
    Entry::Appearance(appearance) => (
      Some(icon(appearance.glyph(), 16.0).color(p.ink_secondary)),
      appearance.name().to_owned(),
      None,
      None,
      (s.preferences.appearance == appearance).then(|| {
        text("Current")
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
      }),
      Vec::new(),
    ),
    Entry::Create => (
      Some(icon(&glyph::COMPOSE, 16.0).color(p.ink_secondary)),
      format!("New thread \"{}\"", palette.query.text.trim()),
      None,
      None,
      None,
      vec!["Enter".to_owned()],
    ),
    Entry::CustomSnooze => (
      Some(icon(&glyph::CLOCK, 16.0).color(p.ink_secondary)),
      "Custom…".to_owned(),
      None,
      None,
      None,
      Vec::new(),
    ),
    Entry::File(ref path) => {
      let path = Utf8Path::new(path);

      (
        Some(icon(&glyph::FILE, 16.0).color(p.ink_secondary)),
        path.file_name().unwrap_or(path.as_str()).to_owned(),
        path
          .parent()
          .filter(|parent| !parent.as_str().is_empty())
          .map(ToString::to_string),
        None,
        None,
        Vec::new(),
      )
    }
    Entry::Message(Mention {
      at,
      author,
      ref snippet,
      thread,
      ..
    }) => {
      let label = format!("{}: ", author.name());

      let spans = snippet
        .matches
        .iter()
        .map(|range| {
          Span::new(label.len() + range.start, label.len() + range.end)
            .weight(600.0)
        })
        .collect::<Vec<Span>>();

      (
        None,
        line::flatten(&s.model.threads()[&thread].title),
        None,
        Some(
          rich(format!("{label}{}", snippet.text), spans)
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .truncate_fade()
            .shrink()
            .min_w(0.0),
        ),
        Some(
          text(Elapsed::between(at, s.clock.now()).ago())
            .font(typography::CAPTION)
            .color(p.ink_tertiary),
        ),
        Vec::new(),
      )
    }
    Entry::Project(id) if palette.page == Some(Page::Projects) => {
      let project = &s.model.projects()[&id];

      let root = project.root.to_string();

      let detail = if s.project() == Some(id) {
        format!("Current · {root}")
      } else {
        root
      };

      (
        Some(sidebar::badge(theme, Some(project))),
        project.name.clone(),
        None,
        Some(
          text(detail)
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .truncate_fade()
            .shrink()
            .min_w(0.0),
        ),
        None,
        Vec::new(),
      )
    }
    Entry::Project(project) => (
      Some(icon(&glyph::FOLDER, 16.0).color(p.ink_secondary)),
      s.model.projects()[&project].name.clone(),
      None,
      None,
      None,
      Vec::new(),
    ),
    Entry::Scratch => (
      Some(sidebar::badge(theme, None)),
      mikage_protocol::Project::SCRATCH.to_owned(),
      None,
      None,
      None,
      s.keymap.keys(Action::NewScratchThread),
    ),
    Entry::Scope(project) => (
      Some(project.map_or_else(
        || icon(&glyph::FILTER, 16.0).color(p.ink_secondary),
        |project| sidebar::badge(theme, s.model.projects().get(&project)),
      )),
      project.map_or_else(
        || "All projects".to_owned(),
        |project| s.model.projects()[&project].name.clone(),
      ),
      None,
      None,
      (s.scoped() == project).then(|| {
        text("Current")
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
      }),
      Vec::new(),
    ),
    Entry::Setting(pane) => (
      Some(icon(&glyph::SETTINGS, 16.0).color(p.ink_secondary)),
      pane.setting().to_owned(),
      Some(pane.name().to_owned()),
      None,
      None,
      Vec::new(),
    ),
    Entry::Snooze(until) => {
      let choice = SnoozeChoice::local(s.clock.now())
        .into_iter()
        .find(|choice| choice.until == until);

      let (label, when) = choice.map_or_else(
        || (String::new(), String::new()),
        |choice| (choice.label, choice.when),
      );

      (
        Some(icon(&glyph::CLOCK, 16.0).color(p.ink_secondary)),
        label,
        None,
        None,
        Some(text(when).font(typography::CAPTION).color(p.ink_tertiary)),
        Vec::new(),
      )
    }
    Entry::Source(source) => (
      Some(icon(source.glyph(), 16.0).color(p.ink_secondary)),
      source.name().to_owned(),
      None,
      Some(
        text(source.detail())
          .font(typography::CAPTION)
          .color(p.ink_secondary)
          .truncate_fade()
          .shrink()
          .min_w(0.0),
      ),
      None,
      Vec::new(),
    ),
    Entry::Theme(ref id, tone) => {
      let skin = s.gallery.skin(id);

      let shown = tone.unwrap_or(p.tone);

      let current = (s.theme(shown).id == *id).then(|| {
        text("Current")
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
      });

      (
        None,
        skin.map_or_else(String::new, |skin| skin.name.clone()),
        None,
        None,
        Some(
          row()
            .gap(space::SPACE_2_5)
            .center_y()
            .children(current)
            .children(
              skin
                .and_then(|skin| skin.sample(shown))
                .map(|look| themes::swatches(theme, look)),
            ),
        ),
        Vec::new(),
      )
    }
    Entry::Thread(id, status) => {
      let position = (0..9).find(|n| s.numbered(*n) == Some(id));

      let thread = &s.model.threads()[&id];

      let project = s.model.projects().get(&thread.project);

      let name = s.project_name(thread.project);

      let word = match status {
        Status::Idle if thread.harness.is_none() => "New",
        status => status.word(),
      };

      let current = s.thread() == Some(id);

      let detail = row()
        .gap(space::SPACE_1_5)
        .center_y()
        .child(sidebar::badge(theme, project))
        .child(
          text(
            [name, word]
              .into_iter()
              .chain(current.then_some("Current thread"))
              .filter(|part| !part.is_empty())
              .collect::<Vec<&str>>()
              .join(" · "),
          )
          .font(typography::CAPTION)
          .color(p.ink_secondary)
          .truncate_fade()
          .shrink()
          .min_w(0.0),
        );

      (
        None,
        line::flatten(&thread.title),
        None,
        Some(detail),
        Some(
          text(Elapsed::between(s.active_at(id), s.clock.now()).ago())
            .font(typography::CAPTION)
            .color(p.ink_tertiary),
        ),
        position
          .map_or_else(Vec::new, |n| vec!["⌘".to_owned(), (n + 1).to_string()]),
      )
    }
  };

  let keys = keys.iter().map(String::as_str).collect::<Vec<&str>>();

  let chevron = match *entry {
    Entry::Action(Action::Page(_)) => {
      Some(icon(&glyph::CHEVRON, 14.0).color(p.ink_tertiary))
    }
    Entry::Action(_)
    | Entry::Appearance(_)
    | Entry::Create
    | Entry::CustomSnooze
    | Entry::File(_)
    | Entry::Message(_)
    | Entry::Project(_)
    | Entry::Scope(_)
    | Entry::Scratch
    | Entry::Setting(_)
    | Entry::Snooze(_)
    | Entry::Source(_)
    | Entry::Theme(..)
    | Entry::Thread(..) => None,
  };

  let entry = entry.clone();

  let item = selectable::selectable(
    row()
      .key(format!("palette-{index}"))
      .w_full()
      .h(row_height(palette.page, &entry))
      .px(space::SPACE_2)
      .gap(space::SPACE_2_5)
      .center_y()
      .radius(radius::MD),
    p,
    chosen,
  )
  .children(
    leading.map(|leading| el().size(16.0, 16.0).center().child(leading)),
  )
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
              .color(ink)
              .truncate_fade()
              .shrink()
              .min_w(0.0),
          )
          .children(inline.map(|inline| {
            text(inline)
              .font(typography::CAPTION)
              .color(p.ink_tertiary)
              .truncate_fade()
              .flex_basis(0.0)
              .grow(1.0)
              .min_w(0.0)
          })),
      )
      .children(detail),
  )
  .children(trailing)
  .children((!keys.is_empty()).then(|| keycap::keycap(theme, &keys)))
  .children(chevron);

  if blocked.is_some() {
    return item.disabled(true);
  }

  item.on_press(move |s: &mut State, tx: &mut Tx| s.choose(entry.clone(), tx))
}

pub(crate) fn palette(
  s: &State,
  theme: &Theme,
  width: f32,
  height: f32,
) -> Option<El> {
  let palette = s.overlays.palette.as_ref()?;

  let p = theme.palette;

  let entries = s.entries();

  let choice = palette.choice.at(&palette.query.text, entries.len());

  let top = (height * 0.25)
    .min(height * 0.9 - MAX_HEIGHT)
    .max(height * 0.1)
    .max(header::HEIGHT + space::SPACE_2);

  let max_h = MAX_HEIGHT.min(height * 0.9 - top).max(200.0);

  let query = palette.query.text.trim();

  let missing =
    (entries.is_empty() || entries == [Entry::Create]) && !query.is_empty();

  let note = if palette.page == Some(Page::Files) {
    entries.is_empty().then(|| {
      match s.scope().and_then(|scope| s.files.get(&scope)) {
        Some(Listing::Failed) => "Could not list files.".into(),
        Some(Listing::Loading) | None => "Searching workspace files...".into(),
        Some(Listing::Ready(_)) if query.is_empty() => "No files found.".into(),
        Some(Listing::Ready(_)) => "No matching files.".into(),
      }
    })
  } else {
    missing.then(|| format!("Nothing called \"{query}\"."))
  };

  let room = max_h
    - FIELD
    - FOOTER
    - 1.0
    - space::SPACE_2
    - if note.is_some() { 36.0 } else { 0.0 };

  let fits = |start: usize| {
    let mut used = 0.0;
    let mut previous = None;
    let mut count = 0;

    for entry in entries.iter().skip(start).take(VISIBLE) {
      let heading = group(palette.page, entry);

      let need = row_height(palette.page, entry)
        + if previous == Some(heading) {
          0.0
        } else {
          HEADING
        };

      if count > 0 && used + need > room {
        break;
      }

      used += need;
      previous = Some(heading);
      count += 1;
    }

    count
  };

  let mut start = choice.saturating_sub(VISIBLE - 1);

  while start < choice && start + fits(start) <= choice {
    start += 1;
  }

  let count = fits(start);

  let field = text_input(&palette.query, typography::BODY)
    .key("palette-input")
    .label("Search")
    .placeholder(
      match palette.page {
        Some(Page::Files) => "Search files...",
        Some(_) => "Search...",
        None => "Search commands, projects, and threads...",
      },
      p.ink_tertiary,
    )
    .color(p.ink)
    .w_full()
    .on_edit_opt(|s: &mut State| {
      s.overlays
        .palette
        .as_mut()
        .map(|palette| &mut palette.query)
    })
    .on_input_change_handler(TxHandler::new(|s: &mut State, _| {
      s.search_messages();
    }));

  let mut list = col().w_full().px(space::SPACE_2).pb(space::SPACE_2);

  let mut previous = None;

  for (index, entry) in entries.iter().enumerate().skip(start).take(count) {
    let heading = group(palette.page, entry);

    if previous != Some(heading) {
      list = list.child(
        el()
          .key(format!("palette-group-{heading}"))
          .w_full()
          .h(HEADING)
          .px(space::SPACE_2)
          .center_y()
          .child(text(heading).font(typography::LABEL).color(p.ink_secondary)),
      );
      previous = Some(heading);
    }

    list = list.child(item(s, theme, palette, entry, index, index == choice));
  }

  let empty = note.map(|note: String| {
    el()
      .key("palette-note")
      .w_full()
      .h(36.0)
      .px(space::SPACE_4)
      .center_y()
      .child(text(note).font(typography::UI).color(p.ink_secondary))
  });

  let card_width = WIDTH.min(width - space::SPACE_3 * 2.0);

  let card = col()
    .key("palette")
    .role("dialog")
    .cursor(Cursor::Default)
    .on_press(|_: &mut State| {})
    .w(card_width)
    .max_h(max_h)
    .radius(radius::XL)
    .clip_x()
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.palette))
    .pin(
      Some(((width - card_width) / 2.0).max(0.0)),
      Some(top),
      None,
      None,
    )
    .child(
      row()
        .w_full()
        .h(FIELD)
        .px(space::SPACE_4)
        .gap(space::SPACE_2_5)
        .center_y()
        .child(match palette.page {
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
    .child(footer(theme, palette.page));

  Some(modal::modal(theme, "palette", State::close_top, card))
}
