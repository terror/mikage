use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum SettingKeyError {
  #[snafu(display("unknown setting `{key}`"))]
  Unknown {
    backtrace: Option<Backtrace>,
    key: String,
  },
}
