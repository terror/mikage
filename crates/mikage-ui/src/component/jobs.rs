use super::*;

pub(crate) struct Jobs<'a>(Vec<&'a Job>);

impl<'a> Jobs<'a> {
  fn icon(&self) -> &'static Icon {
    if self.0.iter().all(|job| job.kind == JobKind::Command) {
      &glyph::TERMINAL
    } else {
      &glyph::CIRCLE_DASHED
    }
  }

  pub(crate) fn new(jobs: &'a [Job]) -> Self {
    let mut jobs = jobs.iter().collect::<Vec<&Job>>();

    jobs.sort_by_key(|job| (Self::rank(job.kind), job.started));

    Self(jobs)
  }

  fn rank(kind: JobKind) -> usize {
    match kind {
      JobKind::Subagent => 0,
      JobKind::Command => 1,
      JobKind::Other => 2,
    }
  }

  fn stop(s: &State, theme: &Theme, session: SessionId) -> Option<El> {
    let thread = s.model.sessions().get(&session)?.thread;

    if s.running(thread).is_some() {
      return None;
    }

    if s.ending.contains(&session) {
      return Some(
        text("Stopping…")
          .font(typography::LABEL)
          .color(theme.palette.ink_tertiary)
          .px(space::SPACE_2_5),
      );
    }

    Some(
      Button::new(format!("session-{session}/jobs/stop"), "Stop")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .on_press(move |s: &mut State| s.end(session)),
    )
  }

  fn title(&self) -> String {
    if let [job] = self.0.as_slice() {
      return format!("Running · {}", job.title);
    }

    let counts = [
      (JobKind::Subagent, "subagent", "subagents"),
      (JobKind::Command, "command", "commands"),
      (JobKind::Other, "task", "tasks"),
    ]
    .into_iter()
    .filter_map(|(kind, one, many)| {
      let n = self.0.iter().filter(|job| job.kind == kind).count();

      (n > 0).then(|| Count::new(n, one, many).to_string())
    })
    .collect::<Vec<String>>();

    format!("Running {}", List(counts))
  }

  pub(crate) fn view(
    &self,
    s: &State,
    theme: &Theme,
    session: SessionId,
    now: i64,
  ) -> El {
    let p = theme.palette;

    let key = format!("session-{session}/jobs");

    let single = match self.0.as_slice() {
      [job] => Some(*job),
      _ => None,
    };

    let open = single.is_none() && s.expanded.contains(&key);

    let title = self.title();

    let label = text(line::flatten(&title))
      .font(typography::BODY)
      .color(p.ink_secondary)
      .help(title);

    let toggle = key.clone();

    let line = row()
      .key(key.clone())
      .w_full()
      .h(work::ROW)
      .gap(space::SPACE_1_5)
      .center_y()
      .child(work::lane(self.icon(), p.ink_tertiary))
      .child(if single.is_some() {
        label.truncate_fade().shrink().min_w(0.0)
      } else {
        label
      })
      .children(single.is_none().then(|| {
        text(
          self
            .0
            .iter()
            .map(|job| line::flatten(&job.title))
            .collect::<Vec<String>>()
            .join(", "),
        )
        .font(typography::BODY)
        .color(p.ink_tertiary)
        .truncate_fade()
        .shrink()
        .min_w(0.0)
      }))
      .children(single.and_then(|job| elapsed(theme, job, now)))
      .children(single.is_none().then(|| {
        Button::new(
          format!("{key}/details"),
          if open { "Hide" } else { "Details" },
        )
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .expanded(open)
        .on_press(move |s: &mut State| s.toggle(&toggle))
      }))
      .children(Self::stop(s, theme, session));

    col().w_full().child(line).children(open.then(|| {
      work::rail(
        theme,
        col().w_full().children(self.0.iter().map(|job| {
          row()
            .key(format!("{key}/{}", job.id))
            .w_full()
            .h(work::ROW)
            .gap(space::SPACE_1_5)
            .center_y()
            .child(
              text(line::flatten(&job.title))
                .font(typography::BODY)
                .color(p.ink_secondary)
                .truncate_fade()
                .shrink()
                .min_w(0.0)
                .help(job.title.clone()),
            )
            .children(elapsed(theme, job, now))
        })),
      )
    }))
  }
}

fn elapsed(theme: &Theme, job: &Job, now: i64) -> Option<El> {
  let started = job.started?;

  Some(
    text(Elapsed::between(started.into(), now).prose())
      .font(typography::BODY)
      .color(theme.palette.ink_tertiary),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn title() {
    #[track_caller]
    fn case(kinds: &[JobKind], expected: &str) {
      let jobs = kinds
        .iter()
        .map(|kind| Job {
          id: "foo".into(),
          kind: *kind,
          started: None,
          title: "bar".into(),
        })
        .collect::<Vec<Job>>();

      assert_eq!(Jobs::new(&jobs).title(), expected);
    }

    case(&[JobKind::Command], "Running · bar");
    case(&[JobKind::Command, JobKind::Command], "Running 2 commands");
    case(
      &[JobKind::Command, JobKind::Subagent, JobKind::Command],
      "Running 1 subagent and 2 commands",
    );
    case(
      &[JobKind::Command, JobKind::Subagent, JobKind::Other],
      "Running 1 subagent, 1 command, and 1 task",
    );
  }
}
