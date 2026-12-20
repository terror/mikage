use super::*;

#[derive(Debug, PartialEq, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum VersionError {
  #[snafu(display("invalid version `{version}`"))]
  Version { version: String },
  #[snafu(display("invalid version range `{range}`"))]
  VersionRange { range: String },
}
