use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Machine {
  pub cores: usize,
  pub cpu: f32,
  pub disk: Capacity,
  pub host: String,
  pub memory: Capacity,
}
