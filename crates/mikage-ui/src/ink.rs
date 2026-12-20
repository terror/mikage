#[cfg_attr(target_arch = "wasm32", expect(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ink {
  Indexed(u8),
  Rgb(u8, u8, u8),
}
