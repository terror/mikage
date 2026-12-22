use super::*;

pub(crate) const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(22.75);

pub(crate) const CAPTION: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);

pub(crate) const DISPLAY: TextStyle =
  TextStyle::new(28.0, 500.0).lh(34.0).tracking(-0.5);

pub(crate) const HEADING: TextStyle = TextStyle::new(14.0, 600.0).lh(22.0);

pub(crate) const LABEL: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);

pub(crate) const MICRO: TextStyle =
  TextStyle::new(11.0, 500.0).lh(14.0).tracking(0.1);

pub(crate) const MONO: TextStyle = TextStyle::new(12.5, 400.0)
  .lh(20.0)
  .family(Family::SystemMono);

pub(crate) const MONO_SM: TextStyle = TextStyle::new(11.5, 400.0)
  .lh(16.0)
  .family(Family::SystemMono)
  .features("'tnum' 1");

pub(crate) const ROW: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

pub(crate) const ROW_STRONG: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

pub(crate) const TITLE: TextStyle =
  TextStyle::new(15.0, 600.0).lh(22.0).tracking(-0.1);

pub(crate) const UI: TextStyle = TextStyle::new(13.0, 400.0).lh(16.0);

pub(crate) const UI_STRONG: TextStyle = TextStyle::new(13.0, 500.0).lh(16.0);

#[cfg(test)]
pub(crate) const ALL: &[(&str, TextStyle)] = &[
  ("display", DISPLAY),
  ("title", TITLE),
  ("heading", HEADING),
  ("body", BODY),
  ("row", ROW),
  ("row-strong", ROW_STRONG),
  ("ui", UI),
  ("ui-strong", UI_STRONG),
  ("label", LABEL),
  ("caption", CAPTION),
  ("micro", MICRO),
  ("mono", MONO),
  ("mono-sm", MONO_SM),
];
