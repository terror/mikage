use super::*;

pub(crate) fn demo(s: &mut State) {
  let project = ProjectId::generate();

  let thread = ThreadId::generate();

  let session = SessionId::generate();

  let first = RunId::generate();

  let second = RunId::generate();

  let events = [
    Event::ProjectCreated {
      id: project,
      name: "mikage".into(),
      root: "/src/mikage".into(),
    },
    Event::ThreadCreated {
      id: thread,
      project,
      title: "Add a README".into(),
      worktree: "/data/worktrees/foo".into(),
    },
    Event::SessionStarted {
      harness: HARNESS.parse().unwrap(),
      id: session,
      thread,
    },
    Event::RunStarted {
      id: first,
      prompt: "Add a README describing the project".into(),
      session,
    },
    Event::RunCompleted {
      id: first,
      response: "I added README.md with a short description and usage.".into(),
      stop_reason: StopReason::EndTurn,
    },
    Event::RunStarted {
      id: second,
      prompt: "Also add a license".into(),
      session,
    },
    Event::ApprovalRequested {
      id: ApprovalId::generate(),
      options: vec![
        ApprovalOption {
          id: "allow".into(),
          kind: ApprovalOptionKind::AllowOnce,
          name: "Allow once".into(),
        },
        ApprovalOption {
          id: "always".into(),
          kind: ApprovalOptionKind::AllowAlways,
          name: "Always allow".into(),
        },
      ],
      session,
      title: "Write LICENSE".into(),
    },
  ];

  for event in events {
    s.model.apply(&event).unwrap();
  }

  s.streams.insert(session, "Adding a CC0 license".into());

  s.selection = Selection::Thread(thread);
}
