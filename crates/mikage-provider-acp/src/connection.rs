use super::*;

pub struct Connection {
  pub agent: Agent,
  pub auth: Vec<AuthMethod>,
  pub capabilities: Capabilities,
  pub status: bool,
  pub version: Option<String>,
}
