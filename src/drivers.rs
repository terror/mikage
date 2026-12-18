use super::*;

#[derive(Default)]
pub(crate) struct Drivers {
  acp: Acp,
  pi: Pi,
}

impl Driver for Drivers {
  fn open(
    &self,
    request: OpenSession,
  ) -> BoxFuture<'_, mikage_provider::Result<Opened>> {
    match request.harness.driver {
      DriverKind::Acp => self.acp.open(request),
      DriverKind::Pi => self.pi.open(request),
    }
  }

  fn probe(&self, harness: &Harness) -> BoxFuture<'_, Probe> {
    match harness.driver {
      DriverKind::Acp => self.acp.probe(harness),
      DriverKind::Pi => self.pi.probe(harness),
    }
  }
}
