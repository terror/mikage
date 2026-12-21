use super::*;

pub(crate) struct Streams {
  notices: broadcast::Sender<Notice>,
  streams: Mutex<HashMap<RunId, Stream>>,
}

impl Streams {
  pub(crate) fn finish(&self, run: RunId) {
    self.streams.lock().unwrap().remove(&run);
  }

  pub(crate) fn flush(
    &self,
    run: RunId,
    commit: impl FnOnce(Vec<Event>) -> Result,
  ) -> Result<bool> {
    let (dirty, events) = {
      let mut streams = self.streams.lock().unwrap();

      let Some(stream) = streams.get_mut(&run) else {
        return Ok(false);
      };

      let dirty = std::mem::take(&mut stream.dirty);

      let events = dirty
        .iter()
        .map(|index| Event::ItemUpdated {
          index: *index,
          item: stream.transcript.items()[*index].clone(),
          run,
        })
        .collect::<Vec<Event>>();

      (dirty, events)
    };

    if events.is_empty() {
      return Ok(false);
    }

    commit(events).inspect_err(|_| {
      if let Some(stream) = self.streams.lock().unwrap().get_mut(&run) {
        stream.dirty.extend(dirty);
      }
    })?;

    Ok(true)
  }

  pub(crate) fn new(notices: broadcast::Sender<Notice>) -> Self {
    Self {
      notices,
      streams: Mutex::default(),
    }
  }

  pub(crate) fn of(&self, session: SessionId) -> Vec<RunId> {
    self
      .streams
      .lock()
      .unwrap()
      .iter()
      .filter(|(_, stream)| stream.session == session)
      .map(|(run, _)| *run)
      .collect()
  }

  pub(crate) fn push(
    &self,
    run: RunId,
    session: SessionId,
    event: AgentEvent,
  ) -> bool {
    let mut streams = self.streams.lock().unwrap();

    let stream = streams.entry(run).or_insert_with(|| Stream {
      dirty: BTreeSet::new(),
      session,
      transcript: Transcript::default(),
    });

    let length = stream.transcript.items().len();

    stream.dirty.extend(stream.transcript.push(event.clone()));

    self
      .notices
      .send(Notice::Update(Update {
        event,
        run,
        session,
      }))
      .ok();

    stream.transcript.items().len() > length
  }

  pub(crate) fn subscribe(
    &self,
    store: &Mutex<Store>,
    after: u64,
  ) -> Result<Subscription> {
    let streams = self.streams.lock().unwrap();

    let store = store.lock().unwrap();

    Ok(Subscription {
      notices: self.notices.subscribe(),
      records: store.records(after)?,
      tails: streams
        .iter()
        .map(|(run, stream)| Tail {
          run: *run,
          session: stream.session,
          transcript: stream.transcript.clone(),
        })
        .collect(),
    })
  }
}
