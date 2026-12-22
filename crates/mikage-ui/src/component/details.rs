use super::*;

const FULL: f64 = 90.0;

pub(crate) const WIDTH: f32 = 280.0;

fn item(theme: &Theme, key: &str, glyph: &'static Icon, label: El) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .h(32.0)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_2_5)
    .center_y()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(icon(glyph, 16.0).color(p.ink_secondary))
    .child(label.grow(1.0).shrink().min_w(0.0))
}

fn commit(s: &State, theme: &Theme, thread: &Thread) -> Vec<El> {
  let p = theme.palette;

  let phase = match &thread.commit {
    Some(CommitState::Committing { phase, .. }) => Some(*phase),
    Some(CommitState::Committed { .. } | CommitState::Failed { .. }) | None => {
      None
    }
  };

  let committed = matches!(thread.commit, Some(CommitState::Committed { .. }));

  let pushed = matches!(
    thread.commit,
    Some(CommitState::Committed { pushed: true, .. }),
  );

  let push = thread.remote.is_some();

  let pr = push && thread.pull_request.is_none();

  let uncommitted = thread.uncommitted && phase.is_none();

  let (label, press): (&str, Option<fn(&mut State)>) = match phase {
    Some(phase) => (phase_label(phase), None),
    None if uncommitted && pr => (
      "Commit, push & PR",
      Some(|s: &mut State| s.commit(None, Publish::PullRequest)),
    ),
    None if uncommitted && push => (
      "Commit & push",
      Some(|s: &mut State| s.commit(None, Publish::Push)),
    ),
    None if uncommitted => (
      "Commit",
      Some(|s: &mut State| s.commit(None, Publish::Commit)),
    ),
    None if pr && committed => (
      "Create PR",
      Some(|s: &mut State| s.commit(None, Publish::PullRequest)),
    ),
    None if push && !pr && !pushed => {
      ("Push", Some(|s: &mut State| s.commit(None, Publish::Push)))
    }
    None => ("Commit", None),
  };

  let menu = PopupMenu::new()
    .item(PopupItem::new("commit", "Commit…").enabled(uncommitted));

  let menu = if !push {
    menu
  } else if thread.uncommitted {
    menu.item(PopupItem::new("compose", "Commit & push…").enabled(uncommitted))
  } else {
    menu.item(PopupItem::new("push", "Push").enabled(phase.is_none()))
  };

  let menu = if pr {
    menu.item(PopupItem::new("pr", "Create PR").enabled(phase.is_none()))
  } else {
    menu
  };

  let action = item(
    theme,
    "details-commit",
    &glyph::COMMIT,
    text(label)
      .font(typography::UI_STRONG)
      .color(if press.is_some() {
        p.ink.alpha(0.8)
      } else {
        p.ink_tertiary
      })
      .truncate_fade(),
  )
  .grow(1.0)
  .shrink()
  .min_w(0.0)
  .corners([radius::MD, 0.0, 0.0, radius::MD]);

  let action = match (press, phase) {
    (Some(press), _) => action.on_press(press),
    (None, Some(_)) => action.help("Git action in progress."),
    (None, None) => {
      action.help("Worktree is clean. Make changes before committing.")
    }
  };

  let options = el()
    .key("details-commit-options")
    .size(32.0, 32.0)
    .center()
    .corners([0.0, radius::MD, radius::MD, 0.0])
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label("Git action options")
    .help("Git action options")
    .child(
      icon(&glyph::CHEVRON, 12.0)
        .color(p.ink_tertiary)
        .rotate(FRAC_PI_2),
    )
    .on_press(move |_: &mut State, tx: &mut Tx| {
      tx.popup_menu(
        menu.clone(),
        "details-commit-options",
        |s: &mut State, picked, tx: &mut Tx| {
          let publish = match picked.map(ToString::to_string).as_deref() {
            Some("commit") => Publish::Commit,
            Some("compose") => Publish::Push,
            Some("push") => {
              s.commit(None, Publish::Push);
              return;
            }
            Some("pr") => {
              s.commit(None, Publish::PullRequest);
              return;
            }
            _ => return,
          };

          s.compose_commit(publish);

          tx.focus_when_shown("commit-message", false);
        },
      );
    });

  let message = match &s.popover {
    Some(Popover::Commit { message, .. }) => Some(message),
    Some(Popover::Permissions | Popover::Picker(_)) | None => None,
  };

  let field = message.map(|message| {
    row()
      .w_full()
      .h(32.0)
      .px(space::SPACE_2_5)
      .center_y()
      .radius(radius::MD)
      .fill(p.fill_hover)
      .focus_within_ring(0.5, -0.5, p.focus)
      .child(
        text_input(message, typography::UI)
          .key("commit-message")
          .label("Commit message")
          .placeholder("Leave empty to auto-generate", p.ink_tertiary)
          .color(p.ink)
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .on_edit_opt(|s: &mut State| match &mut s.popover {
            Some(Popover::Commit { message, .. }) => Some(message),
            Some(Popover::Permissions | Popover::Picker(_)) | None => None,
          })
          .on_submit(|s: &mut State, _| s.submit_commit()),
      )
  });

  let failure = match &thread.commit {
    Some(CommitState::Failed { message }) => Some(
      text(message.clone())
        .key("details-commit-failure")
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .wrap()
        .w_full()
        .px(space::SPACE_2_5)
        .py(space::SPACE_1),
    ),
    Some(CommitState::Committed { .. } | CommitState::Committing { .. })
    | None => None,
  };

  let pull_request = thread.pull_request.clone().map(|pull_request| {
    item(
      theme,
      "details-pull-request",
      &glyph::PULL_REQUEST,
      row()
        .gap(space::SPACE_1_5)
        .center_y()
        .child(
          text(format!("#{}", pull_request.number))
            .font(typography::UI_STRONG)
            .color(p.ink.alpha(0.8)),
        )
        .child(
          text(pull_request.title)
            .font(typography::UI)
            .color(p.ink_secondary)
            .truncate_fade()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        ),
    )
    .w_full()
    .help("Open pull request")
    .on_press(move |_: &mut State, tx: &mut Tx| {
      tx.open_url(&pull_request.url).ok();
    })
  });

  [
    pull_request,
    Some(row().w_full().child(action).child(options)),
    field,
    failure,
  ]
  .into_iter()
  .flatten()
  .collect()
}

pub(crate) fn details(s: &State, theme: &Theme, thread: &Thread) -> El {
  let p = theme.palette;

  let strong = p.ink.alpha(0.8);

  let worktree = thread.worktree.clone();

  let folder = thread
    .worktree
    .file_name()
    .unwrap_or(thread.worktree.as_str())
    .to_owned();

  let workspace = item(
    theme,
    "details-worktree",
    &glyph::FOLDER,
    text(folder)
      .font(typography::UI_STRONG)
      .color(p.ink_secondary)
      .truncate_middle(),
  )
  .w_full()
  .help("Reveal in Finder")
  .on_press({
    let worktree = worktree.clone();
    move |_: &mut State, tx: &mut Tx| {
      tx.reveal_path(&worktree).ok();
    }
  });

  let editor = s.editor().map(|editor| {
    let menu = s.editors.iter().fold(PopupMenu::new(), |menu, editor| {
      menu.item(PopupItem::new(editor.name, editor.name))
    });

    row()
      .w_full()
      .child(
        item(
          theme,
          "details-editor",
          &glyph::PENCIL,
          text(format!("Open in {}", editor.name))
            .font(typography::UI_STRONG)
            .color(strong)
            .truncate_fade(),
        )
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .corners([radius::MD, 0.0, 0.0, radius::MD])
        .on_press({
          let worktree = worktree.clone();
          move |_: &mut State| editor.open(&worktree)
        }),
      )
      .child(
        el()
          .key("details-editors")
          .size(32.0, 32.0)
          .center()
          .corners([0.0, radius::MD, radius::MD, 0.0])
          .hover_fill(p.fill_hover)
          .press_fill(p.fill_press)
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .label("Choose editor")
          .help("Choose editor")
          .child(
            icon(&glyph::CHEVRON, 12.0)
              .color(p.ink_tertiary)
              .rotate(FRAC_PI_2),
          )
          .on_press(move |_: &mut State, tx: &mut Tx| {
            tx.popup_menu(
              menu.clone(),
              "details-editors",
              |s: &mut State, picked, _| {
                if let Some(editor) = picked {
                  s.preferences.editor = Some(editor.to_string());
                }
              },
            );
          }),
      )
  });

  let branch = thread.branch.clone().map(|branch| {
    item(
      theme,
      "details-branch",
      &glyph::BRANCH,
      text(branch.clone())
        .font(typography::UI_STRONG)
        .color(strong)
        .truncate_middle(),
    )
    .w_full()
    .help("Copy branch name")
    .on_press(move |_: &mut State, tx: &mut Tx| tx.copy(branch.clone()))
  });

  let commit = if thread.worktree_state == WorktreeState::Ready {
    commit(s, theme, thread)
  } else {
    Vec::new()
  };

  let (additions, deletions) = inspector::totals(&thread.changes);

  let state = if thread.uncommitted || thread.changes.is_empty() {
    "Uncommitted"
  } else {
    "Committed"
  };

  let changes = item(
    theme,
    "details-changes",
    &glyph::FILE,
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(text("Changes").font(typography::UI_STRONG).color(strong))
      .child(
        text(state)
          .font(typography::UI)
          .color(p.ink_secondary)
          .truncate_fade()
          .grow(1.0)
          .shrink()
          .min_w(0.0),
      )
      .child(
        text(format!("+{additions}"))
          .font(typography::UI_STRONG)
          .color(p.diff_add),
      )
      .child(
        text(format!("−{deletions}"))
          .font(typography::UI_STRONG)
          .color(p.ink_secondary),
      ),
  )
  .w_full()
  .fill(if s.preferences.inspector == Visibility::Shown {
    p.fill_selected
  } else {
    Color::TRANSPARENT
  })
  .on_press(|s: &mut State| s.inspect());

  col()
    .key("details")
    .w(WIDTH)
    .h_full()
    .min_h(0.0)
    .fill(p.bg_sidebar)
    .child(
      row()
        .w_full()
        .h(header::HEIGHT)
        .pl(space::SPACE_2 + space::SPACE_2_5)
        .pr(space::SPACE_3)
        .center_y()
        .window_drag()
        .child(
          text("Details")
            .font(typography::UI_STRONG)
            .color(p.ink_secondary)
            .grow(1.0),
        )
        .child(header::toggles(s, theme, false)),
    )
    .child(
      col()
        .key("details-rows")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .padding(space::SPACE_2)
        .child(section(theme, "Workspace"))
        .child(workspace)
        .children(editor)
        .child(section(theme, "Git").mt(space::SPACE_3))
        .children(branch)
        .child(changes)
        .children(commit)
        .scroll(ScrollSpec::default()),
    )
    .children(s.machine.as_ref().map(|data| machine(theme, data)))
}

#[expect(clippy::cast_precision_loss)]
fn gibibytes(bytes: u64) -> String {
  format!("{:.1} GB", bytes as f64 / f64::from(1 << 30))
}

fn machine(theme: &Theme, machine: &Machine) -> El {
  let p = theme.palette;

  let Machine {
    cores,
    cpu,
    disk,
    host,
    memory,
  } = machine;

  let tone = |capacity: &Capacity| {
    if capacity.percent() >= FULL {
      p.danger
    } else {
      p.ink
    }
  };

  col()
    .key("details-machine")
    .w_full()
    .child(hairline(p.line))
    .child(
      col()
        .w_full()
        .px(space::SPACE_2 + space::SPACE_2_5)
        .py(space::SPACE_4)
        .gap(space::SPACE_3)
        .child(
          row()
            .gap(space::SPACE_2_5)
            .center_y()
            .child(icon(&glyph::MONITOR, 16.0).color(p.ink_secondary))
            .child(
              text(host.clone())
                .font(typography::UI_STRONG)
                .color(p.ink.alpha(0.8))
                .truncate_fade()
                .shrink()
                .min_w(0.0),
            ),
        )
        .child(meter(
          theme,
          "CPU",
          format!("{cpu:.0}%"),
          &format!("{cores} cores"),
          f64::from(*cpu),
          p.ink,
        ))
        .child(meter(
          theme,
          "Memory",
          gibibytes(memory.used),
          &gibibytes(memory.total),
          memory.percent(),
          tone(memory),
        ))
        .child(meter(
          theme,
          "Disk",
          Bytes(disk.used).to_string(),
          &Bytes(disk.total).to_string(),
          disk.percent(),
          tone(disk),
        )),
    )
}

fn meter(
  theme: &Theme,
  label: &str,
  used: String,
  total: &str,
  percent: f64,
  tone: Color,
) -> El {
  let p = theme.palette;

  let digits = "'tnum' 1";

  col()
    .key(format!("details-{}", label.to_lowercase()))
    .w_full()
    .gap(space::SPACE_1_5)
    .child(
      row()
        .w_full()
        .gap(space::SPACE_1)
        .center_y()
        .child(
          text(label.to_owned())
            .font(typography::UI)
            .color(p.ink_secondary)
            .grow(1.0),
        )
        .child(
          text(used)
            .font(typography::UI_STRONG.features(digits))
            .color(tone),
        )
        .child(
          text(format!("of {total}"))
            .font(typography::UI.features(digits))
            .color(p.ink_tertiary),
        ),
    )
    .child(limits::bar(theme, percent, None, tone, 3.0))
}

fn phase_label(phase: CommitPhase) -> &'static str {
  match phase {
    CommitPhase::Committing | CommitPhase::Queued => "Committing…",
    CommitPhase::Describing => "Generating PR content…",
    CommitPhase::Generating => "Generating commit message…",
    CommitPhase::Opening => "Creating pull request…",
    CommitPhase::Pushing => "Pushing…",
  }
}

fn section(theme: &Theme, label: &str) -> El {
  row().h(28.0).px(space::SPACE_2_5).center_y().child(
    text(label.to_owned())
      .font(typography::LABEL)
      .color(theme.palette.ink_tertiary),
  )
}
