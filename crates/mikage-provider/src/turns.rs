use super::*;

#[derive(Debug)]
pub struct Turns<R> {
  events: mpsc::UnboundedSender<ProviderEvent>,
  interrupted: HashSet<RunId>,
  requests: Requests<R>,
}

impl<R> Turns<R> {
  pub fn begin(
    &mut self,
    input: TurnInput,
    images: bool,
  ) -> Option<(Turn<R>, String, Vec<Content>)> {
    let TurnInput {
      attachments,
      run,
      text,
    } = input;

    let turn = self.open(run);

    if self.interrupted(run) {
      drop(turn.end(TurnOutcome::cancelled()));
      return None;
    }

    match Content::read_all(&attachments, images) {
      Ok(attachments) => Some((turn, text, attachments)),
      Err(error) => {
        drop(turn.end(TurnOutcome::failed(&error)));
        None
      }
    }
  }

  pub fn commands(&self, commands: Vec<SlashCommand>) {
    self.send(ProviderEvent::Commands { commands });
  }

  pub fn configured(&self, options: Vec<ConfigOption>) {
    self.send(ProviderEvent::Configured { options });
  }

  pub fn interrupt(&mut self, run: RunId) {
    self.interrupted.insert(run);
  }

  #[must_use]
  pub fn interrupted(&mut self, run: RunId) -> bool {
    self.interrupted.remove(&run)
  }

  pub fn jobs(&self, jobs: Vec<Job>) {
    self.send(ProviderEvent::Jobs { jobs });
  }

  #[must_use]
  pub fn new() -> (Self, mpsc::UnboundedReceiver<ProviderEvent>) {
    let (events, receiver) = mpsc::unbounded_channel();

    (
      Self {
        events,
        interrupted: HashSet::new(),
        requests: Requests::default(),
      },
      receiver,
    )
  }

  fn open(&self, run: RunId) -> Turn<R> {
    Turn::new(run, self.events.clone(), self.requests.clone())
  }

  pub fn quota(&self, quota: Quota) {
    self.send(ProviderEvent::Quota { quota });
  }

  #[must_use]
  pub fn requests(&self) -> Requests<R> {
    self.requests.clone()
  }

  fn send(&self, event: ProviderEvent) {
    self.events.send(event).ok();
  }

  #[must_use]
  pub fn wake(&self, notice: Option<String>) -> Turn<R> {
    let run = RunId::generate();

    self.send(ProviderEvent::TurnStarted { notice, run });

    self.open(run)
  }
}
