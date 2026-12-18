use super::*;

const VISIBLE: usize = 8;

const WIDTH: f32 = 600.0;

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

  let choice = s.choice.min(entries.len().saturating_sub(1));

  let start = choice.saturating_sub(VISIBLE - 1);

  let field = text_input(&s.query, typography::BODY)
    .key("palette-input")
    .label("Search")
    .placeholder("Search threads, projects and actions", p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .on_edit(|s: &mut State| {
      s.choice = 0;
      &mut s.query
    });

  let rows = entries
    .iter()
    .enumerate()
    .skip(start)
    .take(VISIBLE)
    .map(|(index, entry)| item(s, theme, *entry, index, index == choice));

  let query = s.query.text.trim();

  let empty = (entries.is_empty() && !query.is_empty()).then(|| {
    el().w_full().h(36.0).px(space::SPACE_2).center_y().child(
      text(format!("Nothing called \"{query}\"."))
        .font(typography::UI)
        .color(p.ink_secondary),
    )
  });

  let missing = (entries == [Entry::Create]).then(|| {
    el().w_full().h(36.0).px(space::SPACE_2).center_y().child(
      text(format!("Nothing called \"{query}\"."))
        .font(typography::UI)
        .color(p.ink_secondary),
    )
  });

  let card = col()
    .key("palette")
    .w(WIDTH)
    .radius(radius::XL)
    .fill(p.surface_raised)
    .elevate(&shadow::overlay(theme.dark))
    .pin(
      Some(((width - WIDTH) / 2.0).max(0.0)),
      Some(height * 0.18),
      None,
      None,
    )
    .child(
      el()
        .w_full()
        .h(48.0)
        .px(space::SPACE_4)
        .center_y()
        .child(field),
    )
    .child(hairline(p.line))
    .child(
      col()
        .w_full()
        .padding(space::SPACE_1)
        .children(missing)
        .children(rows)
        .children(empty),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .child(
        el()
          .key("palette-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.palette = Visibility::Hidden),
      )
      .child(card),
  )
}

fn item(
  s: &State,
  theme: &Theme,
  entry: Entry,
  index: usize,
  chosen: bool,
) -> El {
  let p = theme.palette;

  let (leading, title, caption, keys) = match entry {
    Entry::Action(action) => (
      icon(&glyph::CHEVRON, 12.0).color(p.ink_tertiary),
      action.name().to_owned(),
      None,
      action.keys().iter().map(|key| (*key).to_owned()).collect(),
    ),
    Entry::Create => (
      icon(&glyph::PLUS, 12.0).color(p.ink_tertiary),
      format!("New thread \"{}\"", s.query.text.trim()),
      None,
      vec!["↩".to_owned()],
    ),
    Entry::Project(project) => (
      icon(&glyph::FOLDER, 12.0).color(p.ink_tertiary),
      s.model.projects()[&project].name.clone(),
      Some("Project".to_owned()),
      Vec::new(),
    ),
    Entry::Thread(thread, status) => {
      let position = (0..9).find(|n| s.numbered(*n) == Some(thread));

      let thread = &s.model.threads()[&thread];

      (
        status_glyph::status_glyph(theme, status),
        thread.title.clone(),
        s.model
          .projects()
          .get(&thread.project)
          .map(|project| project.name.clone()),
        position
          .map_or_else(Vec::new, |n| vec!["⌘".to_owned(), (n + 1).to_string()]),
      )
    }
  };

  let keys = keys.iter().map(String::as_str).collect::<Vec<&str>>();

  row()
    .key(format!("palette-{index}"))
    .w_full()
    .h(36.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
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
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(el().size(16.0, 16.0).center().child(leading))
    .child(
      text(title)
        .font(typography::UI)
        .color(p.ink)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    )
    .children(caption.map(|caption| {
      text(caption)
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .truncate_fade()
    }))
    .child(el().grow(1.0))
    .children((!keys.is_empty()).then(|| keycap::keycap(theme, &keys)))
    .on_press(move |s: &mut State, tx: &mut Tx| s.choose(entry, tx))
}
