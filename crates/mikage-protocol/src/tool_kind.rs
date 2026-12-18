use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolKind {
  Delete,
  Edit,
  Execute,
  Fetch,
  Move,
  #[default]
  Other,
  Read,
  Search,
  Think,
}
