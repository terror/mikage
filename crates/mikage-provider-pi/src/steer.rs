use super::*;

#[derive(Serialize)]
#[serde(transparent)]
pub(crate) struct Steer(pub(crate) Prompt);

impl PiCommand for Steer {
  const NAME: &'static str = "steer";

  type Response = Option<Accepted>;
}
