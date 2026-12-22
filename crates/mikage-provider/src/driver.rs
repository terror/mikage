use super::*;

pub trait Driver: Send + Sync + 'static {
  fn generate(
    &self,
    harness: &Harness,
    request: Generation,
  ) -> BoxFuture<'_, Result<String>> {
    let timeout = request.timeout;

    let text = self.text(harness, request);

    let harness = harness.name.clone();

    Box::pin(async move {
      let Ok(text) = tokio::time::timeout(timeout, text).await else {
        return error::GenerateTimeout { harness, timeout }.fail();
      };

      text.context(error::Generate { harness })
    })
  }

  fn open(&self, request: OpenSession) -> BoxFuture<'_, Result<Opened>>;

  fn probe(&self, harness: &Harness) -> BoxFuture<'_, Probe>;

  fn sign_in(&self, harness: Harness, method: String) -> BoxFuture<'_, Result>;

  fn text(
    &self,
    harness: &Harness,
    request: Generation,
  ) -> BoxFuture<'_, Result<String, BoxError>>;
}
