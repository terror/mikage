use super::*;

pub(crate) trait Listener {
  type Stream: AsyncRead + AsyncWrite + Send + Unpin + 'static;

  async fn accept(&self) -> Result<Self::Stream>;
}

impl<L: Listener> Listener for Option<L> {
  type Stream = L::Stream;

  async fn accept(&self) -> Result<Self::Stream> {
    match self {
      Some(listener) => listener.accept().await,
      None => future::pending().await,
    }
  }
}
