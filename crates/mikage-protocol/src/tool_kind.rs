use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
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

impl ToolKind {
  #[must_use]
  pub fn writes(self) -> bool {
    match self {
      Self::Delete | Self::Edit | Self::Execute | Self::Move | Self::Other => {
        true
      }
      Self::Fetch | Self::Read | Self::Search | Self::Think => false,
    }
  }
}
