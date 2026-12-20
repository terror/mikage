use super::*;

macro_rules! swatches {
  {
    $(
      $(#[$attribute:meta])*
      $name:ident = $token:literal, $dark:literal, $light:literal;
    )*
  } => {
    $(
      $(#[$attribute])*
      pub(crate) const $name: Swatch = Swatch::new($dark, $light);
    )*

    #[cfg(test)]
    pub(crate) const ALL: &[(&str, Swatch)] = &[$(($token, $name)),*];
  };
}

pub(crate) const CLAUDE: Swatch = Swatch::new(0xd977_57ff, 0xd977_57ff);

swatches! {
  BG_PAGE = "bg.page", 0x0000_00ff, 0xffff_ffff;
  BG_SIDEBAR = "bg.sidebar", 0x0404_04ff, 0xf7f7_f7ff;
  BLUSH = "blush", 0xff8f_a3ff, 0xb52d_57ff;
  BLUSH_WASH = "blush.wash", 0xff8f_a314, 0xb52d_570d;
  DANGER = "danger", 0xf07a_72ff, 0xb835_2dff;
  DANGER_WASH = "danger.wash", 0xf07a_7214, 0xb835_2d0f;
  DIFF_ADD = "diff.add", 0x7fcf_9aff, 0x1a70_40ff;
  DIFF_ADD_WASH = "diff.add.wash", 0x7fcf_9a14, 0x1a70_400f;
  DIFF_DEL = "diff.del", 0xf092_8aff, 0xb036_2dff;
  DIFF_DEL_WASH = "diff.del.wash", 0xf092_8a14, 0xb036_2d0f;
  #[cfg(test)]
  DIFF_WORD = "diff.word", 0xffff_ff24, 0x0000_001a;
  FILL_HOVER = "fill.hover", 0xffff_ff0d, 0x0000_000a;
  FILL_PRESS = "fill.press", 0xffff_ff17, 0x0000_0014;
  FILL_SELECTED = "fill.selected", 0xffff_ff14, 0x0000_000f;
  FIND_CURRENT = "find.current", 0xf0c4_5480, 0xf0c4_54e6;
  FIND_MATCH = "find.match", 0xf0c4_5433, 0xf0c4_5466;
  FOCUS = "focus", 0xffff_ff73, 0x0000_008c;
  INK = "ink", 0xf5f5_f5ff, 0x1a1a_1aff;
  INK_DISABLED = "ink.disabled", 0x4d4d_4dff, 0xb3b3_b3ff;
  INK_SECONDARY = "ink.secondary", 0xa3a3_a3ff, 0x5252_52ff;
  INK_STRONG = "ink.strong", 0xfafa_faff, 0x0a0a_0aff;
  INK_TERTIARY = "ink.tertiary", 0x8f8f_8fff, 0x6363_63ff;
  KEYCAP = "keycap", 0xffff_ff14, 0x0000_000f;
  LINE = "line", 0xffff_ff14, 0x0000_0014;
  LINE_STRONG = "line.strong", 0xffff_ff26, 0x0000_0024;
  LINK = "link", 0x0d9a_b4ff, 0x0a7c_91ff;
  LOGO_CHEEK = "logo.cheek", 0xff8f_a3ff, 0xff8f_a3ff;
  ON_PRIMARY = "on-primary", 0x0a0a_0aff, 0xffff_ffff;
  PRIMARY = "primary", 0xf0f0_f0ff, 0x1111_11ff;
  PRIMARY_HOVER = "primary.hover", 0xffff_ffff, 0x0000_00ff;
  PRIMARY_PRESS = "primary.press", 0xd4d4_d4ff, 0x3333_33ff;
  SCRIM = "scrim", 0x0000_00a6, 0x0000_0040;
  SELECTION = "selection", 0xffff_ff38, 0x0000_0026;
  SIGNAL_CONNECTED = "signal.connected", 0x5cc9_8aff, 0x1a8a_4aff;
  SIGNAL_CONNECTING = "signal.connecting", 0xf0c4_54ff, 0xb07d_0aff;
  SURFACE_FLOAT = "surface.float", 0x0e0e_0eff, 0xffff_ffff;
  SURFACE_RAISED = "surface.raised", 0x1c1c_1cff, 0xffff_ffff;
  SURFACE_RECESSED = "surface.recessed", 0x0505_05ff, 0xf7f7_f7ff;
  SURFACE_SOFT = "surface.soft", 0x1e1e_1eff, 0xf0f0_f0ff;
}
