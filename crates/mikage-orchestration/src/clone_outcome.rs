#[derive(Debug, PartialEq)]
pub(crate) enum CloneOutcome {
  Cancelled,
  Cloned,
  Failed { message: String },
}
