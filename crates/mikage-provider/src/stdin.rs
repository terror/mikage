use super::*;

pub(crate) struct Stdin {
  deadline: Option<Pin<Box<Sleep>>>,
  stalled: Option<oneshot::Sender<()>>,
  writer: Writer,
}

impl Stdin {
  const PATIENCE: Duration = Duration::from_mins(2);

  pub(crate) fn new(writer: Writer, stalled: oneshot::Sender<()>) -> Self {
    Self {
      deadline: None,
      stalled: Some(stalled),
      writer,
    }
  }

  fn watch<T>(
    &mut self,
    context: &mut Context<'_>,
    poll: Poll<io::Result<T>>,
  ) -> Poll<io::Result<T>> {
    if poll.is_ready() {
      self.deadline = None;
      return poll;
    }

    let deadline = self
      .deadline
      .get_or_insert_with(|| Box::pin(tokio::time::sleep(Self::PATIENCE)));

    ready!(deadline.as_mut().poll(context));

    if let Some(stalled) = self.stalled.take() {
      stalled.send(()).ok();
    }

    Poll::Ready(Err(io::Error::new(
      io::ErrorKind::TimedOut,
      "agent stopped reading",
    )))
  }
}

impl AsyncWrite for Stdin {
  fn poll_flush(
    mut self: Pin<&mut Self>,
    context: &mut Context<'_>,
  ) -> Poll<io::Result<()>> {
    let poll = Pin::new(&mut self.writer).poll_flush(context);

    self.watch(context, poll)
  }

  fn poll_shutdown(
    mut self: Pin<&mut Self>,
    context: &mut Context<'_>,
  ) -> Poll<io::Result<()>> {
    Pin::new(&mut self.writer).poll_shutdown(context)
  }

  fn poll_write(
    mut self: Pin<&mut Self>,
    context: &mut Context<'_>,
    bytes: &[u8],
  ) -> Poll<io::Result<usize>> {
    let poll = Pin::new(&mut self.writer).poll_write(context, bytes);

    self.watch(context, poll)
  }
}
