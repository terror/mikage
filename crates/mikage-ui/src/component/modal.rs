use super::*;

const INSET: f32 = 40.0;

const MAX_WIDTH: f32 = 1280.0;

pub(crate) fn body(narrow: bool, padding: f32, content: El) -> El {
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
    .py(padding)
    .items_center()
    .child(content)
    .scroll(ScrollSpec::default())
}

pub(crate) fn header(
  theme: &Theme,
  key: &str,
  title: &'static str,
  children: impl IntoIterator<Item = El>,
) -> El {
  let p = theme.palette;

  row()
    .key(format!("{key}-header"))
    .w_full()
    .h(48.0)
    .pl(space::SPACE_5)
    .pr(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      text(title)
        .font(typography::ROW_STRONG)
        .color(p.ink_secondary),
    )
    .child(text("/").font(typography::ROW_STRONG).color(p.ink_tertiary))
    .children(children)
    .child(
      icon_button::icon_button(
        theme,
        format!("{key}-close"),
        &glyph::CROSS,
        28.0,
        "Close",
      )
      .on_press(State::close_modal),
    )
}

pub(crate) fn modal(
  theme: &Theme,
  key: &str,
  close: fn(&mut State),
  card: El,
) -> El {
  el()
    .modal_trap()
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .child(
      el()
        .key(format!("{key}-scrim"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(theme.palette.scrim)
        .cursor(Cursor::Default)
        .on_press(close),
    )
    .child(card)
}

pub(crate) fn page(
  theme: &Theme,
  key: &str,
  [width, height]: [f32; 2],
  band: f32,
  content: El,
) -> El {
  let (inset, top, corner) = if width < sidebar::NARROW {
    (0.0, band, 0.0)
  } else {
    (INSET, INSET, radius::XL)
  };

  let card = (width - inset * 2.0).clamp(0.0, MAX_WIDTH);

  modal(
    theme,
    key,
    State::close_modal,
    el()
      .key(format!("{key}-dialog"))
      .role("dialog")
      .cursor(Cursor::Default)
      .on_press(|_: &mut State| {})
      .w(card)
      .h((height - top - inset).max(0.0))
      .radius(corner)
      .fill(theme.palette.bg_page)
      .elevate(&shadow::overlay(theme.palette))
      .pin(Some((width - card) / 2.0), Some(top), None, None)
      .child(content.w_full().h_full().clip_rounded(corner)),
  )
}

pub(crate) fn shown(
  s: &State,
  theme: &Theme,
  window: [f32; 2],
  band: f32,
  now: i64,
) -> Option<El> {
  Some(match s.modal.as_ref()? {
    Modal::Settings(pane) => {
      settings::settings(s, theme, *pane, window, band, now)
    }
    Modal::Usage(view) => usage::usage(s, theme, view, window, band),
    Modal::Viewer(viewer) => viewer::viewer(s, theme, viewer, window),
  })
}
