use super::*;

#[derive(
  Clone, Copy, Debug, Default, Display, EnumIter, EnumString, PartialEq,
)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum PiMode {
  #[default]
  Auto,
  Manual,
}
