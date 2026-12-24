use super::*;

pub(crate) struct Log {
  #[cfg(test)]
  pub(crate) fuse: std::sync::atomic::AtomicU64,
  notices: broadcast::Sender<Notice>,
  notify: Notify,
  state: watch::Sender<State>,
  store: Mutex<Store>,
}

impl Log {
  const NOTICE_CAPACITY: usize = 1024;

  fn accepted(state: &mut State, events: Vec<Event>) -> Vec<Event> {
    events
      .into_iter()
      .filter(|event| {
        state
          .apply(event)
          .inspect_err(|error| {
            eprintln!("error: failed to record {event:?}: {error}");
          })
          .is_ok()
      })
      .collect()
  }

  pub(crate) fn append(&self, event: Event) -> Result {
    self.commit(|_| Ok(Commit::new().event(event)))
  }

  #[cfg(test)]
  fn burn(&self) {
    let writes = self.fuse.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);

    assert!(writes != 0, "crashed");
  }

  fn check(store: &Store) -> Result {
    if let Err(error) = store.state().check() {
      panic!("commit broke an invariant: {error}");
    }

    let forgotten = Self::forgotten(store, store.state(), None)?;

    assert!(
      forgotten.is_empty(),
      "commit left nothing to finish {forgotten:?}",
    );

    Ok(())
  }

  pub(crate) async fn claim(&self, poll: Duration) -> Result<Claim> {
    loop {
      let claim = self.store.lock().unwrap().claim(Timestamp::now())?;

      if let Some(claim) = claim {
        return Ok(claim);
      }

      tokio::time::timeout(poll, self.notify.notified())
        .await
        .ok();
    }
  }

  pub(crate) fn commit(
    &self,
    build: impl FnOnce(&State) -> Result<Commit>,
  ) -> Result {
    self.decide(|state| Ok(((), build(state)?)))
  }

  pub(crate) fn decide<T>(
    &self,
    build: impl FnOnce(&State) -> Result<(T, Commit)>,
  ) -> Result<T> {
    let mut store = self.store.lock().unwrap();

    let (value, commit) = build(&self.state.borrow())?;

    self.write(&mut store, commit)?;

    Ok(value)
  }

  fn forgotten(
    store: &Store,
    state: &State,
    settled: Option<&EffectId>,
  ) -> Result<Vec<Owed>> {
    let mut owed = Owed::all(state);

    if !owed.is_empty() {
      store.any_effect(|id, effect| {
        if Some(id) != settled
          && let Ok(effect) = serde_json::from_str::<Effect>(effect)
        {
          owed.retain(|owed| !owed.settled_by(&effect));
        }

        owed.is_empty()
      })?;
    }

    Ok(owed)
  }

  pub(crate) fn open(path: &Utf8Path) -> Result<Self> {
    let mut store = Store::open(path)?;

    Self::recover(&mut store)?;

    Ok(Self {
      #[cfg(test)]
      fuse: u64::MAX.into(),
      notices: broadcast::Sender::new(Self::NOTICE_CAPACITY),
      notify: Notify::new(),
      state: watch::Sender::new(store.state().clone()),
      store: Mutex::new(store),
    })
  }

  pub(crate) fn project(&self, id: ProjectId) -> Result<Project> {
    Ok(self.read().project(id)?.clone())
  }

  pub(crate) fn publish(&self, update: Update) {
    self.notices.send(Notice::Update(update)).ok();
  }

  pub(crate) fn read(&self) -> watch::Ref<'_, State> {
    self.state.borrow()
  }

  pub(crate) fn receipt(&self, command: CommandId) -> Result<Option<Response>> {
    self
      .store
      .lock()
      .unwrap()
      .receipt(command)?
      .map(|response| serde_json::from_str(&response))
      .transpose()
      .context(error::ReceiptDeserialize)
  }

  pub(crate) fn record(&self, event: &Event) {
    if let Err(error) = self.append(event.clone()) {
      eprintln!("error: failed to record {event:?}: {}", ErrorChain(&error));
    }
  }

  fn recover(store: &mut Store) -> Result {
    const MESSAGE: &str = "server restarted";

    let state = store.state().clone();

    let runs = state
      .runs()
      .iter()
      .filter(|(_, run)| run.state == RunState::Running)
      .map(|(id, _)| Event::RunFailed {
        id: *id,
        message: MESSAGE.into(),
        transcript: Transcript::default(),
      });

    let sessions = state
      .sessions()
      .iter()
      .filter(|(_, session)| session.state == SessionState::Running)
      .map(|(id, _)| Event::SessionEnded { id: *id });

    let events = runs.chain(sessions);

    store.commit(Timestamp::now(), Commit::new().events(events), &state)?;

    let forgotten = Self::forgotten(store, store.state(), None)?;

    let state = store.state().clone();

    let events = forgotten
      .into_iter()
      .flat_map(|owed| owed.failed(&state, MESSAGE));

    store.commit(Timestamp::now(), Commit::new().events(events), &state)?;

    Ok(())
  }

  #[cfg(any(test, feature = "fixture"))]
  pub(crate) fn replay(&self) -> (State, State) {
    let store = self.store.lock().unwrap();

    let mut replayed = State::default();

    for record in store.records(0).unwrap() {
      replayed.apply_at(&record.event, record.at).unwrap();
    }

    let live = self.read().clone();

    assert_eq!(
      store.state(),
      &live,
      "the published state diverged from the store"
    );

    (live, replayed)
  }

  pub(crate) fn retry(
    self: &Arc<Self>,
    claim: &Claim,
    error: &str,
    delay: Duration,
  ) -> Result {
    self.store.lock().unwrap().retry(
      &claim.id,
      error,
      Timestamp::now() + delay,
    )?;

    let log = self.clone();

    tokio::spawn(async move {
      tokio::time::sleep(delay).await;
      log.notify.notify_one();
    });

    self.notify.notify_one();

    Ok(())
  }

  pub(crate) fn settle(&self, events: Vec<Event>, settle: Settle) -> Result {
    let mut store = self.store.lock().unwrap();

    let id = match &settle {
      Settle::Done { id } | Settle::Failed { id, .. } => id.clone(),
    };

    let commit = Commit::new().settle(settle);

    self
      .write(&mut store, commit.clone().events(events.clone()))
      .or_else(|error| {
        let mut state = store.state().clone();

        let events = Self::accepted(&mut state, events);

        let message = ErrorChain(&error).to_string();

        let failed = Self::forgotten(&store, &state, Some(&id))?
          .into_iter()
          .flat_map(|owed| owed.failed(&state, &message))
          .collect();

        let failed = Self::accepted(&mut state, failed);

        self.write(&mut store, commit.events(events).events(failed))
      })
  }

  #[cfg(test)]
  pub(crate) fn store(&self) -> std::sync::MutexGuard<'_, Store> {
    self.store.lock().unwrap()
  }

  pub(crate) fn subscribe(
    &self,
    after: u64,
  ) -> Result<(broadcast::Receiver<Notice>, Vec<Record>)> {
    let store = self.store.lock().unwrap();

    Ok((self.notices.subscribe(), store.records(after)?))
  }

  pub(crate) fn tail(&self, tail: SetupTail) {
    self.notices.send(Notice::SetupTail(tail)).ok();
  }

  pub(crate) fn thread(&self, id: ThreadId) -> Result<Thread> {
    Ok(self.read().thread(id)?.clone())
  }

  pub(crate) async fn until(&self, done: impl FnMut(&State) -> bool) {
    self.watch().wait_for(done).await.ok();
  }

  pub(crate) fn watch(&self) -> watch::Receiver<State> {
    self.state.subscribe()
  }

  fn write(&self, store: &mut Store, commit: Commit) -> Result {
    if commit == Commit::new() {
      return Ok(());
    }

    #[cfg(test)]
    self.burn();

    let work = !commit.enqueue.is_empty() || commit.settle.is_some();

    let records =
      store.commit(Timestamp::now(), commit, &self.state.borrow())?;

    if cfg!(debug_assertions) {
      Self::check(store)?;
    }

    self.state.send_modify(|state| {
      for record in &records {
        state.apply_at(&record.event, record.at).unwrap();
      }
    });

    for record in records {
      self.notices.send(Notice::Event(record)).ok();
    }

    if work {
      self.notify.notify_one();
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::CloneState, tempfile::TempDir};

  #[test]
  fn settle() {
    let dir = TempDir::new().unwrap();

    let path = Utf8PathBuf::try_from(dir.path().join("foo")).unwrap();

    let log = Log::open(&path).unwrap();

    let clone = CloneId::generate();

    let project = ProjectId::generate();

    log
      .commit(|_| {
        Ok(
          Commit::new()
            .event(Event::CloneStarted {
              id: clone,
              root: "/foo".into(),
              url: "https://bar/baz".parse().unwrap(),
            })
            .effect(Effect::Clone { clone }.enqueue(CommandId::generate())),
        )
      })
      .unwrap();

    let Claim { id, .. } =
      log.store().claim(Timestamp::now()).unwrap().unwrap();

    log
      .settle(
        vec![Event::CloneFinished { id: clone, project }],
        Settle::Done { id },
      )
      .unwrap();

    assert_eq!(
      log.read().clones()[&clone].state,
      CloneState::Failed {
        message: format!("project `{project}` not found"),
      },
    );
  }
}
