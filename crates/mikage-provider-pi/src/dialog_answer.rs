use super::*;

#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum DialogAnswer {
  Cancelled { cancelled: bool },
  Confirmed { confirmed: bool },
  Value { value: String },
}
