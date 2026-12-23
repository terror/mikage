use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Alert {
  pub(crate) body: String,
  pub(crate) thread: ThreadId,
  pub(crate) title: String,
}

impl Alert {
  const BODY: usize = 140;

  pub(crate) fn new(
    model: &mikage_protocol::State,
    event: &Event,
  ) -> Option<Self> {
    let (thread, body) = match event {
      Event::ApprovalRequested { session, title, .. } => (
        model.sessions().get(session)?.thread,
        format!("Needs approval: {title}"),
      ),
      Event::RunCompleted {
        id,
        stop_reason,
        transcript,
      } => {
        if *stop_reason == StopReason::Cancelled {
          return None;
        }

        let answer = transcript
          .items()
          .iter()
          .rev()
          .find_map(|item| match item {
            Item::Message { text } => {
              text.lines().find(|line| !line.trim().is_empty())
            }
            _ => None,
          })
          .unwrap_or("Finished");

        (
          Self::root(model, *id)?,
          answer.chars().take(Self::BODY).collect(),
        )
      }
      Event::RunFailed { id, message, .. } => {
        (Self::root(model, *id)?, format!("Failed: {message}"))
      }
      Event::RunLimited { id, message, .. } => (
        Self::root(model, *id)?,
        format!("Usage limit reached: {message}"),
      ),
      _ => return None,
    };

    Some(Self {
      body,
      thread,
      title: model.threads().get(&thread)?.title.clone(),
    })
  }

  pub(crate) fn post(&self) {
    let thread = self.thread.to_string();

    rune_notify::post(
      &rune_notify::Notification::new(
        format!("thread-{thread}"),
        self.title.clone(),
      )
      .body(self.body.clone())
      .info("thread", thread),
    );
  }

  fn root(model: &mikage_protocol::State, run: RunId) -> Option<ThreadId> {
    let thread = model.runs().get(&run)?.thread;

    model
      .threads()
      .get(&thread)?
      .parent
      .is_none()
      .then_some(thread)
  }

  pub(crate) fn toast(s: &State, event: &Event) -> Option<Toast> {
    let (run, status, message) = match event {
      Event::ApprovalRequested { id, .. } => return Self::waiting(s, *id),
      Event::RunCompleted {
        id, stop_reason, ..
      } if *stop_reason != StopReason::Cancelled
        && s.preferences.finished_toasts == Visibility::Shown =>
      {
        (*id, Status::Unread, None)
      }
      Event::RunFailed { id, message, .. } if !s.ends(*id) => {
        (*id, Status::Failed, Some(message))
      }
      Event::RunLimited { id, message, .. } => {
        (*id, Status::Limited, Some(message))
      }
      _ => return None,
    };

    let thread = Self::root(&s.model, run)?;

    let line = message
      .and_then(|message| message.lines().find(|line| !line.trim().is_empty()))
      .map(component::line::flatten);

    Some(Toast {
      actions: vec![ToastAction::Open(thread)],
      key: format!("toast-{thread}"),
      lifetime: Lifetime::BRIEF,
      line,
      status,
      title: component::line::flatten(&s.model.threads().get(&thread)?.title),
    })
  }

  pub(crate) fn waiting(s: &State, id: ApprovalId) -> Option<Toast> {
    let approval = s.model.approvals().get(&id)?;

    let thread = s.model.sessions().get(&approval.session)?.thread;

    let line = match component::approval::subject(s, approval) {
      Some(command) if approval.detail.kind == ToolKind::Execute => {
        let command = command.strip_prefix("Run ").unwrap_or(&command);

        format!("wants to run {}", component::line::flatten(command))
      }
      _ => component::line::flatten(&approval.title),
    };

    let allow = approval
      .options
      .iter()
      .find(|option| option.kind == ApprovalOptionKind::AllowOnce)
      .filter(|_| !State::asks(approval))
      .map(|option| ToastAction::Allow {
        approval: id,
        option: option.id.clone(),
      });

    Some(Toast {
      actions: allow
        .into_iter()
        .chain([ToastAction::Open(thread)])
        .collect(),
      key: format!("toast-{thread}"),
      lifetime: Lifetime::Until(id),
      line: Some(line),
      status: Status::NeedsYou,
      title: component::line::flatten(&s.model.threads().get(&thread)?.title),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(
      model: &mikage_protocol::State,
      event: &Event,
      expected: Option<(ThreadId, &str, &str)>,
    ) {
      assert_eq!(
        Alert::new(model, event),
        expected.map(|(thread, title, body)| Alert {
          body: body.into(),
          thread,
          title: title.into(),
        }),
      );
    }

    let mut model = mikage_protocol::State::default();

    let project = ProjectId::generate();

    let (parent, child) = (ThreadId::generate(), ThreadId::generate());

    let (session, other) = (SessionId::generate(), SessionId::generate());

    let (run, nested) = (RunId::generate(), RunId::generate());

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: parent,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/bar".into(),
      },
      Event::ThreadCreated {
        id: child,
        parent: Some(parent),
        pending: false,
        project,
        title: "baz".into(),
        worktree: "/bar".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        since: None,
        thread: parent,
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: other,
        native: None,
        since: None,
        thread: child,
      },
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      },
      Event::RunStarted {
        id: nested,
        prompt: "foo".into(),
        session: other,
      },
    ] {
      model.apply(&event).unwrap();
    }

    case(
      &model,
      &Event::ApprovalRequested {
        detail: ToolDetail::default(),
        id: ApprovalId::generate(),
        input: false,
        options: Vec::new(),
        session: other,
        title: "qux".into(),
      },
      Some((child, "baz", "Needs approval: qux")),
    );

    let completed = |id, stop_reason, text: &str| Event::RunCompleted {
      id,
      stop_reason,
      transcript: vec![Item::Message { text: text.into() }].into(),
    };

    case(
      &model,
      &completed(run, StopReason::EndTurn, "\nqux\nquux"),
      Some((parent, "bar", "qux")),
    );

    case(&model, &completed(run, StopReason::Cancelled, "qux"), None);

    case(&model, &completed(nested, StopReason::EndTurn, "qux"), None);

    case(
      &model,
      &Event::RunFailed {
        id: run,
        message: "qux".into(),
        transcript: Transcript::default(),
      },
      Some((parent, "bar", "Failed: qux")),
    );
  }
}
