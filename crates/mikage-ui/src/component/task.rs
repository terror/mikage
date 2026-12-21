use super::*;

fn glyph(theme: &Theme, status: Status) -> El {
  let glyph = match status {
    Status::Idle => icon(&glyph::CHECK, 12.0).color(theme.palette.ink_tertiary),
    _ => status_glyph::status_glyph(theme, status),
  };

  el().size(16.0, 16.0).center().child(glyph)
}

fn label(s: &State, task: &Task) -> (Status, &'static str) {
  match task.state {
    TaskState::Cancelled => (Status::Stopped, "Stopped"),
    TaskState::Completed { .. } => (Status::Idle, "Done"),
    TaskState::Failed { .. } => (Status::Failed, "Failed"),
    TaskState::Running => match s.pending(task.child) {
      Some((_, approval)) if State::asks(approval) => {
        (Status::NeedsYou, "Needs input")
      }
      Some(_) => (Status::NeedsYou, "Needs approval"),
      None => (Status::Working, "Working"),
    },
  }
}

fn line(s: &State, theme: &Theme, key: String, task: &Task, now: i64) -> El {
  let p = theme.palette;

  let (status, word) = label(s, task);

  let child = task.child;

  let state = if status == Status::Working {
    text(line::flatten(s.action(task.run).unwrap_or(word)))
      .font(typography::BODY)
      .color(p.ink_tertiary)
      .truncate_fade()
      .shrink()
      .min_w(0.0)
  } else {
    text(word)
      .font(typography::BODY)
      .color(if status == Status::Failed {
        p.danger
      } else {
        p.ink_tertiary
      })
      .nowrap()
  };

  let elapsed = s.timings.get(&task.run).map(|timing| timing.elapsed(now));

  row()
    .key(key)
    .w_full()
    .h(work::ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .clip_y()
    .radius(radius::SM)
    .hover_fill(p.fill_hover)
    .help("Open subagent")
    .focusable(true)
    .keyboard_focus_only()
    .press_on_return()
    .child(glyph(theme, status))
    .child(
      row()
        .shrink()
        .min_w(0.0)
        .child(
          text(line::flatten(&task.title))
            .font(typography::BODY)
            .color(p.ink_secondary)
            .truncate_fade()
            .shrink()
            .min_w(0.0),
        )
        .child(
          text(" · ")
            .font(typography::BODY)
            .color(p.ink_tertiary)
            .nowrap(),
        )
        .child(state),
    )
    .child(el().grow(1.0))
    .children(elapsed.map(|elapsed| {
      text(elapsed.prose())
        .font(typography::MONO_SM)
        .color(p.ink_tertiary)
    }))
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
    .child(line(s, theme, format!("run-{run}/task"), task, now))
    .children((!body.is_empty()).then(|| {
      work::rail(
        theme,
        transcript::answer(
          s,
          theme,
          format!("run-{run}/task-result"),
          body,
          false,
          now,
        )
        .py(Block::INSET),
      )
    }))
}

pub(crate) fn tasks(s: &State, theme: &Theme, run: RunId, now: i64) -> Vec<El> {
  s.model
    .tasks()
    .iter()
    .filter(|(_, task)| task.parent_run == Some(run))
    .map(|(id, task)| line(s, theme, format!("task-{id}"), task, now))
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

    case(TaskState::Cancelled, (Status::Stopped, "Stopped"));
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
