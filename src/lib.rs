use std::fmt::{self, Display, Formatter};

pub use {pane_id::PaneId, session_id::SessionId, window_id::WindowId};

mod pane_id;
mod session_id;
mod window_id;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn identifiers() {
    assert_eq!(PaneId(1).to_string(), "%1");
    assert_eq!(SessionId(2).to_string(), "$2");
    assert_eq!(WindowId(3).to_string(), "@3");
  }
}
