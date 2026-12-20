use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Probe {
  pub account: Option<String>,
  pub auth: Vec<AuthMethod>,
  pub message: Option<String>,
  pub options: Vec<ConfigOption>,
  pub status: ProbeStatus,
  pub support: Option<Support>,
  pub version: Option<String>,
}

impl Probe {
  #[must_use]
  pub fn new(status: ProbeStatus) -> Self {
    Self {
      account: None,
      auth: Vec::new(),
      message: None,
      options: Vec::new(),
      status,
      support: None,
      version: None,
    }
  }
}
