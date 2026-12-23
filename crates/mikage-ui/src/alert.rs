use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Alert {
  pub(crate) body: String,
  pub(crate) sound: Sound,
  pub(crate) thread: ThreadId,
  pub(crate) title: String,
}

impl Alert {
  const BODY: usize = 140;

  pub(crate) fn new(
    model: &mikage_protocol::State,
    event: &Event,
  ) -> Option<Self> {
    let (thread, sound, body) = match event {
      Event::ApprovalRequested {
        input,
        session,
        title,
        ..
      } => (
        model.sessions().get(session)?.thread,
        Sound::Input,
        if *input {
          format!("Input needed: {title}")
        } else {
          format!("Needs approval: {title}")
        },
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
          Sound::Completion,
          answer.chars().take(Self::BODY).collect(),
        )
      }
      Event::RunFailed { id, message, .. } => (
        Self::root(model, *id)?,
        Sound::Input,
        format!("Failed: {message}"),
      ),
      Event::RunLimited { id, message, .. } => (
        Self::root(model, *id)?,
        Sound::Input,
        format!("Usage limit reached: {message}"),
      ),
      _ => return None,
    };

    Some(Self {
      body,
      sound,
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

    let data = model.threads().get(&thread)?;

    (data.parent.is_none() || data.side_chat()).then_some(thread)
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
      expected: Option<(ThreadId, &str, &str, Sound)>,
    ) {
      assert_eq!(
        Alert::new(model, event),
        expected.map(|(thread, title, body, sound)| Alert {
          body: body.into(),
          sound,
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

    let requested = |input| Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: ApprovalId::generate(),
      input,
      options: Vec::new(),
      session: other,
      title: "qux".into(),
    };

    case(
      &model,
      &requested(false),
      Some((child, "baz", "Needs approval: qux", Sound::Input)),
    );

    case(
      &model,
      &requested(true),
      Some((child, "baz", "Input needed: qux", Sound::Input)),
    );

    let completed = |id, stop_reason, text: &str| Event::RunCompleted {
      id,
      stop_reason,
      transcript: vec![Item::Message { text: text.into() }].into(),
    };

    case(
      &model,
      &completed(run, StopReason::EndTurn, "\nqux\nquux"),
      Some((parent, "bar", "qux", Sound::Completion)),
    );

    case(&model, &completed(run, StopReason::Cancelled, "qux"), None);

    case(&model, &completed(nested, StopReason::EndTurn, "qux"), None);

    let (side, asked) = (ThreadId::generate(), RunId::generate());

    for event in [
      Event::ThreadCreated {
        id: side,
        parent: Some(parent),
        pending: false,
        project,
        title: "baz".into(),
        worktree: "/bar".into(),
      },
      Event::SideChatStarted { id: side },
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: asked,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread: side,
      },
    ] {
      model.apply(&event).unwrap();
    }

    case(
      &model,
      &completed(asked, StopReason::EndTurn, "qux"),
      Some((side, "baz", "qux", Sound::Completion)),
    );

    case(
      &model,
      &Event::RunFailed {
        id: run,
        message: "qux".into(),
        transcript: Transcript::default(),
      },
      Some((parent, "bar", "Failed: qux", Sound::Input)),
    );
  }
}
