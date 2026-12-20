use super::*;

pub(crate) struct Drivers {
  acp: Acp,
  pi: Pi,
}

impl Drivers {
  fn driver(&self, kind: DriverKind) -> &dyn Driver {
    match kind {
      DriverKind::Acp => &self.acp,
      DriverKind::Pi => &self.pi,
    }
  }

  pub(crate) fn new(group: &Arc<ProcessGroup>) -> Self {
    Self {
      acp: Acp::new(group.clone()),
      pi: Pi::new(group.clone()),
    }
  }
}

impl Driver for Drivers {
  fn generate(
    &self,
    harness: &Harness,
    request: Generation,
  ) -> BoxFuture<'_, mikage_provider::Result<String>> {
    self.driver(harness.driver).generate(harness, request)
  }

  fn open(
    &self,
    request: OpenSession,
  ) -> BoxFuture<'_, mikage_provider::Result<Opened>> {
    self.driver(request.harness.driver).open(request)
  }

  fn probe(&self, harness: &Harness) -> BoxFuture<'_, Probe> {
    self.driver(harness.driver).probe(harness)
  }

  fn sign_in(
    &self,
    harness: Harness,
    method: String,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    self.driver(harness.driver).sign_in(harness, method)
  }
}
