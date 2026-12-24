use super::*;

pub(crate) fn approval(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.approval));
}

fn ask(s: &mut State, input: bool, options: Vec<ApprovalOption>) {
  approval(s);

  let (id, approval) = s.pending(s.thread().unwrap()).unwrap();

  let session = approval.session;

  apply(
    s,
    &Event::ApprovalResolved {
      id,
      response: ApprovalResponse::Declined,
    },
  );

  apply(
    s,
    &Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: ApprovalId::generate(),
      input,
      options,
      session,
      title: "Which port should the reconnect test listen on?".into(),
    },
  );
}

pub(crate) fn question(s: &mut State) {
  ask(
    s,
    false,
    [
      ("0", "Any free port"),
      ("7272", "7272"),
      ("reserved", "A reserved port outside the ephemeral range"),
    ]
    .into_iter()
    .map(|(id, name)| ApprovalOption {
      id: id.into(),
      kind: ApprovalOptionKind::Other,
      name: name.into(),
    })
    .collect(),
  );
}

pub(crate) fn question_answered(s: &mut State) {
  question(s);

  let (id, _) = s.question(s.thread().unwrap()).unwrap();

  apply(
    s,
    &Event::ApprovalResolved {
      id,
      response: ApprovalResponse::Selected {
        option: "7272".into(),
      },
    },
  );
}

pub(crate) fn question_input(s: &mut State) {
  ask(s, true, Vec::new());
}

pub(crate) fn receipts(s: &mut State) {
  demo(s);

  let thread = titled(s, "Write release notes");

  let session = session(s, thread);

  s.select(Selection::Thread(thread));

  let run = Turn::new(
    session,
    "Clear the stale build, add the date to the notes, then publish them.",
    3 * MINUTE,
  )
  .play(s, unix_ms());

  let selected = |option: &str| {
    Some(ApprovalResponse::Selected {
      option: option.into(),
    })
  };

  let command =
    |command: &str| (ToolKind::Execute, json!({"command": command}));

  let steps = [
    (
      tool(ToolCallStatus::Completed, "Run cargo test"),
      "Clear the stale build",
      command("rm -rf target/debug"),
      demo::script::approvals(),
      selected("allow"),
    ),
    (
      tool(ToolCallStatus::Completed, "Read NOTES.md"),
      "Edit NOTES.md",
      (ToolKind::Edit, json!({"file_path": "NOTES.md"})),
      demo::script::approvals(),
      selected("always"),
    ),
    (
      tool(ToolCallStatus::Completed, "Edit NOTES.md"),
      "Which date should the notes carry?",
      (ToolKind::Other, json!({})),
      ["Today", "The day of the tag"]
        .into_iter()
        .map(|name| ApprovalOption {
          id: name.into(),
          kind: ApprovalOptionKind::Other,
          name: name.into(),
        })
        .collect(),
      selected("The day of the tag"),
    ),
    (
      tool(ToolCallStatus::Completed, "Run git tag"),
      "Publish the tag",
      command("git push --force origin v0.1.0"),
      demo::script::approvals(),
      selected(demo::script::REJECT),
    ),
    (
      tool(ToolCallStatus::Completed, "Run gh release list"),
      "Publish the notes",
      command("gh release create v0.1.0 --notes-file NOTES.md"),
      demo::script::approvals(),
      None,
    ),
  ];

  let mut items = Vec::new();

  for (item, title, (kind, input), options, response) in steps {
    apply(
      s,
      &Event::ItemUpdated {
        index: items.len(),
        item: item.clone(),
        run,
      },
    );

    items.push(item);

    let id = ApprovalId::generate();

    apply(
      s,
      &Event::ApprovalRequested {
        detail: ToolDetail {
          input: Some(input.to_string()),
          kind,
          ..ToolDetail::default()
        },
        id,
        input: false,
        options,
        session,
        title: title.into(),
      },
    );

    if let Some(response) = response {
      apply(s, &Event::ApprovalResolved { id, response });
    }

    if items.len() == 1 {
      s.expanded.insert(format!("approval-{id}/asked"));
    }
  }

  items.push(message(
    "The notes carry the tag's date. I left the tag and the release for you.",
  ));

  apply_at(
    s,
    &Event::RunCompleted {
      id: run,
      stop_reason: StopReason::EndTurn,
      transcript: items.into(),
    },
    unix_ms() - 2 * MINUTE,
  );

  s.expanded.insert(format!("run-{run}/fold"));

  s.expanded.insert(format!("run-{run}/group-0"));
}
