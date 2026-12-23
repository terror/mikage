use super::*;

#[derive(Serialize)]
pub struct Continuation;

impl Template for Continuation {
  const NAME: &'static str = "continue.txt";
}
