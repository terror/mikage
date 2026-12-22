use super::*;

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
    None => ("Commit", None),
  };

  let menu = PopupMenu::new()
    .item(PopupItem::new("commit", "Commit…").enabled(uncommitted));

  let menu = if push {
    menu.item(PopupItem::new("push", "Commit & push…").enabled(uncommitted))
  } else {
    menu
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
            Some("push") => Publish::Push,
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
    .padding(space::SPACE_2)
    .radius(radius::XL)
    .fill(p.surface_float.alpha(0.84))
    .box_shadow(shadow::well(p.line_strong))
    .child(workspace)
    .children(editor)
    .child(
      el()
        .w_full()
        .py(space::SPACE_2)
        .px(space::SPACE_1)
        .child(hairline(p.line)),
    )
    .children(branch)
    .children(commit)
    .child(changes)
    .children(usage(s, theme, thread))
}

fn divider(theme: &Theme) -> El {
  el()
    .w_full()
    .py(space::SPACE_2)
    .px(space::SPACE_1)
    .child(hairline(theme.palette.line))
}

fn meter(theme: &Theme, key: String, label: String, value: String) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .w_full()
    .gap(space::SPACE_2)
    .center_y()
    .child(
      text(label)
        .font(typography::UI)
        .color(p.ink_secondary)
        .truncate_fade()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(
      text(value)
        .font(typography::UI_STRONG.features("'tnum' 1"))
        .color(p.ink),
    )
}

fn phase_label(phase: CommitPhase) -> &'static str {
  match phase {
    CommitPhase::Committing => "Committing…",
    CommitPhase::Describing => "Generating PR content…",
    CommitPhase::Generating => "Generating commit message…",
    CommitPhase::Opening => "Creating pull request…",
    CommitPhase::Pushing => "Pushing…",
  }
}

fn usage(s: &State, theme: &Theme, thread: &Thread) -> Vec<El> {
  let p = theme.palette;

  let now = unix_ms();

  let context = s
    .thread()
    .and_then(|id| s.model.context(id))
    .map(|context| {
      #[expect(clippy::cast_precision_loss)]
      let used = context.used as f64 / context.size.max(1) as f64 * 100.0;

      col()
        .key("details-context")
        .w_full()
        .px(space::SPACE_2_5)
        .py(space::SPACE_1)
        .help(format!(
          "Context: {}% used\n{} of {} tokens",
          limits::whole(used),
          usage::compact(context.used),
          usage::compact(context.size),
        ))
        .child(meter(
          theme,
          "details-context-value".into(),
          "Context".into(),
          format!(
            "{} / {}",
            usage::compact(context.used),
            usage::compact(context.size),
          ),
        ))
        .child(limits::bar(
          theme,
          used,
          None,
          if used >= 90.0 { p.danger } else { p.ink },
          3.0,
        ))
    });

  let quota = thread
    .harness
    .as_ref()
    .and_then(|harness| Some((harness, s.model.quotas().get(harness)?)))
    .map(|(harness, entry)| {
      let meters = entry
        .quota
        .pools
        .iter()
        .flat_map(|pool| &pool.meters)
        .filter(|meter| meter.used.is_some())
        .map(|quota| {
          let limit = Limit::new(quota, now);

          let label = limits::label(quota);

          col()
            .w_full()
            .help(limits::help(&label, limit, quota))
            .child(meter(
              theme,
              format!("details-limit-{}", quota.id),
              label,
              limit.left.map_or_else(String::new, |left| {
                format!("{}% left", limits::whole(left))
              }),
            ))
            .child(limits::gauge(theme, limit, 3.0))
        });

      col()
        .key("details-limits")
        .w_full()
        .px(space::SPACE_2_5)
        .py(space::SPACE_1_5)
        .gap(space::SPACE_1_5)
        .radius(radius::MD)
        .hover_fill(p.fill_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .on_press(|s: &mut State| {
          s.modal = Some(Modal::Usage(UsageView::default()));
        })
        .child(
          row()
            .gap(space::SPACE_2)
            .center_y()
            .child(brand::mark(theme, harness, 14.0))
            .child(
              text(s.label(harness))
                .font(typography::UI_STRONG)
                .color(p.ink.alpha(0.8)),
            ),
        )
        .children(meters)
    });

  if context.is_none() && quota.is_none() {
    return Vec::new();
  }

  [divider(theme)]
    .into_iter()
    .chain(quota)
    .chain(context)
    .collect()
}
