use super::*;

pub struct Opened {
  pub events: mpsc::UnboundedReceiver<ProviderEvent>,
  pub session: Box<dyn Session>,
}
