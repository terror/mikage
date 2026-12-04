use super::*;

pub(crate) trait Link: Sized {
  const PATIENCE: Duration;

  type Stream: AsyncRead + AsyncWrite + Unpin;

  async fn cut(self);

  fn heal(&self);

  fn impair(&self, tc: &TestCase);

  async fn open(daemon: &Arc<Daemon>) -> (Self, Self::Stream);
}
