use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SlashCommand {
  pub description: String,
  pub hint: Option<String>,
  pub name: String,
}
