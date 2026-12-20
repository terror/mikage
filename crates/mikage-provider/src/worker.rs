use super::*;

pub struct Worker {
  interrupts: mpsc::UnboundedSender<RunId>,
  stop: Mutex<Option<oneshot::Sender<()>>>,
  task: Mutex<Option<JoinHandle<()>>>,
  turns: mpsc::UnboundedSender<TurnInput>,
}

impl Worker {
  pub async fn close(&self) {
    if let Some(stop) = self.stop.lock().unwrap().take() {
      stop.send(()).ok();
    }

    let task = self.task.lock().unwrap().take();

    if let Some(task) = task {
      task.await.ok();
    }
  }

  pub fn interrupt(&self, run: RunId) -> Result {
    self.interrupts.send(run).ok().context(error::SessionClosed)
  }

  pub fn spawn<F>(pump: impl FnOnce(Controls) -> F) -> Self
  where
    F: Future<Output = ()> + Send + 'static,
  {
    let (interrupts, interrupted) = mpsc::unbounded_channel();

    let (turns, turned) = mpsc::unbounded_channel();

    let (stop, stopped) = oneshot::channel();

    let task = tokio::spawn(pump(Controls {
      interrupts: interrupted,
      stop: stopped,
      turns: turned,
    }));

    Self {
      interrupts,
      stop: Mutex::new(Some(stop)),
      task: Mutex::new(Some(task)),
      turns,
    }
  }

  pub fn start_turn(&self, turn: TurnInput) -> Result {
    self.turns.send(turn).ok().context(error::SessionClosed)
  }
}
