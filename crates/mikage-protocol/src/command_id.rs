use super::*;

id!(CommandId);

impl CommandId {
  pub fn derive(parts: &[&str]) -> Self {
    Self(Uuid::new_v5(
      &Uuid::NAMESPACE_OID,
      parts.join("\0").as_bytes(),
    ))
  }
}
