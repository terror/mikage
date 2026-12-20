use super::*;

pub(crate) const BG_PAGE: Swatch = Swatch::new(0x0000_00ff, 0xffff_ffff);

pub(crate) const BG_SIDEBAR: Swatch = Swatch::new(0x0404_04ff, 0xf7f7_f7ff);

pub(crate) const BLUSH: Swatch = Swatch::new(0xff8f_a3ff, 0xb52d_57ff);

pub(crate) const BLUSH_WASH: Swatch = Swatch::new(0xff8f_a314, 0xb52d_570d);

pub(crate) const CLAUDE: Swatch = Swatch::new(0xd977_57ff, 0xd977_57ff);

pub(crate) const DANGER: Swatch = Swatch::new(0xf07a_72ff, 0xb835_2dff);

pub(crate) const DANGER_WASH: Swatch = Swatch::new(0xf07a_7214, 0xb835_2d0f);

pub(crate) const DIFF_ADD: Swatch = Swatch::new(0x7fcf_9aff, 0x1a70_40ff);

pub(crate) const DIFF_ADD_WASH: Swatch = Swatch::new(0x7fcf_9a14, 0x1a70_400f);

pub(crate) const DIFF_DEL: Swatch = Swatch::new(0xf092_8aff, 0xb036_2dff);

pub(crate) const DIFF_DEL_WASH: Swatch = Swatch::new(0xf092_8a14, 0xb036_2d0f);

#[cfg(test)]
pub(crate) const DIFF_WORD: Swatch = Swatch::new(0xffff_ff24, 0x0000_001a);

pub(crate) const FILL_HOVER: Swatch = Swatch::new(0xffff_ff0d, 0x0000_000a);

pub(crate) const FILL_PRESS: Swatch = Swatch::new(0xffff_ff17, 0x0000_0014);

pub(crate) const FILL_SELECTED: Swatch = Swatch::new(0xffff_ff14, 0x0000_000f);

pub(crate) const FIND_CURRENT: Swatch = Swatch::new(0xf0c4_5480, 0xf0c4_54e6);

pub(crate) const FIND_MATCH: Swatch = Swatch::new(0xf0c4_5433, 0xf0c4_5466);

pub(crate) const FOCUS: Swatch = Swatch::new(0xffff_ff73, 0x0000_008c);

pub(crate) const INK: Swatch = Swatch::new(0xf5f5_f5ff, 0x1a1a_1aff);

pub(crate) const INK_DISABLED: Swatch = Swatch::new(0x4d4d_4dff, 0xb3b3_b3ff);

pub(crate) const INK_SECONDARY: Swatch = Swatch::new(0xa3a3_a3ff, 0x5252_52ff);

pub(crate) const INK_STRONG: Swatch = Swatch::new(0xfafa_faff, 0x0a0a_0aff);

pub(crate) const INK_TERTIARY: Swatch = Swatch::new(0x8f8f_8fff, 0x6363_63ff);

pub(crate) const KEYCAP: Swatch = Swatch::new(0xffff_ff14, 0x0000_000f);

pub(crate) const LINE: Swatch = Swatch::new(0xffff_ff14, 0x0000_0014);

pub(crate) const LINE_STRONG: Swatch = Swatch::new(0xffff_ff26, 0x0000_0024);

pub(crate) const LINK: Swatch = Swatch::new(0x0d9a_b4ff, 0x0a7c_91ff);

pub(crate) const LOGO_CHEEK: Swatch = Swatch::new(0xff8f_a3ff, 0xff8f_a3ff);

pub(crate) const ON_PRIMARY: Swatch = Swatch::new(0x0a0a_0aff, 0xffff_ffff);

pub(crate) const PRIMARY: Swatch = Swatch::new(0xf0f0_f0ff, 0x1111_11ff);

pub(crate) const PRIMARY_HOVER: Swatch = Swatch::new(0xffff_ffff, 0x0000_00ff);

pub(crate) const PRIMARY_PRESS: Swatch = Swatch::new(0xd4d4_d4ff, 0x3333_33ff);

pub(crate) const SCRIM: Swatch = Swatch::new(0x0000_00a6, 0x0000_0040);

pub(crate) const SELECTION: Swatch = Swatch::new(0xffff_ff38, 0x0000_0026);

pub(crate) const SIGNAL_CONNECTED: Swatch =
  Swatch::new(0x5cc9_8aff, 0x1a8a_4aff);

pub(crate) const SIGNAL_CONNECTING: Swatch =
  Swatch::new(0xf0c4_54ff, 0xb07d_0aff);

pub(crate) const SURFACE_FLOAT: Swatch = Swatch::new(0x0e0e_0eff, 0xffff_ffff);

pub(crate) const SURFACE_RAISED: Swatch = Swatch::new(0x1c1c_1cff, 0xffff_ffff);

pub(crate) const SURFACE_RECESSED: Swatch =
  Swatch::new(0x0505_05ff, 0xf7f7_f7ff);

pub(crate) const SURFACE_SOFT: Swatch = Swatch::new(0x1e1e_1eff, 0xf0f0_f0ff);

#[cfg(test)]
pub(crate) const ALL: &[(&str, Swatch)] = &[
  ("bg.page", BG_PAGE),
  ("bg.sidebar", BG_SIDEBAR),
  ("blush", BLUSH),
  ("blush.wash", BLUSH_WASH),
  ("danger", DANGER),
  ("danger.wash", DANGER_WASH),
  ("diff.add", DIFF_ADD),
  ("diff.add.wash", DIFF_ADD_WASH),
  ("diff.del", DIFF_DEL),
  ("diff.del.wash", DIFF_DEL_WASH),
  ("diff.word", DIFF_WORD),
  ("fill.hover", FILL_HOVER),
  ("fill.press", FILL_PRESS),
  ("fill.selected", FILL_SELECTED),
  ("find.current", FIND_CURRENT),
  ("find.match", FIND_MATCH),
  ("focus", FOCUS),
  ("ink", INK),
  ("ink.disabled", INK_DISABLED),
  ("ink.secondary", INK_SECONDARY),
  ("ink.strong", INK_STRONG),
  ("ink.tertiary", INK_TERTIARY),
  ("keycap", KEYCAP),
  ("line", LINE),
  ("line.strong", LINE_STRONG),
  ("link", LINK),
  ("logo.cheek", LOGO_CHEEK),
  ("on-primary", ON_PRIMARY),
  ("primary", PRIMARY),
  ("primary.hover", PRIMARY_HOVER),
  ("primary.press", PRIMARY_PRESS),
  ("scrim", SCRIM),
  ("selection", SELECTION),
  ("signal.connected", SIGNAL_CONNECTED),
  ("signal.connecting", SIGNAL_CONNECTING),
  ("surface.float", SURFACE_FLOAT),
  ("surface.raised", SURFACE_RAISED),
  ("surface.recessed", SURFACE_RECESSED),
  ("surface.soft", SURFACE_SOFT),
];
