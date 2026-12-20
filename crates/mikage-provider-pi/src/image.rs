use super::*;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename = "image", rename_all = "camelCase", tag = "type")]
pub(crate) struct Image {
  pub(crate) data: String,
  pub(crate) mime_type: &'static str,
}
