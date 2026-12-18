pub(crate) const XS: f32 = 4.0;

pub(crate) const SM: f32 = 6.0;

pub(crate) const MD: f32 = 8.0;

pub(crate) const LG: f32 = 12.0;

pub(crate) const XL: f32 = 16.0;

pub(crate) const XXL: f32 = 20.0;

pub(crate) const FULL: f32 = 999.0;

#[cfg(test)]
pub(crate) const ALL: &[(&str, f32)] = &[
  ("radius-xs", XS),
  ("radius-sm", SM),
  ("radius-md", MD),
  ("radius-lg", LG),
  ("radius-xl", XL),
  ("radius-2xl", XXL),
  ("radius-full", FULL),
];
