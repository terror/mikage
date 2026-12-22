use super::*;

const HEADER: f32 = 48.0;

const MIN_WIDTH: f32 = 224.0;

const NAVIGATION: f32 = 36.0;

fn fit([width, height]: [f32; 2], bounds: [f32; 2]) -> [f32; 2] {
  let scale = (bounds[0] / width).min(bounds[1] / height).min(1.0);

  [width * scale, height * scale]
}

pub(crate) fn key(s: &mut State, event: &KeyEvent) -> bool {
  match event.key {
    Key::Escape => s.close_viewer(),
    Key::Left => s.step_viewer(false),
    Key::Right => s.step_viewer(true),
    _ => return false,
  }

  true
}

fn navigation(
  theme: &Theme,
  key: &str,
  glyph: &'static Icon,
  help: &str,
  forward: bool,
) -> El {
  icon_button::icon_button(theme, key, glyph, NAVIGATION, help)
    .radius(radius::FULL)
    .fill(theme.palette.surface_float)
    .elevate(&shadow::pop(theme.dark))
    .on_press(move |s: &mut State| s.step_viewer(forward))
}

pub(crate) fn viewer(
  s: &State,
  theme: &Theme,
  width: f32,
  height: f32,
) -> Option<El> {
  let Some(Modal::Viewer(viewer)) = &s.modal else {
    return None;
  };

  let p = theme.palette;

  let attachment = viewer.image();

  let several = viewer.images.len() > 1;

  let bounds = [
    (width * 0.92 - 96.0).max(MIN_WIDTH),
    (height * 0.86).min(height - 160.0).max(0.0),
  ];

  let full = s.thumbnails.full(attachment);

  let failed = full.as_ref().is_some_and(|image| image.error().is_some());

  let image = full
    .filter(Image::is_ready)
    .or_else(|| s.thumbnails.get(attachment));

  let content = if failed {
    el().w_full().px(space::SPACE_6).py(space::SPACE_12).child(
      text("Image unavailable. The file may have been moved or deleted.")
        .font(typography::UI)
        .color(p.ink_secondary)
        .wrap()
        .w_full(),
    )
  } else {
    let [width, height] = image
      .as_ref()
      .and_then(Image::intrinsic_size)
      .map_or([MIN_WIDTH; 2], |size| fit(size, bounds));

    let picture = el()
      .key("viewer-image")
      .size(width, height)
      .label(attachment.name().to_owned());

    match &image {
      Some(image) => picture.pixels_fit(image.pixels(), SurfaceFit::Fit),
      None => picture,
    }
  };

  let name = if several {
    format!(
      "{} ({}/{})",
      attachment.name(),
      viewer.index + 1,
      viewer.images.len(),
    )
  } else {
    attachment.name().to_owned()
  };

  let header = row()
    .w_full()
    .h(HEADER)
    .pl(space::SPACE_4)
    .pr(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      text(name)
        .font(typography::UI)
        .color(p.ink)
        .truncate_middle()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(
      icon_button::icon_button(
        theme,
        "viewer-close",
        &glyph::CROSS,
        28.0,
        "Close",
      )
      .radius(radius::MD)
      .on_press(State::close_viewer),
    );

  let card = el()
    .key("viewer-dialog")
    .min_w(MIN_WIDTH)
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .child(
      col()
        .w_full()
        .items_center()
        .clip_rounded(radius::XL)
        .child(header)
        .child(hairline(p.line))
        .child(content),
    );

  let top = (height - NAVIGATION) / 2.0;

  let edge = space::SPACE_4;

  let buttons = several.then(|| {
    [
      navigation(
        theme,
        "viewer-previous",
        &glyph::CHEVRON_LEFT,
        "Previous image",
        false,
      )
      .pin(Some(edge), Some(top), None, None),
      navigation(theme, "viewer-next", &glyph::CHEVRON, "Next image", true)
        .pin(None, Some(top), Some(edge), None),
    ]
  });

  Some(
    el()
      .modal_trap()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("viewer-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(State::close_viewer),
      )
      .child(card)
      .children(buttons.into_iter().flatten()),
  )
}
