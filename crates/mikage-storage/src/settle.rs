#[derive(Clone, Debug, PartialEq)]
pub enum Settle {
  Done { id: String },
  Failed { error: String, id: String },
}
