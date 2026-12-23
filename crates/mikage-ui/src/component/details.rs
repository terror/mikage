use super::*;

const FULL: f64 = 90.0;

pub(crate) const WIDTH: f32 = 280.0;

fn item(theme: &Theme, key: &str, glyph: &'static Icon, label: El) -> El {
  let p = theme.palette;

  line(theme, glyph, label)
    .key(key)
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
}

fn commit(s: &State, theme: &Theme, id: ThreadId, thread: &Thread) -> Vec<El> {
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

  let pr = push && thread.pull_request.is_none() && !s.on_default(id);

  let checkout = s.model.in_checkout(id);

  let blocked = if !checkout {
    None
  } else if thread.branch.is_none() {
    Some("Switch to a branch before committing.")
  } else if s.model.worktree_busy(id) {
    Some("Another thread has unfinished work in this checkout.")
  } else {
    None
  };

  let idle = phase.is_none() && blocked.is_none();

  let uncommitted = thread.uncommitted && idle;

  let (label, publish) = match phase {
    Some(phase) => (phase_label(phase), None),
    None if blocked.is_some() => ("Commit", None),
    None if uncommitted && pr => {
      ("Commit, push & PR", Some(Publish::PullRequest))
    }
    None if uncommitted && push => ("Commit & push", Some(Publish::Push)),
    None if uncommitted => ("Commit", Some(Publish::Commit)),
    None if pr && committed => ("Create PR", Some(Publish::PullRequest)),
    None if push && !pr && !pushed => ("Push", Some(Publish::Push)),
    None => ("Commit", None),
  };

  let clean = if checkout {
    "Checkout is clean. Make changes before committing."
  } else {
    "Worktree is clean. Make changes before committing."
  };

  let busy = phase.map(|_| "Git action in progress.");

  let unavailable = busy.or(blocked);

  let committable = match unavailable {
    Some(reason) => Err(reason),
    None if thread.uncommitted => Ok(()),
    None => Err(clean),
  };

  let pushable = match (busy, &thread.branch, thread.upstream) {
    (Some(reason), ..) => Err(reason),
    (None, None, _) => Err("Detached HEAD: check out a branch before pushing."),
    (None, Some(_), Some(upstream)) if upstream.behind > 0 => {
      Err("Branch is behind upstream. Pull/rebase before pushing.")
    }
    (None, Some(_), Some(Upstream { ahead: 0, .. })) => {
      Err("No local commits to push.")
    }
    (None, Some(_), Some(_) | None) => Ok(()),
  };

  let pullable = match (busy, &thread.branch, thread.upstream) {
    (Some(reason), ..) => Err(reason),
    (None, None, _) => Err("Detached HEAD: check out a branch before pulling."),
    (None, Some(_), None) => Err(
      "Current branch has no upstream configured. Push with upstream first.",
    ),
    (None, Some(_), Some(_)) if thread.uncommitted => {
      Err("Commit or discard your changes before pulling.")
    }
    (None, Some(_), Some(upstream)) if upstream.diverged() => {
      Err("Branch has diverged from upstream. Rebase/merge first.")
    }
    (None, Some(_), Some(_))
      if s.model.active(id) || s.model.worktree_busy(id) =>
    {
      Err("A run is queued or running in this worktree. Pull when it finishes.")
    }
    (None, Some(_), Some(_)) => Ok(()),
  };

  let compose = |publish: Publish| -> fn(&mut State, &mut Tx) {
    match publish {
      Publish::Commit | Publish::PullRequest => |s, tx| {
        s.compose_commit(Publish::Commit);
        tx.focus_when_shown("commit-message", false);
      },
      Publish::Push => |s, tx| {
        s.compose_commit(Publish::Push);
        tx.focus_when_shown("commit-message", false);
      },
    }
  };

  let options = [
    Some(option(
      theme,
      "git-commit",
      "Commit…",
      committable.map(|()| compose(Publish::Commit)),
    )),
    push.then(|| {
      option(
        theme,
        "git-commit-push",
        "Commit & push…",
        committable.map(|()| compose(Publish::Push)),
      )
    }),
    Some(option(
      theme,
      "git-commit-branch",
      "Commit on new branch\u{2026}",
      match s.switch_blocked(id) {
        Some(reason) => Err(reason),
        None if thread.uncommitted => Ok(()),
        None => Err(clean),
      }
      .map(|()| -> fn(&mut State, &mut Tx) {
        |s, tx| s.open_branches(BranchIntent::Commit, tx)
      }),
    )),
    push.then(|| {
      option(
        theme,
        "git-push",
        "Push",
        pushable.map(|()| -> fn(&mut State, &mut Tx) { |s, _| s.push() }),
      )
    }),
    push.then(|| {
      option(
        theme,
        "git-pull",
        "Pull",
        pullable.map(|()| -> fn(&mut State, &mut Tx) { |s, _| s.pull() }),
      )
    }),
    pr.then(|| {
      option(
        theme,
        "git-pr",
        "Create PR",
        unavailable
          .map_or(Ok(()), Err)
          .map(|()| -> fn(&mut State, &mut Tx) {
            |s, _| s.commit(None, Publish::PullRequest)
          }),
      )
    }),
  ];

  let open = matches!(s.popover, Some(Popover::Git));

  let action = item(
    theme,
    "details-commit",
    &glyph::COMMIT,
    text(label)
      .font(typography::UI_STRONG)
      .color(if publish.is_some() {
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

  let action = match (publish, phase) {
    (Some(publish), _) => {
      let action =
        action.on_press(move |s: &mut State| s.commit(None, publish));

      if checkout {
        action.help("Includes every changed file in your checkout")
      } else {
        action
      }
    }
    (None, Some(_)) => action.help("Git action in progress."),
    (None, None) => action.help(blocked.unwrap_or(clean)),
  };

  let trigger = el()
    .key("details-commit-options")
    .size(32.0, 32.0)
    .center()
    .corners([0.0, radius::MD, radius::MD, 0.0])
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .label("Git action options")
    .help("Git action options")
    .child(
      icon(&glyph::CHEVRON, 12.0)
        .color(p.ink_tertiary)
        .rotate(FRAC_PI_2),
    )
    .fill(if open {
      p.fill_hover
    } else {
      Color::TRANSPARENT
    })
    .on_press(move |s: &mut State| {
      s.popover = (!open).then_some(Popover::Git);
    });

  let options = if open {
    let scrim = el()
      .key("git-scrim")
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .cursor(Cursor::Default)
      .on_press(|s: &mut State| s.popover = None);

    let menu = col()
      .key("git-menu")
      .w(WIDTH - space::SPACE_2 * 2.0)
      .padding(space::SPACE_1)
      .gap(space::SPACE_0_5)
      .radius(radius::LG)
      .fill(p.surface_float)
      .elevate(&shadow::pop(theme.palette))
      .anchored("details-commit-options", Side::Bottom, Align::End, 6.0)
      .cursor(Cursor::Default)
      .on_press(|_: &mut State| {})
      .children(options.into_iter().flatten());

    trigger.portal("overlay", scrim).portal("overlay", menu)
  } else {
    trigger
  };

  let field = s.commit_form().map(|form| {
    field::field(theme).w_full().child(
      text_input(&form.message, typography::UI)
        .single_line()
        .key("commit-message")
        .label("Commit message")
        .placeholder("Leave empty to auto-generate", p.ink_tertiary)
        .color(match form.phase {
          FormPhase::Editing => p.ink,
          FormPhase::Sent => p.ink_tertiary,
        })
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .on_edit_opt(|s: &mut State| s.commit_form_mut()?.message_mut())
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

  let pull_request = thread
    .pull_request
    .clone()
    .map(|pull_request| self::pull_request(theme, pull_request));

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

pub(crate) fn details(
  s: &State,
  theme: &Theme,
  id: ThreadId,
  thread: &Thread,
) -> El {
  let p = theme.palette;

  let checkout = s.model.in_checkout(id);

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
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(
        text(folder)
          .font(typography::UI_STRONG)
          .color(p.ink_secondary)
          .truncate_middle()
          .shrink()
          .min_w(0.0),
      )
      .children(checkout.then(|| {
        text("Current checkout")
          .font(typography::UI)
          .color(p.ink_tertiary)
      })),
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
      menu.item(PopupItem::new(editor.name(), editor.name()))
    });

    row()
      .w_full()
      .child(
        item(
          theme,
          "details-editor",
          &glyph::PENCIL,
          text(format!("Open in {}", editor.name()))
            .font(typography::UI_STRONG)
            .color(strong)
            .truncate_fade(),
        )
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .corners([radius::MD, 0.0, 0.0, radius::MD])
        .on_press({
          let target = Target::new(worktree.clone());
          move |_: &mut State| editor.open(&target)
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

  let ready = thread.worktree_state == WorktreeState::Ready;

  let picker = s.branch_picker().filter(|picker| picker.thread == id);

  let pick = |row: El, key: &str| {
    let row = row.on_press(|s: &mut State, tx: &mut Tx| {
      s.open_branches(BranchIntent::Switch, tx);
    });

    match picker {
      Some(picker) => {
        let [scrim, menu] = branches::menu(s, theme, picker, key);

        row
          .fill(p.fill_hover)
          .portal("overlay", scrim)
          .portal("overlay", menu)
      }
      None => row,
    }
  };

  let detached = (thread.branch.is_none() && ready).then(|| {
    pick(
      item(
        theme,
        "details-detached",
        &glyph::BRANCH,
        text("Detached HEAD")
          .font(typography::UI_STRONG)
          .color(p.ink_tertiary),
      )
      .w_full()
      .label("Branch: detached HEAD")
      .help("The checkout is not on a branch"),
      "details-detached",
    )
  });

  let branch = thread.branch.clone().map(|branch| {
    let row = item(
      theme,
      "details-branch",
      &glyph::BRANCH,
      row()
        .gap(space::SPACE_1_5)
        .center_y()
        .child(
          text(branch.clone())
            .font(typography::UI_STRONG)
            .color(strong)
            .truncate_middle()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .children(
          thread
            .upstream
            .and_then(|upstream| self::upstream(theme, upstream)),
        ),
    )
    .w_full()
    .label(format!("Branch: {branch}"));

    if ready {
      pick(row.help("Switch branch"), "details-branch")
    } else {
      row
    }
  });

  let commit = if ready {
    commit(s, theme, id, thread)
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
  .fill(if s.inspecting() {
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
        .children(detached)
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

fn line(theme: &Theme, glyph: &'static Icon, label: El) -> El {
  row()
    .h(32.0)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_2_5)
    .center_y()
    .child(icon(glyph, 16.0).color(theme.palette.ink_secondary))
    .child(label.grow(1.0).shrink().min_w(0.0))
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

fn option(
  theme: &Theme,
  key: &str,
  name: &str,
  action: Result<fn(&mut State, &mut Tx), &'static str>,
) -> El {
  let p = theme.palette;

  let label =
    |color: Color| text(name.to_owned()).font(typography::UI).color(color);

  let item = col()
    .key(key)
    .w_full()
    .px(space::SPACE_2)
    .py(space::SPACE_1_5)
    .gap(space::SPACE_0_5)
    .radius(radius::MD)
    .label(name);

  match action {
    Ok(action) => item
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .child(label(p.ink))
      .on_press(move |s: &mut State, tx: &mut Tx| {
        s.popover = None;
        action(s, tx);
      }),
    Err(reason) => item.child(label(p.ink_tertiary)).child(
      text(reason)
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .wrap()
        .w_full(),
    ),
  }
}

fn phase_label(phase: CommitPhase) -> &'static str {
  match phase {
    CommitPhase::Committing | CommitPhase::Queued => "Committing…",
    CommitPhase::Describing => "Generating PR content…",
    CommitPhase::Generating => "Generating commit message…",
    CommitPhase::Opening => "Creating pull request…",
    CommitPhase::Pulling => "Pulling…",
    CommitPhase::Pushing => "Pushing…",
  }
}

fn pull_request(theme: &Theme, pull_request: PullRequest) -> El {
  let p = theme.palette;

  let PullRequest {
    number,
    status,
    title,
    url,
  } = pull_request;

  let state = status.map(|status| {
    let label = match status.state {
      PullRequestState::Closed => "Closed",
      PullRequestState::Draft => "Draft",
      PullRequestState::Merged => "Merged",
      PullRequestState::Open => "Open",
    };

    text(label)
      .key("details-pull-request-state")
      .font(typography::UI_STRONG)
      .color(p.ink_secondary)
      .pl(space::SPACE_1)
  });

  let label = row()
    .gap(space::SPACE_1_5)
    .center_y()
    .child(
      text(format!("#{number}"))
        .font(typography::UI_STRONG)
        .color(p.ink.alpha(0.8)),
    )
    .child(
      text(title)
        .font(typography::UI)
        .color(p.ink_secondary)
        .truncate_fade()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .children(state);

  col()
    .key("details-pull-request")
    .w_full()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .help("Open pull request")
    .child(line(theme, &glyph::PULL_REQUEST, label).w_full())
    .children(status.and_then(|status| pull_request_status(theme, status)))
    .on_press(move |_: &mut State, tx: &mut Tx| {
      tx.open_url(&url).ok();
    })
}

fn pull_request_status(theme: &Theme, status: PullRequestStatus) -> Option<El> {
  let p = theme.palette;

  let PullRequestStatus {
    checks,
    review,
    state,
  } = status;

  if !state.open() {
    return None;
  }

  let word = |label: String, color: Color| {
    text(label).font(typography::CAPTION).color(color)
  };

  let rollup = checks.rollup().map(|(check, count)| {
    let (glyph, label, color) = match check {
      CheckState::Failing => (&glyph::CROSS, "failing", p.danger),
      CheckState::Passing => (&glyph::CHECK, "passing", p.ink_secondary),
      CheckState::Pending => {
        (&glyph::CIRCLE_DASHED, "pending", p.ink_secondary)
      }
    };

    let breakdown = [
      (checks.failing, "failing"),
      (checks.pending, "pending"),
      (checks.passing, "passing"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, label)| format!("{count} {label}"))
    .collect::<Vec<String>>()
    .join(", ");

    row()
      .key("details-pull-request-checks")
      .gap(space::SPACE_1)
      .center_y()
      .help(format!("Checks: {breakdown}"))
      .child(icon(glyph, 12.0).color(color))
      .child(word(format!("{count} {label}"), color))
  });

  let review = review.map(|review| {
    let label = match review {
      ReviewDecision::Approved => "Approved",
      ReviewDecision::ChangesRequested => "Changes requested",
      ReviewDecision::Required => "Review required",
    };

    word(label.into(), p.ink_secondary)
      .key("details-pull-request-review")
      .truncate_fade()
      .shrink()
      .min_w(0.0)
  });

  let dot = rollup
    .as_ref()
    .and(review.as_ref())
    .map(|_| word("·".into(), p.ink_tertiary));

  rollup.as_ref().or(review.as_ref())?;

  Some(
    row()
      .key("details-pull-request-status")
      .w_full()
      .h(20.0)
      .mb(space::SPACE_1_5)
      .pl(space::SPACE_2_5 * 2.0 + 16.0)
      .pr(space::SPACE_2_5)
      .gap(space::SPACE_1_5)
      .center_y()
      .children(rollup)
      .children(dot)
      .children(review),
  )
}

fn section(theme: &Theme, label: &str) -> El {
  row().h(28.0).px(space::SPACE_2_5).center_y().child(
    text(label.to_owned())
      .font(typography::LABEL)
      .color(theme.palette.ink_tertiary),
  )
}

fn upstream(theme: &Theme, upstream: Upstream) -> Option<El> {
  let p = theme.palette;

  let count = |key: &str, glyph: &'static Icon, count: u64, help: String| {
    (count > 0).then(|| {
      row()
        .key(key)
        .center_y()
        .help(help)
        .child(icon(glyph, 12.0).color(p.ink_secondary))
        .child(
          text(count.to_string())
            .font(typography::UI_STRONG)
            .color(p.ink_secondary),
        )
    })
  };

  let Upstream { ahead, behind } = upstream;

  let ahead = count(
    "details-ahead",
    &glyph::ARROW_UP,
    ahead,
    format!("{ahead} ahead of upstream"),
  );

  let behind = count(
    "details-behind",
    &glyph::ARROW_DOWN,
    behind,
    format!("{behind} behind upstream"),
  );

  ahead.as_ref().or(behind.as_ref())?;

  Some(
    row()
      .key("details-upstream")
      .gap(space::SPACE_1_5)
      .center_y()
      .children(ahead)
      .children(behind),
  )
}
