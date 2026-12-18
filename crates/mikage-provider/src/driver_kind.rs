use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum DriverKind {
  #[default]
  Acp,
  Pi,
}
