use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetModel {
  pub(crate) model_id: String,
  pub(crate) provider: String,
}

impl FromStr for SetModel {
  type Err = Error;

  fn from_str(model: &str) -> Result<Self> {
    let (provider, id) = model
      .split_once('/')
      .context(error::ModelFormat { model })?;

    Ok(Self {
      model_id: id.into(),
      provider: provider.into(),
    })
  }
}

impl PiCommand for SetModel {
  const NAME: &'static str = "set_model";

  type Response = IgnoredAny;
}
