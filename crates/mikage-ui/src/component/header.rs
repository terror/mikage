use super::*;

pub(crate) const HEIGHT: f32 = 48.0;

const WIDE: f32 = 900.0;

const WORKTREE: f32 = 640.0;

pub(crate) fn header(s: &State, theme: &Theme, width: f32, inset: f32) -> El {
  let p = theme.palette;

  let (project, thread) = match s.selection {
    Selection::Thread(thread) => (
      s.model.threads().get(&thread).map(|thread| thread.project),
      Some(thread),
    ),
    Selection::None | Selection::Project(_) => (s.hero(), None),
    Selection::Now => (None, None),
  };

  let mut crumb = row()
    .gap(space::SPACE_1_5)
    .center_y()
    .grow(1.0)
    .shrink()
    .min_w(0.0);

  if s.sidebar == Visibility::Hidden {
    crumb = crumb.child(
      icon_button::icon_button(
        theme,
        "show-sidebar",
        &glyph::SIDEBAR,
        28.0,
        "Show sidebar  ⌘B",
      )
      .mr(space::SPACE_1)
      .on_press(|s: &mut State| s.sidebar = Visibility::Shown),
    );
  }

  if let Some(project) = project.and_then(|id| s.model.projects().get(&id)) {
    crumb = if thread.is_some() {
      crumb
        .child(
          text(project.name.clone())
            .font(typography::UI)
            .color(p.ink_tertiary),
        )
        .child(text("/").font(typography::UI).color(p.ink_tertiary))
    } else {
      crumb.child(
        text(project.name.clone())
          .font(typography::UI_STRONG)
          .color(p.ink),
      )
    };
  }

  let mut chips = row().gap(space::SPACE_1_5).center_y();

  if s.selection == Selection::Now {
    crumb = crumb.child(text("Now").font(typography::UI_STRONG).color(p.ink));

    let board = s.board(unix_ms());

    let count =
      |lane: Lane| board.iter().filter(|(other, ..)| *other == lane).count();

    let parts = [
      (count(Lane::Working), "working"),
      (count(Lane::NeedsYou), "waiting"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .enumerate()
    .flat_map(|(index, (count, word))| {
      (index > 0)
        .then(|| text(" · ").font(typography::CAPTION).color(p.ink_tertiary))
        .into_iter()
        .chain([
          text(count.to_string())
            .font(typography::MONO_SM)
            .color(p.ink_secondary),
          text(format!(" {word}"))
            .font(typography::CAPTION)
            .color(p.ink_secondary),
        ])
    })
    .collect::<Vec<El>>();

    chips = chips.child(row().key("now-summary").center_y().children(parts));
  }

  if let Some(id) = thread
    && let Some(thread) = s.model.threads().get(&id)
  {
    crumb = crumb.child(
      text(thread.title.clone())
        .font(typography::UI_STRONG)
        .color(p.ink)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    );

    let worktree = thread
      .worktree
      .file_name()
      .unwrap_or(thread.worktree.as_str())
      .to_owned();

    if width >= WORKTREE {
      chips = chips.child(
        chip::chip(
          theme,
          Some(&glyph::BRANCH),
          worktree,
          typography::MONO_SM,
          p.ink_secondary,
        )
        .key("worktree")
        .h(24.0)
        .max_w(200.0)
        .help(thread.worktree.to_string()),
      );
    }

    if !thread.changes.is_empty() {
      let (additions, deletions) = inspector::totals(&thread.changes);

      let files = thread.changes.len();

      chips = chips.child(
        chip::chip(
          theme,
          None,
          format!("+{additions} −{deletions}"),
          typography::MONO_SM,
          p.ink_secondary,
        )
        .key("changes")
        .h(24.0)
        .fill(if s.inspector == Visibility::Shown {
          p.fill_selected
        } else {
          Color::TRANSPARENT
        })
        .help(if files == 1 {
          "1 changed file".to_owned()
        } else {
          format!("{files} changed files")
        })
        .on_press(|s: &mut State| s.inspect()),
      );
    }

    let harness = thread.harness.as_ref().map(ToString::to_string);

    if let Some(harness) = harness {
      let status = match Status::of_session(s, id) {
        Status::Unread => Status::Idle,
        status => status,
      };

      let word = match status {
        Status::Failed => "failed",
        Status::Idle | Status::Unread => "ended",
        Status::NeedsYou => "waiting",
        Status::Stopped => "stopped",
        Status::Unknown => "offline",
        Status::Working => "working",
      };

      chips = chips.child(
        row()
          .key("session")
          .h(24.0)
          .px(space::SPACE_2_5)
          .gap(space::SPACE_1_5)
          .center_y()
          .radius(radius::FULL)
          .label(word)
          .help(format!("This thread uses {harness}"))
          .children(
            (status != Status::Idle)
              .then(|| status_glyph::status_glyph(theme, status)),
          )
          .children((width >= WIDE).then(|| {
            text(word).font(typography::CAPTION).color(p.ink_secondary)
          })),
      );
    }
  }

  let mut bar = row()
    .key("titlebar")
    .w_full()
    .h(HEIGHT)
    .pl((inset + space::SPACE_2).max(space::SPACE_4))
    .pr(space::SPACE_4)
    .gap(space::SPACE_3)
    .center_y()
    .window_drag()
    .child(crumb)
    .child(chips);

  if thread.is_some() {
    bar = bar.child(
      hairline(p.line)
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .live_opacity(s.scrolled.smooth_with(motion::CSS_ENTER)),
    );
  }

  bar
}
