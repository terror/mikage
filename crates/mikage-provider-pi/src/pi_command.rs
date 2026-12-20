use super::*;

pub(crate) trait PiCommand: Serialize {
  const NAME: &'static str;

  type Response: DeserializeOwned;
}
