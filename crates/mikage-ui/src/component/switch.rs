use super::*;

const HEIGHT: f32 = 18.0;

const KNOB: f32 = 14.0;

const WIDTH: f32 = 32.0;

pub(crate) fn switch(theme: &Theme, key: String, on: bool, label: &str) -> El {
  let p = theme.palette;

  let knob = el().size(KNOB, KNOB).radius(radius::FULL).fill(if on {
    p.on_primary
  } else {
    p.ink_secondary
  });

  let track = row()
    .key(key)
    .size(WIDTH, HEIGHT)
    .px((HEIGHT - KNOB) / 2.0)
    .center_y()
    .radius(radius::FULL)
    .fill(if on { p.primary } else { p.fill_selected })
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(label.to_owned())
    .help(label.to_owned());

  if on {
    track.justify_end().child(knob)
  } else {
    track.child(knob)
  }
}
