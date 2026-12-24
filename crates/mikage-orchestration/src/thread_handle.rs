use {super::*, std::panic::Location};

#[derive(Clone, Copy)]
pub struct ThreadHandle<'a> {
  fixture: &'a Fixture,
  pub id: ThreadId,
}

impl<'a> ThreadHandle<'a> {
  #[track_caller]
  pub fn archive(self, archived: bool) {
    self
      .fixture
      .orchestrator
      .decide(&Command::ArchiveThread {
        archived,
        thread: self.id,
      })
      .unwrap();
  }

  #[track_caller]
  pub fn becomes(
    self,
    expected: WorktreeState,
  ) -> impl Future<Output = Thread> + use<'a> {
    let caller = Location::caller();

    async move {
      let settled =
        |state: &State| !state.threads()[&self.id].worktree_state.pending();

      let state = self.fixture.until(settled).await;

      let thread =
        state.unwrap_or_else(|state| state).threads()[&self.id].clone();

      assert_eq!(
        thread.worktree_state, expected,
        "{caller}: the worktree of thread `{}`",
        thread.title,
      );

      thread
    }
  }

  #[track_caller]
  pub fn checkout(self) -> impl Future<Output = Checkout> + use<'a> {
    let ready = self.becomes(WorktreeState::Ready);

    async move { Checkout::new(&ready.await.worktree) }
  }

  #[track_caller]
  pub fn close(self) -> impl Future<Output = ()> + use<'a> {
    let caller = Location::caller();

    async move {
      let close = self
        .fixture
        .orchestrator
        .close_thread(CommandId::generate(), self.id);

      tokio::time::timeout(Fixture::DEADLINE, close)
        .await
        .unwrap_or_else(|_| panic!("{caller}: the thread did not close"))
        .unwrap_or_else(|error| panic!("{caller}: {error}"));
    }
  }

  pub async fn delegate(
    self,
    prompt: &str,
  ) -> Result<(TaskId, Self, RunHandle<'a>)> {
    let response = self
      .fixture
      .orchestrator
      .execute(
        None,
        Command::Delegate {
          harness: "foo".parse().unwrap(),
          parent: self.id,
          prompt: prompt.into(),
          title: "baz".into(),
          workspace: Workspace::Shared,
        },
      )
      .await?;

    let Response::Delegated { run, task, thread } = response else {
      unreachable!()
    };

    Ok((task, self.fixture.handle(thread), self.fixture.run(run)))
  }

  pub(crate) fn new(fixture: &'a Fixture, id: ThreadId) -> Self {
    Self { fixture, id }
  }

  pub fn prompt(self, text: &str) -> PromptBuilder<'a> {
    PromptBuilder::new(self.fixture, self.id, text)
  }

  #[track_caller]
  pub fn send(
    self,
    text: &str,
  ) -> impl Future<Output = RunHandle<'a>> + use<'a> {
    self.prompt(text).send()
  }

  #[must_use]
  pub fn thread(self) -> Thread {
    self.fixture.state().threads()[&self.id].clone()
  }
}
