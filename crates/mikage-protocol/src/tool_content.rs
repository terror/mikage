use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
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
