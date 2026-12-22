use super::*;

#[derive(Default)]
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
}

impl Driver for Drivers {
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

  fn text(
    &self,
    harness: &Harness,
    request: Generation,
  ) -> BoxFuture<'_, Result<String, BoxError>> {
    self.driver(harness.driver).text(harness, request)
  }
}
