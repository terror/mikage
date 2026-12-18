use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Commands {
  pub(crate) commands: Vec<CommandEntry>,
}
