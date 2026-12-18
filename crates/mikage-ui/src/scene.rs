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
      stop_reason: StopReason::EndTurn,
      transcript: vec![
        Item::Thought {
          text: "The project has no README yet.".into(),
        },
        Item::ToolCall {
          id: "foo".into(),
          status: ToolCallStatus::Completed,
          title: "Write README.md".into(),
        },
        Item::Message {
          text: "I added README.md with a short description and usage.".into(),
        },
      ]
      .into(),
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

  s.streams.insert(
    session,
    vec![Item::Message {
      text: "Adding a CC0 license".into(),
    }]
    .into(),
  );

  s.selection = Selection::Thread(thread);
}
