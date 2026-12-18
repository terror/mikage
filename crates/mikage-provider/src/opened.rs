use super::*;

pub struct Opened {
  pub events: mpsc::UnboundedReceiver<ProviderEvent>,
  pub native: String,
  pub resumed: bool,
  pub session: Box<dyn Session>,
}
