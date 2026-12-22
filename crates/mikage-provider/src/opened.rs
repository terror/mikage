use super::*;

pub struct Opened {
  pub events: mpsc::UnboundedReceiver<ProviderEvent>,
  pub native: String,
  pub options: Vec<ConfigOption>,
  pub session: Box<dyn Session>,
}
