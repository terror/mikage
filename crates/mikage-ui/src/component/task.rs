use super::*;

const LOGO: f32 = 12.0;

const MARK: f32 = 20.0;

fn label(s: &State, task: &Task) -> (Status, &'static str) {
  match task.outcome() {
    Some(TaskOutcome::Cancelled) => (Status::Stopped, "Cancelled"),
    Some(TaskOutcome::Completed { .. }) => (Status::Idle, "Done"),
    Some(TaskOutcome::Failed { .. }) => (Status::Failed, "Failed"),
    None => match Status::of_thread(s, task.child) {
      Status::NeedsYou => (Status::NeedsYou, "Waiting for you"),
      _ => (Status::Working, "Working"),
    },
  }
}

fn line(s: &State, theme: &Theme, key: String, task: &Task, now: i64) -> El {
  let p = theme.palette;

  let (status, word) = label(s, task);

  let child = task.child;

  let run = s.model.task_run(task).map_or(task.run, |(run, _)| run);

  let state = if status == Status::Working {
    text(line::flatten(s.action(run).unwrap_or(word)))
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

  let elapsed = s
    .model
    .runs()
    .get(&run)
    .and_then(|run| Elapsed::of(run, now));

  row()
    .key(key)
    .h(work::ROW)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::SM)
    .hover_fill(p.fill_hover)
    .help("Open the task's thread")
    .child(mark(s, theme, child, status))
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

fn mark(s: &State, theme: &Theme, thread: ThreadId, status: Status) -> El {
  let harness = s
    .model
    .threads()
    .get(&thread)
    .and_then(|thread| thread.harness.as_ref());

  el()
    .size(MARK, MARK)
    .center()
    .radius(radius::FULL)
    .fill(theme.palette.surface_raised)
    .children(
      harness.map(|harness| {
        brand::mark(theme, harness, LOGO).help(s.label(harness))
      }),
    )
    .child(ring(theme, status).absolute(0.0, 0.0))
}

pub(crate) fn body(task: &Task) -> &str {
  task
    .outcome()
    .and_then(TaskOutcome::text)
    .unwrap_or_default()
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
    .gap(space::SPACE_3)
    .child(line(s, theme, format!("run-{run}/task"), task, now))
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

fn ring(theme: &Theme, status: Status) -> El {
  let p = theme.palette;

  let middle = MARK / 2.0;

  let shape = Shape::new().view_box(MARK, MARK);

  let shape = match status {
    Status::Failed => shape.stroke_svg(
      &status_glyph::circle(middle, middle, middle - 0.75),
      1.5,
      LineCap::Round,
      p.danger,
    ),
    Status::NeedsYou => shape.stroke_svg(
      &status_glyph::circle(middle, middle, middle - 0.75),
      1.5,
      LineCap::Round,
      p.blush,
    ),
    Status::Working => shape.stroke_svg(
      &format!(
        "M{middle} 0.75A{radius} {radius} 0 1 1 0.75 {middle}",
        radius = middle - 0.75,
      ),
      1.5,
      LineCap::Round,
      p.ink,
    ),
    Status::Idle
    | Status::Limited
    | Status::Stopped
    | Status::Unknown
    | Status::Unread => shape.stroke_svg(
      &status_glyph::circle(middle, middle, middle - 0.5),
      1.0,
      LineCap::Round,
      p.line_strong,
    ),
  };

  let ring = canvas(shape).size(MARK, MARK);

  if status == Status::Working && !theme.reduced_motion {
    ring.looping(LoopSpec::rotation(motion::SPIN_PERIOD))
  } else {
    ring
  }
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
  use {
    super::*,
    mikage_protocol::{Delivery, TaskState},
  };

  #[test]
  fn label() {
    #[track_caller]
    fn case(state: TaskState, expected: (Status, &str)) {
      let s = State::new();

      assert_eq!(
        super::label(
          &s,
          &Task {
            child: ThreadId::generate(),
            parent: ThreadId::generate(),
            parent_run: None,
            run: RunId::generate(),
            state,
            title: "foo".into(),
          },
        ),
        expected,
      );
    }

    let ended = |outcome| TaskState::Ended {
      delivery: Delivery::Undelivered,
      outcome,
    };

    case(
      ended(TaskOutcome::Cancelled),
      (Status::Stopped, "Cancelled"),
    );
    case(
      ended(TaskOutcome::Completed {
        result: "foo".into(),
      }),
      (Status::Idle, "Done"),
    );
    case(
      ended(TaskOutcome::Failed {
        message: "foo".into(),
      }),
      (Status::Failed, "Failed"),
    );
    case(TaskState::Running, (Status::Working, "Working"));
  }
}
