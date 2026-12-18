use super::*;

#[derive(Clone)]
pub(crate) struct Writer(
  Arc<tokio::sync::Mutex<Pin<Box<dyn AsyncWrite + Send>>>>,
);

impl Writer {
  pub(crate) fn new(writer: impl AsyncWrite + Send + 'static) -> Self {
    Self(Arc::new(tokio::sync::Mutex::new(Box::pin(writer))))
  }

  pub(crate) async fn send(&self, message: impl Serialize) -> Result {
    let mut line =
      serde_json::to_vec(&v1::JsonRpcMessage::wrap(message)).unwrap();

    line.push(b'\n');

    let mut writer = self.0.lock().await;

    writer.write_all(&line).await.context(error::Write)?;

    writer.flush().await.context(error::Write)?;

    Ok(())
  }
}
