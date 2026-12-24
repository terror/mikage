use super::*;

#[derive(Clone)]
pub(crate) struct Gate(Orchestrator);

impl Gate {
  pub(crate) fn acknowledge(
    &self,
    caller: &Caller,
    task: TaskId,
  ) -> Result<(), ToolError> {
    ensure! {
      self
        .state()
        .borrow()
        .tasks()
        .get(&task)
        .is_some_and(|task| task.parent == caller.thread),
      tool_error::TaskNotOwned { task },
    }

    Ok(self.0.acknowledge(task)?)
  }

  pub(crate) async fn cancel_task(
    &self,
    caller: &Caller,
    task: TaskId,
  ) -> Result<(), ToolError> {
    let owned = {
      let state = self.state();
      let state = state.borrow();

      state
        .tasks()
        .get(&task)
        .is_some_and(|task| descends(&state, task.parent, caller.thread))
    };

    ensure!(owned, tool_error::TaskNotOwned { task });

    Ok(self.0.cancel_task(task).await?)
  }

  pub(crate) async fn execute<T: TryFrom<Response, Error = Response>>(
    &self,
    caller: &Caller,
    request: Option<CommandId>,
    command: Command,
  ) -> Result<T, ToolError> {
    Self::permit(&self.state().borrow(), caller, &command)?;

    T::try_from(self.0.execute(request, command).await?)
      .map_err(|response| tool_error::UnexpectedResponse { response }.build())
  }

  pub(crate) fn harness_infos(&self) -> Vec<HarnessInfo> {
    self.0.harness_infos()
  }

  #[must_use]
  pub(crate) fn new(orchestrator: &Orchestrator) -> Self {
    Self(orchestrator.clone())
  }

  fn permit(
    state: &State,
    caller: &Caller,
    command: &Command,
  ) -> Result<(), ToolError> {
    let ceiling = Ceiling::of(state, caller.session);

    let full = ceiling.as_ref().is_some_and(Ceiling::full);

    let automation = |id: AutomationId| {
      state
        .automations()
        .get(&id)
        .filter(|automation| automation.spec.project == caller.project)
        .context(tool_error::AutomationNotFound { id })
    };

    match command {
      Command::ForkThread { maker, .. } if *maker != Some(caller.thread) => {
        return tool_error::PersonOnly.fail();
      }
      Command::ArchiveThread { thread, .. }
      | Command::CloseThread { thread }
      | Command::DeleteThread { thread }
      | Command::ForkThread { thread, .. }
      | Command::SnoozeThread { thread, .. } => {
        ensure! {
          state
            .threads()
            .get(thread)
            .is_some_and(|thread| thread.project == caller.project),
          tool_error::ThreadNotFound {
            id: thread.to_string(),
          },
        }

        ensure! {
          full || Self::started(state, *thread, caller.thread),
          tool_error::ThreadAccess { thread: *thread },
        }
      }
      Command::Commit { thread, .. } => {
        ensure! {
          *thread == caller.thread,
          tool_error::ThreadNotRelated { thread: *thread },
        }

        if let Some(ceiling) = ceiling {
          ceiling.commit()?;
        }
      }
      Command::ConfigureSettings { changes } => {
        for Change { key, scope, .. } in changes {
          match Self::risk(state, key) {
            Risk::Ask => {
              return tool_error::SettingApproval { key: key.clone() }.fail();
            }
            Risk::Free => {}
            Risk::Owner => {
              return tool_error::SettingOwner { key: key.clone() }.fail();
            }
          }

          ensure! {
            matches!(scope, Scope::Global)
              || *scope == Scope::Project(caller.project),
            tool_error::PersonOnly,
          }
        }
      }
      Command::CreateAutomation { spec, thread } => {
        ensure! {
          spec.project == caller.project && *thread == Some(caller.thread),
          tool_error::PersonOnly,
        }

        if let Some(ceiling) = ceiling {
          ceiling.config(&spec.config)?;
        }
      }
      Command::Delegate { parent, .. } => {
        ensure! {
          *parent == caller.thread,
          tool_error::ThreadNotRelated { thread: *parent },
        }
      }
      Command::Message { from, thread, .. } => {
        let parent = state
          .threads()
          .get(&caller.thread)
          .filter(|thread| !thread.side_chat())
          .and_then(|thread| thread.parent);

        ensure! {
          *from == caller.thread
            && state
              .threads()
              .get(thread)
              .is_some_and(|target| {
                target.project == caller.project && !target.side_chat()
              })
            && (Some(*thread) == parent
              || (*thread != caller.thread
                && descends(state, *thread, caller.thread))),
          tool_error::ThreadNotRelated { thread: *thread },
        }

        if let Some(ceiling) = ceiling {
          ceiling.thread(state, *thread)?;
        }
      }
      Command::PauseAutomation {
        automation: id,
        paused,
      } => {
        let automation = automation(*id)?;

        if let Some(ceiling) = ceiling
          && !paused
        {
          ceiling.automation(
            state,
            *id,
            automation.thread,
            &automation.spec,
          )?;
          ceiling.config(&automation.spec.config)?;
        }
      }
      Command::OpenProject { .. } => {}
      Command::RemoveProject { .. } => {
        ensure!(full, tool_error::ProjectAccess);
      }
      Command::UpdateAutomation {
        automation: id,
        spec,
      } => {
        let automation = automation(*id)?;

        ensure!(spec.project == caller.project, tool_error::PersonOnly);

        if let Some(ceiling) = ceiling {
          ceiling.automation(state, *id, automation.thread, spec)?;
          ceiling.config(&spec.config)?;
        }
      }
      Command::Branches { .. }
      | Command::Cancel { .. }
      | Command::CancelClone { .. }
      | Command::CancelWorktree { .. }
      | Command::Cleanup
      | Command::CloneProject { .. }
      | Command::Configure { .. }
      | Command::CreateBranch { .. }
      | Command::CreateProject { .. }
      | Command::CreateThread { .. }
      | Command::DeleteAutomation { .. }
      | Command::Diff { .. }
      | Command::EditRun { .. }
      | Command::EndSession { .. }
      | Command::Files { .. }
      | Command::Harnesses
      | Command::Machine
      | Command::MarkUnread { .. }
      | Command::MoveRun { .. }
      | Command::OpenAutomation { .. }
      | Command::OpenScratch
      | Command::PinThread { .. }
      | Command::Probe { .. }
      | Command::Pull { .. }
      | Command::Push { .. }
      | Command::ReadFile { .. }
      | Command::Refresh { .. }
      | Command::RenameThread { .. }
      | Command::ReopenThread { .. }
      | Command::Resolve { .. }
      | Command::Resume { .. }
      | Command::ResumeLimited { .. }
      | Command::Rewind { .. }
      | Command::RunAutomation { .. }
      | Command::Send { .. }
      | Command::SignIn { .. }
      | Command::StartSideChat { .. }
      | Command::SteerRun { .. }
      | Command::Stop { .. }
      | Command::SwitchBranch { .. }
      | Command::ViewThread { .. } => return tool_error::PersonOnly.fail(),
    }

    Ok(())
  }

  fn risk(state: &State, key: &SettingKey) -> Risk {
    let SettingKey::Option { harness, option } = key else {
      return key.definition().risk;
    };

    let probed = state
      .harnesses()
      .get(harness)
      .into_iter()
      .flat_map(|probe| &probe.options);

    let mut options = state
      .sessions()
      .values()
      .filter(|session| session.harness == *harness)
      .flat_map(|session| &session.options)
      .chain(probed)
      .filter(|candidate| candidate.id == *option)
      .peekable();

    if options.peek().is_some()
      && options.all(|option| option.category != Some(Category::Mode))
    {
      Risk::Free
    } else {
      Risk::Ask
    }
  }

  pub(crate) async fn run(
    &self,
    caller: &Caller,
    request: Option<CommandId>,
    command: Command,
  ) -> Result<(), ToolError> {
    self.execute(caller, request, command).await
  }

  pub(crate) fn settle_after_turn(
    &self,
    caller: &Caller,
  ) -> Result<(), ToolError> {
    Ok(
      self
        .0
        .close_thread_after_turn(CommandId::generate(), caller.thread)?,
    )
  }

  fn started(state: &State, thread: ThreadId, by: ThreadId) -> bool {
    std::iter::successors(Some(thread), |thread| {
      state
        .threads()
        .get(thread)
        .filter(|thread| !thread.side_chat())
        .and_then(|thread| thread.parent.or(thread.maker))
    })
    .any(|thread| thread == by)
  }

  pub(crate) fn state(&self) -> watch::Receiver<State> {
    self.0.state()
  }

  pub(crate) async fn wait_task(
    &self,
    task: TaskId,
    timeout: Duration,
  ) -> Result<bool, ToolError> {
    Ok(self.0.wait_task(task, timeout).await?)
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{ApprovalId, ApprovalResponse, CloneId},
  };

  #[tokio::test]
  async fn person_only() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    for command in [
      Command::CancelClone {
        clone: CloneId::generate(),
      },
      Command::CancelWorktree {
        thread: caller.thread,
      },
      Command::CloneProject {
        root: "/foo".into(),
        url: "https://foo/bar".parse().unwrap(),
      },
      Command::CreateProject {
        root: "/foo".into(),
      },
      Command::ForkThread {
        maker: None,
        run: None,
        thread: caller.thread,
      },
      Command::ForkThread {
        maker: Some(ThreadId::generate()),
        run: None,
        thread: caller.thread,
      },
      Command::Resolve {
        approval: ApprovalId::generate(),
        response: ApprovalResponse::Declined,
      },
    ] {
      assert_eq!(
        Gate::new(&fixture.orchestrator)
          .run(&caller, None, command)
          .await
          .unwrap_err()
          .to_string(),
        "only a person can do that",
      );
    }
  }

  #[tokio::test]
  async fn read_only() {
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[(
        "FAKE_AGENT_MODES",
        r#"{"currentModeId":"plan","availableModes":[{"id":"plan","name":"Plan"},{"id":"read-only","name":"Read-only"},{"id":"default","name":"Default"},{"id":"bar","name":"Bar"}]}"#,
      )],
    )]);

    let caller = parent(&fixture).await;

    let caller = Caller {
      session: fixture.session(caller.thread).await,
      ..caller
    };

    let case = async |mode: &str, expected: Result<(), String>| {
      fixture
        .orchestrator
        .configure(caller.thread, "mode".into(), mode.into())
        .await
        .unwrap();

      assert_eq!(
        Gate::permit(
          &fixture.state(),
          &caller,
          &Command::Commit {
            branch: None,
            files: None,
            message: None,
            publish: Publish::Commit,
            thread: caller.thread,
          },
        )
        .map_err(|error| error.to_string()),
        expected,
      );
    };

    case("default", Ok(())).await;
    case("bar", Ok(())).await;

    for mode in ["plan", "read-only"] {
      case(
        mode,
        Err(format!(
          "this session's mode `{mode}` is read-only, so it cannot commit, \
           push or open a pull request: a person can change this thread's mode \
           or do it instead",
        )),
      )
      .await;
    }
  }

  #[tokio::test]
  async fn reach() {
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[(
        "FAKE_AGENT_MODES",
        r#"{"currentModeId":"auto","availableModes":[{"id":"auto","name":"Auto"},{"id":"bypassPermissions","name":"Bypass"}]}"#,
      )],
    )]);

    let caller = parent(&fixture).await;

    let caller = Caller {
      session: fixture.session(caller.thread).await,
      ..caller
    };

    let Response::ThreadCreated { thread: side } = fixture
      .orchestrator
      .execute(
        None,
        Command::StartSideChat {
          attachments: Vec::new(),
          text: "".parse().unwrap(),
          thread: caller.thread,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    let delegate = async |thread: ThreadId| {
      fixture.handle(thread).delegate("bar").await.unwrap().1.id
    };

    let fork = async |maker: Option<ThreadId>| {
      let Response::ThreadCreated { thread } = fixture
        .orchestrator
        .execute(
          None,
          Command::ForkThread {
            maker,
            run: None,
            thread: caller.thread,
          },
        )
        .await
        .unwrap()
      else {
        unreachable!()
      };

      thread
    };

    fixture
      .handle(caller.thread)
      .send("bar")
      .await
      .completes()
      .await;

    let child = delegate(caller.thread).await;

    let started = [
      caller.thread,
      child,
      delegate(child).await,
      fork(Some(caller.thread)).await,
      fork(Some(child)).await,
    ];

    let others = [
      delegate(side).await,
      fixture.create(caller.project, "bar").await.id,
      fork(None).await,
      fork(Some(side)).await,
      side,
    ];

    let case = |thread: ThreadId, expected: Result<(), String>| {
      for command in [
        Command::ArchiveThread {
          archived: true,
          thread,
        },
        Command::CloseThread { thread },
        Command::DeleteThread { thread },
        Command::ForkThread {
          maker: Some(caller.thread),
          run: None,
          thread,
        },
        Command::SnoozeThread {
          thread,
          until: None,
        },
      ] {
        assert_eq!(
          Gate::permit(&fixture.state(), &caller, &command)
            .map_err(|error| error.to_string()),
          expected,
          "{command:?}",
        );
      }
    };

    for thread in started {
      case(thread, Ok(()));
    }

    for thread in others {
      case(
        thread,
        Err(format!(
          "thread `{thread}` was not started from this thread, so changing or \
           forking it needs full access: a person can give this thread full \
           access or do it instead"
        )),
      );
    }

    fixture
      .orchestrator
      .configure(caller.thread, "mode".into(), "bypassPermissions".into())
      .await
      .unwrap();

    for thread in started.into_iter().chain(others) {
      case(thread, Ok(()));
    }
  }
}
