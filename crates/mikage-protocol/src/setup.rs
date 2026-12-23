use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Setup {
  pub cancelled: bool,
  pub stages: Vec<SetupStage>,
}

impl Setup {
  pub const CANCELLED: &str = "setup was cancelled";

  fn advance(&mut self) {
    for stage in &mut self.stages {
      if stage.status == StageStatus::Running {
        stage.status = StageStatus::Done;
      }
    }
  }

  pub(crate) fn begin(&mut self, kind: StageKind) {
    let follows = match (&kind, self.stages.last()) {
      (StageKind::Checkout, Some(last)) => {
        last.kind == StageKind::Fetch && last.status == StageStatus::Running
      }
      (StageKind::Command { .. }, _) => self.live(),
      (StageKind::Checkout | StageKind::Fetch, _) => false,
    };

    if !follows {
      *self = Self::default();
    }

    self.advance();

    let planned = self
      .stages
      .iter_mut()
      .find(|stage| stage.status == StageStatus::Pending && stage.kind == kind);

    match planned {
      Some(stage) => stage.status = StageStatus::Running,
      None => self.stages.push(SetupStage {
        ended: None,
        kind,
        started: None,
        status: StageStatus::Running,
      }),
    }
  }

  pub(crate) fn cancel(&mut self) {
    self.cancelled = true;
    self.finish(StageStatus::Cancelled);
  }

  #[must_use]
  pub fn ended(&self) -> Option<Timestamp> {
    if self.live() {
      return None;
    }

    self.stages.iter().filter_map(|stage| stage.ended).max()
  }

  pub(crate) fn finish(&mut self, status: StageStatus) {
    for stage in &mut self.stages {
      match stage.status {
        StageStatus::Pending => stage.status = StageStatus::Skipped,
        StageStatus::Running => stage.status = status,
        StageStatus::Cancelled
        | StageStatus::Done
        | StageStatus::Failed
        | StageStatus::Skipped => {}
      }
    }
  }

  fn live(&self) -> bool {
    self.stages.iter().any(|stage| {
      matches!(stage.status, StageStatus::Pending | StageStatus::Running)
    })
  }

  pub(crate) fn plan(&mut self, commands: &[String]) {
    let follows = self.stages.last().is_some_and(|last| {
      last.kind == StageKind::Checkout && last.status == StageStatus::Running
    });

    if !follows {
      *self = Self::default();
    }

    self.advance();

    self
      .stages
      .extend(commands.iter().map(|command| SetupStage {
        ended: None,
        kind: StageKind::Command {
          command: command.clone(),
        },
        started: None,
        status: StageStatus::Pending,
      }));
  }

  pub(crate) fn stamp(&mut self, at: Option<Timestamp>) {
    for stage in &mut self.stages {
      match stage.status {
        StageStatus::Pending | StageStatus::Skipped => {}
        StageStatus::Running => stage.started = stage.started.or(at),
        StageStatus::Cancelled | StageStatus::Done | StageStatus::Failed => {
          stage.started = stage.started.or(at);
          stage.ended = stage.ended.or(at);
        }
      }
    }
  }

  #[must_use]
  pub fn started(&self) -> Option<Timestamp> {
    self.stages.iter().filter_map(|stage| stage.started).min()
  }
}
