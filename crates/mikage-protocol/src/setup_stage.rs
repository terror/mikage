use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SetupStage {
  pub ended: Option<Timestamp>,
  pub kind: StageKind,
  pub started: Option<Timestamp>,
  pub status: StageStatus,
}
