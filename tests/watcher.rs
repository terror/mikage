use super::*;

pub(crate) struct Watcher {
  _client: Client,
  runtime: Runtime,
  state: watch::Receiver<State>,
}

impl Watcher {
  const DEADLINE: Duration = Duration::from_secs(5);

  #[track_caller]
  pub(crate) fn new(address: &str, data: &Path) -> Self {
    let runtime = Builder::new_multi_thread()
      .worker_threads(1)
      .enable_all()
      .build()
      .unwrap();

    let token =
      mikage_client::token(Utf8Path::from_path(data).unwrap()).unwrap();

    let (client, mut notifications) = runtime
      .block_on(Client::connect(address.parse().unwrap(), &token))
      .unwrap();

    runtime.block_on(client.subscribe(None)).unwrap();

    let (sender, state) = watch::channel(State::default());

    runtime.spawn(async move {
      while let Some(notification) = notifications.recv().await {
        if let Notification::Event(record) = notification {
          sender.send_modify(|state| {
            state.apply_at(&record.event, record.at).unwrap();
          });
        }
      }
    });

    Self {
      _client: client,
      runtime,
      state,
    }
  }

  pub(crate) fn until<T>(
    &self,
    mut f: impl FnMut(&State) -> Option<T>,
  ) -> Option<T> {
    let mut state = self.state.clone();

    let mut found = None;

    self
      .runtime
      .block_on(async {
        let waited = state.wait_for(|state| {
          found = f(state);
          found.is_some()
        });

        tokio::time::timeout(Self::DEADLINE, waited).await.is_ok()
      })
      .then_some(found)
      .flatten()
  }
}
