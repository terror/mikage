use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetModel {
  pub(crate) model_id: String,
  pub(crate) provider: String,
}

impl PiCommand for SetModel {
  const NAME: &'static str = "set_model";

  type Response = IgnoredAny;
}
