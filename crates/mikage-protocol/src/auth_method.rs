use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct AuthMethod {
  pub description: Option<String>,
  pub id: String,
  pub kind: AuthKind,
  pub name: String,
}
