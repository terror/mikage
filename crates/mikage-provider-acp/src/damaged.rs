use super::*;

#[derive(Deserialize)]
pub(crate) struct Damaged {
  pub(crate) id: Option<RequestId>,
  pub(crate) method: Option<IgnoredAny>,
}
