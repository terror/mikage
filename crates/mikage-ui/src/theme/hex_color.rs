use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "String")]
pub(crate) struct HexColor(pub(crate) u32);

impl FromStr for HexColor {
  type Err = Error;

  fn from_str(color: &str) -> Result<Self> {
    let context = error::HexColor { color };

    let digits = color.strip_prefix('#').context(context)?;

    ensure!(digits.bytes().all(|byte| byte.is_ascii_hexdigit()), context);

    let packed = match digits.len() {
      6 => u32::from_str_radix(digits, 16).map(|color| color << 8 | 0xff),
      8 => u32::from_str_radix(digits, 16),
      _ => return context.fail(),
    };

    packed.ok().context(context).map(Self)
  }
}

impl TryFrom<String> for HexColor {
  type Error = Error;

  fn try_from(color: String) -> Result<Self> {
    color.parse()
  }
}
