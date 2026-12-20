use super::*;

fn label(s: &State, task: &Task) -> (Status, &'static str) {
  match task.state {
    TaskState::Cancelled => (Status::Stopped, "Cancelled"),
    TaskState::Completed { .. } => (Status::Idle, "Done"),
    TaskState::Failed { .. } => (Status::Failed, "Failed"),
    TaskState::Running => match Status::of_thread(s, task.child) {
      Status::NeedsYou => (Status::NeedsYou, "Waiting for you"),
      _ => (Status::Working, "Working"),
    },
  }
}

fn line(s: &State, theme: &Theme, key: String, task: &Task) -> El {
  let p = theme.palette;

  let (status, word) = label(s, task);

  let child = task.child;

  row()
    .key(key)
    .h(work::ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .radius(radius::SM)
    .hover_fill(p.fill_hover)
    .help("Open the task's thread")
    .child(
      el()
        .size(16.0, 16.0)
        .center()
        .child(status_glyph::status_glyph(theme, status)),
    )
    .child(
      text(format!("{} · {word}", line::flatten(&task.title)))
        .font(typography::UI)
        .color(p.ink_secondary)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    )
    .on_press(move |s: &mut State| s.select(Selection::Thread(child)))
}

pub(crate) fn body(task: &Task) -> &str {
  match &task.state {
    TaskState::Cancelled | TaskState::Running => "",
    TaskState::Completed { result } => result,
    TaskState::Failed { message } => message,
  }
}

pub(crate) fn result(
  s: &State,
  theme: &Theme,
  run: RunId,
  task: &Task,
  now: i64,
) -> El {
  let body = body(task);

  col()
    .w_full()
    .gap(space::SPACE_2)
    .child(line(s, theme, format!("run-{run}/task"), task))
    .children((!body.is_empty()).then(|| {
      transcript::answer(
        s,
        theme,
        format!("run-{run}/task-result"),
        body,
        false,
        now,
      )
    }))
}

pub(crate) fn tasks(s: &State, theme: &Theme, run: RunId) -> Vec<El> {
  s.model
    .tasks()
    .iter()
    .filter(|(_, task)| task.parent_run == Some(run))
    .map(|(id, task)| line(s, theme, format!("task-{id}"), task))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn label() {
    #[track_caller]
    fn case(state: TaskState, expected: (Status, &str)) {
      let s = State::new();

      assert_eq!(
        super::label(
          &s,
          &Task {
            acknowledged: false,
            child: ThreadId::generate(),
            parent: ThreadId::generate(),
            parent_run: None,
            run: RunId::generate(),
            state,
            title: "foo".into(),
            wake: None,
          },
        ),
        expected,
      );
    }

    case(TaskState::Cancelled, (Status::Stopped, "Cancelled"));
    case(
      TaskState::Completed {
        result: "foo".into(),
      },
      (Status::Idle, "Done"),
    );
    case(
      TaskState::Failed {
        message: "foo".into(),
      },
      (Status::Failed, "Failed"),
    );
    case(TaskState::Running, (Status::Working, "Working"));
  }
}
