use super::*;

#[derive(Serialize)]
pub(crate) struct CallArgs {
  pub(crate) path: &'static str,
}
