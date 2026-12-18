use super::*;

#[derive(Clone)]
pub(crate) struct Connection {
  pub(crate) client: Client,
  pub(crate) handle: Handle,
}
