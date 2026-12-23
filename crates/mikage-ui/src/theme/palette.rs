use super::*;

macro_rules! palette {
  { $($field:ident: $swatch:expr,)* } => {
    #[derive(Clone, Copy, Debug, Hash)]
    pub(crate) struct Palette {
      $(pub(crate) $field: Color,)*
      pub(crate) tone: Tone,
    }

    impl Palette {
      pub(crate) fn role(&mut self, token: &str) -> Option<&mut Color> {
        match token.replace(['.', '-'], "_").as_str() {
          $(stringify!($field) => Some(&mut self.$field),)*
          _ => None,
        }
      }

      pub(crate) fn tokens(tone: Tone) -> Self {
        Self {
          $($field: $swatch.resolve(tone.dark()),)*
          tone,
        }
      }
    }
  };
}

palette! {
  bg_page: color::BG_PAGE,
  bg_sidebar: color::BG_SIDEBAR,
  blush: color::BLUSH,
  blush_wash: color::BLUSH_WASH,
  danger: color::DANGER,
  danger_wash: color::DANGER_WASH,
  diff_add: color::DIFF_ADD,
  diff_add_wash: color::DIFF_ADD_WASH.over(color::BG_PAGE),
  diff_del: color::DIFF_DEL,
  diff_del_wash: color::DIFF_DEL_WASH.over(color::BG_PAGE),
  fill_hover: color::FILL_HOVER,
  fill_press: color::FILL_PRESS,
  fill_selected: color::FILL_SELECTED,
  find_current: color::FIND_CURRENT,
  find_match: color::FIND_MATCH,
  focus: color::FOCUS,
  ink: color::INK,
  ink_disabled: color::INK_DISABLED,
  ink_secondary: color::INK_SECONDARY,
  ink_strong: color::INK_STRONG,
  ink_tertiary: color::INK_TERTIARY,
  keycap: color::KEYCAP,
  line: color::LINE,
  line_strong: color::LINE_STRONG,
  link: color::LINK,
  logo_cheek: color::LOGO_CHEEK,
  on_primary: color::ON_PRIMARY,
  primary: color::PRIMARY,
  primary_hover: color::PRIMARY_HOVER,
  primary_press: color::PRIMARY_PRESS,
  scrim: color::SCRIM,
  selection: color::SELECTION,
  signal_connected: color::SIGNAL_CONNECTED,
  signal_connecting: color::SIGNAL_CONNECTING,
  surface_float: color::SURFACE_FLOAT,
  surface_raised: color::SURFACE_RAISED,
  surface_recessed: color::SURFACE_RECESSED,
  surface_soft: color::SURFACE_SOFT,
}
