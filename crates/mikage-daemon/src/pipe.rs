use super::*;

pub(crate) struct Pipe {
  down: watch::Sender<usize>,
  pumps: [JoinHandle<()>; 2],
  serve: JoinHandle<Result>,
  up: watch::Sender<usize>,
}

impl Pipe {
  async fn pump(
    mut reader: ReadHalf<DuplexStream>,
    mut writer: WriteHalf<DuplexStream>,
    budget: watch::Sender<usize>,
  ) {
    let mut buffer = [0; 1 << 10];

    let mut budgets = budget.subscribe();

    while let Ok(count @ 1..) = reader.read(&mut buffer).await {
      let mut data = &buffer[..count];

      while !data.is_empty() {
        if budgets.wait_for(|&budget| budget > 0).await.is_err() {
          return;
        }

        let mut granted = 0;

        budget.send_modify(|budget| {
          granted = data.len().min(*budget);

          if *budget != usize::MAX {
            *budget -= granted;
          }
        });

        if writer.write_all(&data[..granted]).await.is_err() {
          return;
        }

        data = &data[granted..];
      }
    }

    writer.shutdown().await.ok();
  }
}

impl Link for Pipe {
  const PATIENCE: Duration = Duration::from_secs(2);

  type Stream = DuplexStream;

  async fn cut(self) {
    for pump in self.pumps {
      pump.abort();
      pump.await.ok();
    }

    within(self.serve).await.unwrap().ok();
  }

  fn heal(&self) {
    self.down.send_replace(usize::MAX);
    self.up.send_replace(usize::MAX);
  }

  fn impair(&self, tc: &TestCase) {
    let budget = if tc.draw(generators::booleans()) {
      &self.down
    } else {
      &self.up
    };

    budget.send_replace(tc.draw(generators::integers::<usize>().max_value(64)));
  }

  #[allow(clippy::unused_async_trait_impl)]
  async fn open(daemon: &Arc<Daemon>) -> (Self, DuplexStream) {
    let (viewer, near) = duplex(1 << 16);
    let (far, server) = duplex(1 << 16);

    let (near_reader, near_writer) = split(near);
    let (far_reader, far_writer) = split(far);

    let down = watch::Sender::new(usize::MAX);
    let up = watch::Sender::new(usize::MAX);

    let daemon = daemon.clone();

    let pipe = Self {
      pumps: [
        tokio::spawn(Self::pump(far_reader, near_writer, down.clone())),
        tokio::spawn(Self::pump(near_reader, far_writer, up.clone())),
      ],
      down,
      serve: tokio::spawn(async move { daemon.serve(server).await }),
      up,
    };

    (pipe, viewer)
  }
}
