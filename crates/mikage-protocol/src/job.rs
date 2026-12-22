use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Job {
  pub id: String,
  pub kind: JobKind,
  pub started: Option<Timestamp>,
  pub title: String,
}
