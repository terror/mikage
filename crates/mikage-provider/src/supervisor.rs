use super::*;

pub struct Supervisor {
  stop: Option<oneshot::Sender<()>>,
  task: JoinSet<io::Result<()>>,
}

impl Supervisor {
  pub async fn kill(&mut self) -> io::Result<()> {
    drop(self.stop.take());

    match self.task.join_next().await {
      Some(ended) => ended?,
      None => Ok(()),
    }
  }

  pub(crate) fn new(
    mut running: Box<dyn Running>,
    stalled: oneshot::Receiver<()>,
  ) -> Self {
    let (stop, stopped) = oneshot::channel::<()>();

    let mut task = JoinSet::new();

    task.spawn(async move {
      tokio::select! {
        status = running.wait() => return status.map(drop),
        Ok(()) = stalled => {}
        _ = stopped => {}
      }

      running.kill().await
    });

    Self {
      stop: Some(stop),
      task,
    }
  }
}
