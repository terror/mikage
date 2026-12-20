use super::*;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Resolved {
  pub source: Option<Scope>,
  pub value: SettingValue,
}
