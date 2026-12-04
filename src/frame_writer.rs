use super::*;

pub struct FrameWriter<W> {
  writer: W,
}

impl<W: AsyncWrite + Unpin> FrameWriter<W> {
  #[must_use]
  pub fn new(writer: W) -> Self {
    Self { writer }
  }

  pub async fn send<T: Serialize>(&mut self, message: &T) -> Result {
    let payload = postcard::to_allocvec(message).context(error::Encode)?;

    let length = payload.len();

    let prefix = u32::try_from(length)
      .ok()
      .filter(|_| length <= FRAME_LIMIT)
      .context(error::FrameLength { length })?;

    self
      .writer
      .write_all(&[&prefix.to_be_bytes(), payload.as_slice()].concat())
      .await
      .context(error::Send)
  }
}
