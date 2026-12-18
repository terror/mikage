use super::*;

pub struct Permission {
  id: RequestId,
  pub request: v1::RequestPermissionRequest,
  writer: Writer,
}

impl Permission {
  pub(crate) fn new(
    id: RequestId,
    request: v1::RequestPermissionRequest,
    writer: Writer,
  ) -> Self {
    Self {
      id,
      request,
      writer,
    }
  }

  pub async fn respond(self, outcome: v1::RequestPermissionOutcome) -> Result {
    self
      .writer
      .send(Response::<_, v1::Error>::new(
        self.id,
        Ok(v1::RequestPermissionResponse::new(outcome)),
      ))
      .await
  }
}

impl std::fmt::Debug for Permission {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    f.debug_struct("Permission")
      .field("id", &self.id)
      .field("request", &self.request)
      .finish_non_exhaustive()
  }
}
