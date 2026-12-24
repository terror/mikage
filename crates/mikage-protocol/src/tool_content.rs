use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum ToolContent {
  Diff {
    new: String,
    old: Option<String>,
    path: Utf8PathBuf,
  },
  Terminal {
    id: String,
  },
  Text {
    text: String,
  },
}
