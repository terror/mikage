use super::*;

#[derive(Serialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub(crate) enum Text {
  Text { text: &'static str },
}
