use super::*;

id!(ThreadId);

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn generate_at() {
    assert_eq!(ThreadId::generate_at(1_234_567).unix_ms(), Some(1_234_567));
  }
}
