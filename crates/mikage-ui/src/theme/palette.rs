use super::*;

#[derive(Debug)]
pub(crate) struct Palette {
  pub(crate) bg_page: Color,
  pub(crate) bg_sidebar: Color,
  pub(crate) blush: Color,
  pub(crate) blush_wash: Color,
  pub(crate) danger: Color,
  pub(crate) danger_wash: Color,
  pub(crate) diff_add: Color,
  pub(crate) diff_add_wash: Color,
  pub(crate) diff_del: Color,
  pub(crate) diff_del_wash: Color,
  pub(crate) fill_hover: Color,
  pub(crate) fill_press: Color,
  pub(crate) fill_selected: Color,
  pub(crate) find_current: Color,
  pub(crate) find_match: Color,
  pub(crate) focus: Color,
  pub(crate) ink: Color,
  pub(crate) ink_disabled: Color,
  pub(crate) ink_secondary: Color,
  pub(crate) ink_strong: Color,
  pub(crate) ink_tertiary: Color,
  pub(crate) keycap: Color,
  pub(crate) line: Color,
  pub(crate) line_strong: Color,
  pub(crate) link: Color,
  pub(crate) logo_cheek: Color,
  pub(crate) on_primary: Color,
  pub(crate) primary: Color,
  pub(crate) primary_hover: Color,
  pub(crate) primary_press: Color,
  pub(crate) scrim: Color,
  pub(crate) selection: Color,
  pub(crate) signal_connected: Color,
  pub(crate) signal_connecting: Color,
  pub(crate) surface_float: Color,
  pub(crate) surface_raised: Color,
  pub(crate) surface_recessed: Color,
  pub(crate) surface_soft: Color,
}

impl Palette {
  pub(crate) fn get(dark: bool) -> &'static Self {
    static DARK: OnceLock<Palette> = OnceLock::new();
    static LIGHT: OnceLock<Palette> = OnceLock::new();

    (if dark { &DARK } else { &LIGHT }).get_or_init(|| Self::new(dark))
  }

  fn new(dark: bool) -> Self {
    Self {
      bg_page: color::BG_PAGE.resolve(dark),
      bg_sidebar: color::BG_SIDEBAR.resolve(dark),
      blush: color::BLUSH.resolve(dark),
      blush_wash: color::BLUSH_WASH.resolve(dark),
      danger: color::DANGER.resolve(dark),
      danger_wash: color::DANGER_WASH.resolve(dark),
      diff_add: color::DIFF_ADD.resolve(dark),
      diff_add_wash: color::DIFF_ADD_WASH.over(color::BG_PAGE).resolve(dark),
      diff_del: color::DIFF_DEL.resolve(dark),
      diff_del_wash: color::DIFF_DEL_WASH.over(color::BG_PAGE).resolve(dark),
      fill_hover: color::FILL_HOVER.resolve(dark),
      fill_press: color::FILL_PRESS.resolve(dark),
      fill_selected: color::FILL_SELECTED.resolve(dark),
      find_current: color::FIND_CURRENT.resolve(dark),
      find_match: color::FIND_MATCH.resolve(dark),
      focus: color::FOCUS.resolve(dark),
      ink: color::INK.resolve(dark),
      ink_disabled: color::INK_DISABLED.resolve(dark),
      ink_secondary: color::INK_SECONDARY.resolve(dark),
      ink_strong: color::INK_STRONG.resolve(dark),
      ink_tertiary: color::INK_TERTIARY.resolve(dark),
      keycap: color::KEYCAP.resolve(dark),
      line: color::LINE.resolve(dark),
      line_strong: color::LINE_STRONG.resolve(dark),
      link: color::LINK.resolve(dark),
      logo_cheek: color::LOGO_CHEEK.resolve(dark),
      on_primary: color::ON_PRIMARY.resolve(dark),
      primary: color::PRIMARY.resolve(dark),
      primary_hover: color::PRIMARY_HOVER.resolve(dark),
      primary_press: color::PRIMARY_PRESS.resolve(dark),
      scrim: color::SCRIM.resolve(dark),
      selection: color::SELECTION.resolve(dark),
      signal_connected: color::SIGNAL_CONNECTED.resolve(dark),
      signal_connecting: color::SIGNAL_CONNECTING.resolve(dark),
      surface_float: color::SURFACE_FLOAT.resolve(dark),
      surface_raised: color::SURFACE_RAISED.resolve(dark),
      surface_recessed: color::SURFACE_RECESSED.resolve(dark),
      surface_soft: color::SURFACE_SOFT.resolve(dark),
    }
  }
}
