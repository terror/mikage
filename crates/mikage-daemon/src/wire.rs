use super::*;

pub(crate) struct Wire {
  serve: JoinHandle<Result>,
  socket: net::TcpStream,
}

impl Drop for Wire {
  fn drop(&mut self) {
    self.heal();
  }
}

impl Link for Wire {
  const PATIENCE: Duration = Duration::from_secs(10);

  type Stream = TcpStream;

  async fn cut(mut self) {
    self.socket.shutdown(Shutdown::Both).ok();

    timeout(Self::PATIENCE, &mut self.serve)
      .await
      .unwrap()
      .unwrap()
      .ok();
  }

  fn heal(&self) {
    Impairment::default().apply();
  }

  fn impair(&self, tc: &TestCase) {
    Impairment {
      delay: tc.draw(generators::integers().min_value(1).max_value(40)),
      duplicate: tc.draw(generators::integers().max_value(10)),
      jitter: tc.draw(generators::integers().max_value(20)),
      loss: tc.draw(generators::integers().max_value(10)),
      reorder: tc.draw(generators::integers().max_value(25)),
    }
    .apply();
  }

  async fn open(daemon: &Arc<Daemon>) -> (Self, TcpStream) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();

    let (viewer, server) = tokio::join!(
      TcpStream::connect(listener.local_addr().unwrap()),
      listener.accept(),
    );

    let (server, _) = server.unwrap();

    let viewer = viewer.unwrap().into_std().unwrap();

    let daemon = daemon.clone();

    let wire = Self {
      serve: tokio::spawn(async move { daemon.serve(server).await }),
      socket: viewer.try_clone().unwrap(),
    };

    (wire, TcpStream::from_std(viewer).unwrap())
  }
}
