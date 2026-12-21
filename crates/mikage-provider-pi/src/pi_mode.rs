use super::*;

#[derive(
  Clone, Copy, Debug, Default, Display, EnumIter, EnumString, PartialEq,
)]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum PiMode {
  #[default]
  FullAccess,
  Manual,
}
