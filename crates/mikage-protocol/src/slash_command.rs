use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SlashCommand {
  pub description: String,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub hint: Option<String>,
  pub name: String,
}
