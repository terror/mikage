use super::*;

pub(crate) struct Drivers {
  acp: Acp,
  pi: Pi,
}

impl Drivers {
  pub(crate) fn new(group: &Arc<ProcessGroup>) -> Self {
    Self {
      acp: Acp::new(group.clone()),
      pi: Pi::new(group.clone()),
    }
  }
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

  fn sign_in(
    &self,
    harness: Harness,
    method: String,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    match harness.driver {
      DriverKind::Acp => self.acp.sign_in(harness, method),
      DriverKind::Pi => self.pi.sign_in(harness, method),
    }
  }
}
