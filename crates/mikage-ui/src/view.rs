use super::*;

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
  let t = tok::theme(cx.system_dark());

  row()
    .w_full()
    .h_full()
    .fill(t.bg)
    .child(sidebar(s, cx.titlebar_inset(), t))
    .child(main(s, t))
}

const TITLEBAR: f32 = 52.0;

fn approvals(s: &State, thread: ThreadId, t: Theme) -> El {
  let mut list = col().key("approvals").w_full().gap(8.0);

  for (id, approval) in s.model.pending_approvals() {
    if s.model.sessions()[&approval.session].thread != thread {
      continue;
    }

    let id = *id;

    let mut options = row().gap(8.0);

    for option in &approval.options {
      let response = ApprovalResponse::Selected {
        option: option.id.clone(),
      };

      options = options.child(button(
        &format!("approval-{id}-{}", option.id),
        &option.name,
        t,
        move |s: &mut State| s.resolve(id, response.clone()),
      ));
    }

    options = options.child(button(
      &format!("approval-{id}-decline"),
      "Decline",
      t,
      move |s: &mut State| s.resolve(id, ApprovalResponse::Declined),
    ));

    list = list.child(
      col()
        .key(format!("approval-{id}"))
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(t.card)
        .child(
          text(approval.title.clone())
            .font(type_::LABEL)
            .color(t.text),
        )
        .child(options),
    );
  }

  list
}

fn button(
  key: &str,
  label: &str,
  t: Theme,
  on_press: impl Fn(&mut State) + 'static,
) -> El {
  el()
    .key(key.to_owned())
    .h(28.0)
    .px(12.0)
    .center()
    .radius(8.0)
    .fill(t.control_off)
    .child(text(label.to_owned()).font(type_::LABEL).color(t.text))
    .on_press(on_press)
}

fn composer(s: &State, placeholder: &str, t: Theme) -> El {
  text_input(&s.composer, type_::BODY)
    .key("composer")
    .label("Prompt")
    .placeholder(placeholder.to_owned(), t.text_secondary)
    .color(t.text)
    .w_full()
    .min_h(44.0)
    .padding(12.0)
    .radius(10.0)
    .fill(t.card)
    .on_edit(|s: &mut State| &mut s.composer)
    .on_submit(|s: &mut State, _| s.submit())
}

fn harnesses(s: &State, t: Theme) -> El {
  let mut list = row().key("harnesses").gap(8.0);

  for harness in Harness::builtins() {
    let selected = harness.name == s.harness;

    let name = harness.name.clone();

    list = list.child(
      el()
        .key(format!("harness-{}", harness.name))
        .h(28.0)
        .px(12.0)
        .center()
        .radius(8.0)
        .fill(if selected { t.control_off } else { t.bg })
        .child(
          text(harness.name.to_string())
            .font(type_::LABEL)
            .color(if selected { t.text } else { t.text_secondary }),
        )
        .on_press(move |s: &mut State| s.harness = name.clone()),
    );
  }

  list
}

fn items(transcript: &Transcript, t: Theme) -> El {
  let mut list = col().w_full().gap(6.0);

  for item in transcript.items() {
    list = list.child(match item {
      Item::Message { text: message } => text(message.clone())
        .font(type_::BODY)
        .color(t.text)
        .wrap()
        .w_full(),
      Item::Thought { text: thought } => text(thought.clone())
        .font(type_::LABEL)
        .color(t.text_secondary)
        .wrap()
        .w_full(),
      Item::ToolCall { status, title, .. } => {
        let status = match status {
          ToolCallStatus::Completed => "done",
          ToolCallStatus::Failed => "failed",
          ToolCallStatus::InProgress => "running",
          ToolCallStatus::Pending => "pending",
        };

        row()
          .w_full()
          .gap(8.0)
          .child(
            text(title.clone())
              .font(type_::LABEL)
              .color(t.text_secondary)
              .truncate()
              .shrink(),
          )
          .child(text(status).font(type_::LABEL).color(t.text_secondary))
      }
    });
  }

  list
}

fn main(s: &State, t: Theme) -> El {
  let title = match s.selection {
    Selection::None => String::new(),
    Selection::Project(project) => s
      .model
      .projects()
      .get(&project)
      .map_or_else(String::new, |project| project.name.clone()),
    Selection::Thread(thread) => s
      .model
      .threads()
      .get(&thread)
      .map_or_else(String::new, |thread| thread.title.clone()),
  };

  let body = match s.selection {
    Selection::None => col().w_full().grow(1.0).center().child(
      text("Open a project to start a thread")
        .font(type_::BODY)
        .color(t.text_secondary),
    ),
    Selection::Project(project) => {
      let name = s
        .model
        .projects()
        .get(&project)
        .map_or_else(String::new, |project| project.name.clone());

      col()
        .w_full()
        .grow(1.0)
        .gap(12.0)
        .child(el().grow(1.0))
        .child(harnesses(s, t))
        .child(composer(s, &format!("Describe a task in {name}"), t))
    }
    Selection::Thread(thread) => thread_view(s, thread, t),
  };

  let mut main = col()
    .key("main")
    .grow(1.0)
    .shrink()
    .h_full()
    .min_h(0.0)
    .px(16.0)
    .pb(16.0)
    .gap(12.0)
    .child(
      row()
        .key("titlebar")
        .w_full()
        .h(TITLEBAR)
        .center_y()
        .window_drag()
        .child(text(title).font(type_::TITLE).color(t.text).truncate()),
    );

  if let Some(error) = &s.error {
    main = main.child(
      row()
        .key("error")
        .w_full()
        .padding(8.0)
        .radius(8.0)
        .fill(t.card)
        .child(
          text(error.clone())
            .font(type_::LABEL)
            .color(t.text)
            .wrap()
            .w_full(),
        ),
    );
  }

  main.child(body)
}

fn sidebar(s: &State, inset: f32, t: Theme) -> El {
  let mut projects = col().key("projects").w_full().gap(4.0);

  let mut sorted = s.model.projects().iter().collect::<Vec<_>>();

  sorted.sort_by(|a, b| a.1.name.cmp(&b.1.name));

  for (id, project) in sorted {
    let id = *id;

    let selected = s.selection == Selection::Project(id);

    projects = projects.child(
      text(project.name.clone())
        .key(format!("project-{id}"))
        .font(type_::LABEL)
        .color(if selected { t.text } else { t.text_secondary })
        .py(4.0)
        .truncate()
        .on_press(move |s: &mut State| s.selection = Selection::Project(id)),
    );

    for (thread_id, thread) in s.model.threads() {
      if thread.project != id {
        continue;
      }

      let thread_id = *thread_id;

      let selected = s.selection == Selection::Thread(thread_id);

      projects = projects.child(
        text(thread.title.clone())
          .key(format!("thread-{thread_id}"))
          .font(type_::LABEL)
          .color(if selected { t.text } else { t.text_secondary })
          .pl(12.0)
          .py(2.0)
          .truncate()
          .on_press(move |s: &mut State| {
            s.selection = Selection::Thread(thread_id);
          }),
      );
    }
  }

  let status = if s.connection.is_some() {
    "connected"
  } else {
    "connecting…"
  };

  col()
    .key("sidebar")
    .w(260.0)
    .h_full()
    .min_h(0.0)
    .px(16.0)
    .pb(16.0)
    .gap(12.0)
    .fill(t.card)
    .child(
      row()
        .key("sidebar-titlebar")
        .w_full()
        .h(TITLEBAR)
        .pl((inset - 16.0).max(0.0))
        .center_y()
        .justify_between()
        .window_drag()
        .child(logo::logo(22.0, t.text, t.card))
        .child(text(status).font(type_::LABEL).color(t.text_secondary)),
    )
    .child(
      projects
        .scroll(ScrollSpec {
          stick_bottom: false,
        })
        .grow(1.0)
        .shrink()
        .min_h(0.0),
    )
    .child(
      text_input(&s.path, type_::LABEL)
        .key("path")
        .label("Project path")
        .placeholder("Open project at path", t.text_secondary)
        .color(t.text)
        .w_full()
        .h(32.0)
        .padding(8.0)
        .radius(8.0)
        .fill(t.bg)
        .on_edit(|s: &mut State| &mut s.path)
        .on_submit(|s: &mut State, _| s.open_project()),
    )
}

fn thread_view(s: &State, thread: ThreadId, t: Theme) -> El {
  let running = s
    .model
    .runs()
    .iter()
    .find(|(_, run)| {
      run.state == RunState::Running
        && s.model.sessions()[&run.session].thread == thread
    })
    .map(|(id, _)| *id);

  let mut transcript = col().key("transcript").w_full().gap(16.0);

  for (id, run) in s.model.runs() {
    if s.model.sessions()[&run.session].thread != thread {
      continue;
    }

    let (transcript_, status) = match &run.state {
      RunState::Completed { stop_reason } => {
        (&run.transcript, format!("{stop_reason:?}"))
      }
      RunState::Failed { message } => {
        (&run.transcript, format!("failed: {message}"))
      }
      RunState::Running => (
        s.streams.get(&run.session).unwrap_or(&run.transcript),
        "running…".into(),
      ),
    };

    transcript = transcript.child(
      col()
        .key(format!("run-{id}"))
        .w_full()
        .gap(8.0)
        .child(
          col()
            .w_full()
            .padding(12.0)
            .radius(10.0)
            .fill(t.card)
            .child(
              text(run.prompt.clone())
                .font(type_::BODY)
                .color(t.text)
                .wrap()
                .w_full(),
            ),
        )
        .child(items(transcript_, t))
        .child(text(status).font(type_::LABEL).color(t.text_secondary)),
    );
  }

  col()
    .w_full()
    .grow(1.0)
    .shrink()
    .min_h(0.0)
    .gap(12.0)
    .child(
      transcript
        .scroll(ScrollSpec::stick_bottom())
        .grow(1.0)
        .shrink()
        .min_h(0.0),
    )
    .child(approvals(s, thread, t))
    .child(
      row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(composer(s, "Send a follow-up", t).grow(1.0).shrink())
        .children(running.map(|run| {
          button("stop", "Stop", t, move |s: &mut State| s.cancel(run))
        })),
    )
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    rune::{Env, Runtime},
  };

  #[test]
  fn select_harness() {
    let mut state = State::new();

    state.selection = Selection::Project(ProjectId::generate());

    let mut runtime = Runtime::new(
      state,
      view,
      (1100.0, 720.0),
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.frame(0.0);

    let (x, y) = runtime.find("harness-codex").unwrap();

    runtime.pointer_down(x, y);

    runtime.pointer_up(x, y);

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.harness, "codex".parse().unwrap());
  }

  #[test]
  fn select_thread() {
    let mut state = State::new();

    scene::demo(&mut state);

    let Selection::Thread(thread) = state.selection else {
      panic!("expected thread selection");
    };

    state.selection = Selection::None;

    let mut runtime = Runtime::new(
      state,
      view,
      (1100.0, 720.0),
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.frame(0.0);

    let (x, y) = runtime.find(&format!("thread-{thread}")).unwrap();

    runtime.pointer_down(x, y);

    runtime.pointer_up(x, y);

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.selection, Selection::Thread(thread));
  }
}
