use super::*;

pub(crate) const COLORS: [Swatch; 16] = [
  Swatch::new(0x0000_00ff, 0x0000_00ff),
  Swatch::new(0xcd31_31ff, 0xcd31_31ff),
  Swatch::new(0x0dbc_79ff, 0x107c_10ff),
  Swatch::new(0xe5e5_10ff, 0x9498_00ff),
  Swatch::new(0x2472_c8ff, 0x0451_a5ff),
  Swatch::new(0xbc3f_bcff, 0xbc05_bcff),
  Swatch::new(0x11a8_cdff, 0x0598_bcff),
  Swatch::new(0xe5e5_e5ff, 0x5555_55ff),
  Swatch::new(0x6666_66ff, 0x6666_66ff),
  Swatch::new(0xf14c_4cff, 0xcd31_31ff),
  Swatch::new(0x23d1_8bff, 0x14ce_14ff),
  Swatch::new(0xf5f5_43ff, 0xb5ba_00ff),
  Swatch::new(0x3b8e_eaff, 0x0451_a5ff),
  Swatch::new(0xd670_d6ff, 0xbc05_bcff),
  Swatch::new(0x29b8_dbff, 0x0598_bcff),
  Swatch::new(0xe5e5_e5ff, 0xa5a5_a5ff),
];

pub(crate) const CURSOR: Swatch = Swatch::new(0xb4cb_ffff, 0x2638_4eff);
