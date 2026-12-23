use super::*;

const CONTROLS: f32 = 44.0;

const HEADER: f32 = 48.0;

const MIN_WIDTH: f32 = 224.0;

const NAVIGATION: f32 = 36.0;

const STAGE: [f32; 2] = [320.0, 180.0];

fn fit([width, height]: [f32; 2], bounds: [f32; 2]) -> [f32; 2] {
  let scale = (bounds[0] / width).min(bounds[1] / height).min(1.0);

  [width * scale, height * scale]
}

pub(crate) fn key(s: &mut State, event: &KeyEvent) -> bool {
  match &event.key {
    Key::Escape => s.close_viewer(),
    Key::Left => s.step_viewer(false),
    Key::Right => s.step_viewer(true),
    Key::Text(text) if text == " " => toggle(s),
    _ => return false,
  }

  true
}

fn mute(s: &mut State) {
  if let Some(player) = player(s) {
    player.set_muted(!player.muted());
  }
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
    .elevate(&shadow::pop(theme.palette))
    .on_press(move |s: &mut State| s.step_viewer(forward))
}

fn picture(
  s: &State,
  theme: &Theme,
  attachment: &Attachment,
  bounds: [f32; 2],
) -> El {
  let full = s.thumbnails.full(attachment);

  let failed = full.as_ref().is_some_and(|image| image.error().is_some());

  if failed {
    return unavailable(
      theme,
      "Image unavailable. The file may have been moved or deleted.",
    );
  }

  let image = full
    .filter(Image::is_ready)
    .or_else(|| s.thumbnails.get(attachment));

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
}

fn player(s: &State) -> Option<&Player> {
  match &s.modal {
    Some(Modal::Viewer(viewer)) => viewer.player.as_ref(),
    _ => None,
  }
}

fn seek(s: &mut State, seconds: f32, done: bool) {
  let Some(player) = player(s) else {
    return;
  };

  if done {
    player.seek(seconds.into());
  } else {
    player.seek_fast(seconds.into());
  }
}

fn toggle(s: &mut State) {
  if let Some(Modal::Viewer(viewer)) = &s.modal {
    viewer.toggle();
  }
}

fn unavailable(theme: &Theme, message: &'static str) -> El {
  el().w_full().px(space::SPACE_6).py(space::SPACE_12).child(
    text(message)
      .font(typography::UI)
      .color(theme.palette.ink_secondary)
      .wrap()
      .w_full(),
  )
}

fn video(
  s: &State,
  theme: &Theme,
  attachment: &Attachment,
  player: &Player,
  bounds: [f32; 2],
) -> El {
  let p = theme.palette;

  if matches!(player.state(), PlayerState::Failed(_)) {
    return unavailable(
      theme,
      "Video unavailable. The file may have been moved or deleted, or its \
       format cannot be played.",
    );
  }

  #[expect(clippy::cast_precision_loss)]
  let size = player
    .natural_size()
    .map(|(width, height)| [width as f32, height as f32])
    .or_else(|| s.thumbnails.get(attachment)?.intrinsic_size())
    .unwrap_or(STAGE);

  let [width, height] = fit(size, [bounds[0], bounds[1] - CONTROLS]);

  let playing = player.is_playing();

  let muted = player.muted();

  let duration = player.duration().unwrap_or_default();

  let time = player.time().clamp(0.0, duration);

  #[expect(clippy::cast_possible_truncation)]
  let [position, length] = [time as f32, duration as f32];

  let (glyph, help) = if playing {
    (&glyph::PAUSE, "Pause")
  } else {
    (&glyph::PLAY, "Play")
  };

  let (volume, sound) = if muted {
    (&glyph::VOLUME_OFF, "Unmute")
  } else {
    (&glyph::VOLUME, "Mute")
  };

  let reading =
    format!("{} / {}", clock::timecode(time), clock::timecode(duration));

  let controls = row()
    .key("viewer-controls")
    .w_full()
    .h(CONTROLS)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      icon_button::tinted(
        theme,
        "viewer-play",
        (glyph, 16.0, p.ink),
        28.0,
        help,
      )
      .on_press(toggle),
    )
    .child(
      text(reading.clone())
        .key("viewer-time")
        .font(typography::UI.features("'tnum' 1"))
        .color(p.ink_secondary),
    )
    .child(
      Slider::new("viewer-scrubber", position)
        .range(0.0..=length.max(f32::EPSILON))
        .label("Playback position")
        .hide_label()
        .value_text(reading)
        .control_size(ControlSize::Mini)
        .fill()
        .on_change(seek)
        .build(theme.kit),
    )
    .children(player.has_sound().is_none_or(|sound| sound).then(|| {
      icon_button::tinted(
        theme,
        "viewer-mute",
        (volume, 16.0, p.ink_secondary),
        28.0,
        sound,
      )
      .on_press(mute)
    }));

  col()
    .w_full()
    .min_w(STAGE[0])
    .items_center()
    .child(
      el()
        .key("viewer-video")
        .size(width, height)
        .fill(Color::BLACK)
        .label(attachment.name().to_owned())
        .cursor(Cursor::Pointer)
        .video(player, SurfaceFit::Fit)
        .on_press(toggle),
    )
    .child(hairline(p.line))
    .child(controls)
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

  let attachment = viewer.item();

  let several = viewer.items.len() > 1;

  let bounds = [
    (width * 0.92 - 96.0).max(MIN_WIDTH),
    (height * 0.86).min(height - 160.0).max(0.0),
  ];

  let content = match &viewer.player {
    Some(player) => video(s, theme, attachment, player, bounds),
    None => picture(s, theme, attachment, bounds),
  };

  let name = if several {
    format!(
      "{} ({}/{})",
      attachment.name(),
      viewer.index + 1,
      viewer.items.len(),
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
      .on_press(State::close_viewer),
    );

  let card = el()
    .key("viewer-dialog")
    .min_w(MIN_WIDTH)
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.palette))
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
        "Previous",
        false,
      )
      .pin(Some(edge), Some(top), None, None),
      navigation(theme, "viewer-next", &glyph::CHEVRON, "Next", true).pin(
        None,
        Some(top),
        Some(edge),
        None,
      ),
    ]
  });

  Some(
    modal::modal(theme, "viewer", State::close_viewer, card)
      .center()
      .children(buttons.into_iter().flatten()),
  )
}
