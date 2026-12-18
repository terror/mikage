#[derive(Clone, Debug, PartialEq)]
pub enum WorktreeState {
  Adding,
  Failed { message: String },
  Ready,
}
