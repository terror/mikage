use super::*;

#[derive(Default)]
pub struct Credentials(Mutex<HashMap<[u8; 32], Caller>>);

impl Credentials {
  fn hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
  }

  pub fn issue(&self, caller: Caller) -> String {
    let token = URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());

    self.0.lock().unwrap().insert(Self::hash(&token), caller);

    token
  }

  pub fn resolve(&self, token: &str) -> Option<Caller> {
    self.0.lock().unwrap().get(&Self::hash(token)).cloned()
  }

  pub fn revoke(&self, session: SessionId) {
    self
      .0
      .lock()
      .unwrap()
      .retain(|_, caller| caller.session != session);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn issue() {
    let credentials = Credentials::default();

    let caller = Caller {
      exposure: Exposure::Direct,
      harness: "foo".parse().unwrap(),
      project: ProjectId::generate(),
      session: SessionId::generate(),
      thread: ThreadId::generate(),
    };

    let token = credentials.issue(caller.clone());

    assert_eq!(token.len(), 43);

    assert_eq!(credentials.resolve(&token), Some(caller.clone()));

    assert_eq!(credentials.resolve("foo"), None);

    credentials.revoke(caller.session);

    assert_eq!(credentials.resolve(&token), None);
  }
}
