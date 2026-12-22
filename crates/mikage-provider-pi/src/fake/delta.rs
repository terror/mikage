use super::*;

#[derive(Serialize)]
#[serde(
  rename_all = "snake_case",
  rename_all_fields = "camelCase",
  tag = "type"
)]
pub(crate) enum Delta {
  TextDelta { content_index: usize, delta: String },
}
