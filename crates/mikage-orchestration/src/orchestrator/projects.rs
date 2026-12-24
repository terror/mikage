use super::*;

impl Orchestrator {
  const SCRATCH: &str = "scratch";

  #[cfg(test)]
  pub(super) fn allow_local_clones(&self) {
    self.0.transports.set(&[Transport::File]).ok();
  }

  pub(super) async fn clone_project(
    &self,
    command: CommandId,
    root: &Utf8Path,
    url: CloneUrl,
  ) -> Result<CloneId> {
    ensure! {
      url
        .transport()
        .is_some_and(|transport| self.transports().contains(&transport)),
      error::CloneTransport { url },
    }

    let root = Self::expand(root)?;

    Self::vacant(&root).await?;

    let id = CloneId::generate();

    self.log().commit(|_| {
      Ok(
        Commit::new()
          .event(Event::CloneStarted { id, root, url })
          .effect(Effect::Clone { clone: id }.enqueue(command)),
      )
    })?;

    Ok(id)
  }

  pub(super) async fn clone_repository(
    &self,
    id: CloneId,
  ) -> Result<Vec<Event>> {
    let cloning = |state: &State| {
      state.clones().get(&id).is_some_and(ProjectClone::cloning)
    };

    let Some(clone) = self.log().read().clones().get(&id).cloned() else {
      return Ok(Vec::new());
    };

    if !clone.cloning() {
      return Ok(Vec::new());
    }

    let outcome = CloneJob {
      root: &clone.root,
      transports: self.transports(),
      url: &clone.url,
    }
    .run(
      self.log().until(|state| !cloning(state)),
      |stage, percent| {
        if cloning(&self.log().read()) {
          self
            .log()
            .record(&Event::CloneProgressed { id, percent, stage });
        }
      },
    )
    .await?;

    match outcome {
      CloneOutcome::Cancelled => Ok(Vec::new()),
      CloneOutcome::Cloned => Ok(vec![Event::CloneFinished {
        id,
        project: self.open_project(&clone.root).await?,
      }]),
      CloneOutcome::Failed { message } => {
        Ok(vec![Event::CloneFailed { id, message }])
      }
    }
  }

  pub(super) async fn create_project(
    &self,
    root: &Utf8Path,
  ) -> Result<ProjectId> {
    let root = Self::expand(root)?;

    Self::vacant(&root).await?;

    Repository::init(&root).await?;

    self.open_project(&root).await
  }

  fn expand(path: &Utf8Path) -> Result<Utf8PathBuf> {
    let path = match path.strip_prefix("~") {
      Ok(rest) => std::env::home_dir()
        .and_then(|home| Utf8PathBuf::try_from(home).ok())
        .context(error::HomeMissing)?
        .join(rest),
      Err(_) => path.to_owned(),
    };

    ensure! {
      path.is_absolute(),
      error::PathRelative { path },
    }

    Ok(path)
  }

  pub async fn open_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    let repository = Repository::discover(root).await?;

    let root = repository.root();

    let existing = |state: &State| {
      state
        .projects()
        .iter()
        .find(|(_, project)| project.root == root)
        .map(|(id, _)| *id)
    };

    if let Some(id) = existing(&self.log().read()) {
      return Ok(id);
    }

    let _paused = self.0.worktrees.pause_changes(root).await;

    ensure! {
      Repository::head(root).await.is_ok(),
      error::RepositoryEmpty { path: root },
    }

    self.log().decide(|state| {
      if let Some(id) = existing(state) {
        return Ok((id, Commit::new()));
      }

      let id = ProjectId::generate();

      Ok((
        id,
        Commit::new().event(Event::ProjectCreated {
          id,
          name: root.file_name().unwrap_or(root.as_str()).into(),
          root: root.into(),
        }),
      ))
    })
  }

  pub async fn open_scratch(&self) -> Result<ProjectId> {
    if let Some(id) = self.log().read().scratch() {
      return Ok(id);
    }

    let root = self.0.data.join(Self::SCRATCH);

    Repository::init(&root).await?;

    self.log().decide(|state| {
      if let Some(id) = state.scratch() {
        return Ok((id, Commit::new()));
      }

      let id = ProjectId::generate();

      Ok((id, Commit::new().event(Event::ScratchCreated { id, root })))
    })
  }

  pub(super) async fn remove_project(
    &self,
    command: CommandId,
    id: ProjectId,
    force: bool,
  ) -> Result {
    let root = self.log().project(id)?.root;

    let threads = |state: &State| {
      state
        .threads_of(id)
        .map(|(thread, _)| thread)
        .collect::<Vec<ThreadId>>()
    };

    let automations = |state: &State| {
      state
        .automations_of(id)
        .map(|(automation, _)| Event::AutomationDeleted { id: automation })
        .collect::<Vec<Event>>()
    };

    {
      let state = self.log().read();

      let threads = threads(&state);

      ensure! {
        force || threads.is_empty() && automations(&state).is_empty(),
        error::ProjectNotEmpty { id },
      }

      for thread in threads {
        ensure! {
          state.running(thread).is_none(),
          error::ThreadRunning { id: thread },
        }
      }
    }

    self
      .end_threads(threads, |state, threads| {
        Commit::new()
          .effects(threads.iter().map(|thread| {
            Effect::DeleteWorktree {
              root: root.clone(),
              thread: *thread,
              worktree: state.threads()[thread].worktree.clone(),
            }
            .enqueue(command)
          }))
          .events(
            threads
              .iter()
              .map(|thread| Event::ThreadDeleted { id: *thread }),
          )
          .events(automations(state))
          .event(Event::ProjectRemoved { id })
      })
      .await
  }

  fn transports(&self) -> &'static [Transport] {
    self
      .0
      .transports
      .get()
      .copied()
      .unwrap_or(Transport::REMOTE)
  }

  async fn vacant(path: &Utf8Path) -> Result {
    let mut entries = match tokio::fs::read_dir(path).await {
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
      entries => entries.context(error::FolderRead { path })?,
    };

    ensure! {
      entries
        .next_entry()
        .await
        .context(error::FolderRead { path })?
        .is_none(),
      error::FolderNotEmpty { path },
    }

    Ok(())
  }
}
