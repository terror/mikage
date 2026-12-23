use super::*;

const LIST: f32 = 176.0;

const ROW: f32 = 28.0;

const WIDTH: f32 = 560.0;

fn checkbox(theme: &Theme, checked: Option<bool>) -> El {
  let p = theme.palette;

  let mark = match checked {
    Some(true) => Some(icon(&glyph::CHECK, 12.0).color(p.on_primary)),
    Some(false) => None,
    None => Some(el().size(8.0, 1.5).radius(radius::FULL).fill(p.on_primary)),
  };

  let frame = el().size(16.0, 16.0).center().radius(radius::XS);

  match mark {
    Some(mark) => frame.fill(p.primary).child(mark),
    None => frame.box_shadow(shadow::ring(p.line_strong)),
  }
}

pub(crate) fn commit(
  s: &State,
  theme: &Theme,
  window: f32,
  dialog: &CommitDialog,
) -> Option<El> {
  let p = theme.palette;

  let thread = s.model.threads().get(&dialog.thread)?;

  let folder = thread
    .worktree
    .file_name()
    .unwrap_or(thread.worktree.as_str());

  let default = s.on_default(dialog.thread);

  let busy = matches!(thread.commit, Some(CommitState::Committing { .. }));

  let ready = dialog.ready() && !busy;

  let push = thread.remote.is_some();

  let pr = push && thread.pull_request.is_none() && !default;

  let summary = col()
    .key("commit-summary")
    .w_full()
    .px(space::SPACE_3)
    .py(space::SPACE_2_5)
    .gap(space::SPACE_1_5)
    .radius(radius::LG)
    .fill(p.fill_hover)
    .child(field(theme, "Folder", folder, None))
    .child(field(
      theme,
      "Branch",
      dialog.branch.as_deref().unwrap_or("(detached HEAD)"),
      default.then_some("Default branch"),
    ))
    .children(dialog.branch.as_ref().filter(|_| default).map(|branch| {
      text(format!("This commits straight to {branch}."))
        .key("commit-default")
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .wrap()
        .w_full()
    }));

  let message = text_input(&dialog.message, typography::UI)
    .key(CommitDialog::FIELD)
    .label("Commit message")
    .placeholder("Leave empty to auto-generate", p.ink_tertiary)
    .color(if dialog.phase.editable() {
      p.ink
    } else {
      p.ink_tertiary
    })
    .w_full()
    .wrap_anywhere()
    .return_inserts_newline(true)
    .on_edit_opt(|s: &mut State| s.commit_dialog_mut()?.message_mut())
    .on_submit(|s: &mut State, _| s.submit_commit(Publish::Commit));

  let message = col()
    .w_full()
    .px(space::SPACE_2_5)
    .py(space::SPACE_2)
    .radius(radius::MD)
    .fill(p.fill_hover)
    .focus_within_ring(0.5, -0.5, p.focus)
    .cursor(Cursor::Text)
    .on_press(|_: &mut State, tx: &mut Tx| {
      tx.focus(CommitDialog::FIELD, false);
    })
    .child(auto_grow(message, 2, 6));

  let content = col()
    .gap(space::SPACE_4)
    .child(dialog::heading(
      theme,
      "Commit changes",
      "Review and confirm your commit. Leave the message blank to \
       auto-generate one.",
    ))
    .child(summary)
    .child(files(theme, dialog))
    .child(
      col()
        .w_full()
        .gap(space::SPACE_1_5)
        .child(label(theme, "Commit message (optional)"))
        .child(message),
    )
    .children(dialog.phase.refusal().map(|refusal| {
      text(refusal.to_owned())
        .key("commit-changes-error")
        .font(typography::CAPTION)
        .color(p.danger)
        .wrap()
        .w_full()
    }));

  let action = |key: &str, name: &str, variant, publish: Publish| {
    let button = Button::new(key, name).variant(variant).build(theme);

    if ready {
      button.on_press(move |s: &mut State| s.submit_commit(publish))
    } else {
      button.opacity(0.4)
    }
  };

  let buttons = [
    Some(dialog::cancel(theme, "commit-changes")),
    pr.then(|| {
      action(
        "commit-changes-pr",
        "Commit, push & PR",
        ButtonVariant::Outline,
        Publish::PullRequest,
      )
    }),
    push.then(|| {
      action(
        "commit-changes-push",
        "Commit & push",
        ButtonVariant::Outline,
        Publish::Push,
      )
    }),
    Some(action(
      "commit-changes-commit",
      "Commit",
      ButtonVariant::Primary,
      Publish::Commit,
    )),
  ];

  Some(dialog::shell(
    theme,
    "commit-changes",
    [WIDTH, window],
    content,
    buttons.into_iter().flatten(),
  ))
}

fn field(theme: &Theme, name: &str, value: &str, tag: Option<&str>) -> El {
  let p = theme.palette;

  row()
    .w_full()
    .gap(space::SPACE_3)
    .center_y()
    .child(
      text(name.to_owned())
        .font(typography::UI)
        .color(p.ink_secondary)
        .w(56.0),
    )
    .child(
      text(value.to_owned())
        .font(typography::UI_STRONG)
        .color(p.ink)
        .truncate_middle()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .children(
      tag.map(|tag| {
        text(tag.to_owned()).font(typography::LABEL).color(p.danger)
      }),
    )
}

fn file(theme: &Theme, change: &FileChange, included: bool) -> El {
  let p = theme.palette;

  let path = change.path.clone();

  let stat = if included {
    row()
      .gap(space::SPACE_1_5)
      .child(
        text(format!("+{}", change.additions))
          .font(typography::CAPTION)
          .color(p.diff_add),
      )
      .child(
        text(format!("−{}", change.deletions))
          .font(typography::CAPTION)
          .color(p.diff_del),
      )
  } else {
    row().child(
      text("Excluded")
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
    )
  };

  row()
    .key(format!("commit-file-{path}"))
    .label(format!("Include {path}"))
    .w_full()
    .h(ROW)
    .px(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .child(checkbox(theme, Some(included)))
    .child(
      text(path.clone())
        .font(typography::MONO)
        .color(if included { p.ink } else { p.ink_tertiary })
        .truncate_middle()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(stat)
    .on_press(move |s: &mut State| {
      if let Some(dialog) = s.commit_dialog_mut() {
        dialog.toggle(&path);
      }
    })
}

fn files(theme: &Theme, dialog: &CommitDialog) -> El {
  let p = theme.palette;

  let note = |key: &str, note: &str| {
    text(note.to_owned())
      .key(key)
      .font(typography::UI)
      .color(p.ink_secondary)
      .px(space::SPACE_3)
      .py(space::SPACE_1_5)
  };

  let listed = match &dialog.files {
    Listing::Failed => {
      return col()
        .w_full()
        .gap(space::SPACE_1_5)
        .child(label(theme, "Files"))
        .child(
          row()
            .w_full()
            .center_y()
            .child(
              note("commit-files-failed", "Changed files could not be listed.")
                .grow(1.0),
            )
            .child(
              Button::new("commit-files-retry", "Retry")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Quiet)
                .build(theme)
                .on_press(|s: &mut State| s.list_changes()),
            ),
        );
    }
    Listing::Loading => {
      return col()
        .w_full()
        .gap(space::SPACE_1_5)
        .child(label(theme, "Files"))
        .child(note("commit-files-loading", "Loading changed files..."));
    }
    Listing::Ready(listed) => listed,
  };

  let selected = dialog.selected().count();

  let (additions, deletions) =
    dialog
      .selected()
      .fold((0, 0), |(additions, deletions), file| {
        (additions + file.additions, deletions + file.deletions)
      });

  let all = match selected {
    0 => Some(false),
    selected if selected == listed.len() => Some(true),
    _ => None,
  };

  let count = (all != Some(true)).then(|| {
    text(format!("({selected} of {})", listed.len()))
      .key("commit-files-count")
      .font(typography::LABEL)
      .color(p.ink_tertiary)
  });

  let header = row()
    .key("commit-files")
    .label("Include all files")
    .w_full()
    .h(ROW)
    .px(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .child(checkbox(theme, all))
    .child(label(theme, "Files"))
    .children(count)
    .child(el().grow(1.0))
    .child(
      text(format!("+{additions}"))
        .font(typography::CAPTION)
        .color(p.diff_add),
    )
    .child(
      text(format!("−{deletions}"))
        .font(typography::CAPTION)
        .color(p.diff_del),
    )
    .on_press(|s: &mut State| {
      if let Some(dialog) = s.commit_dialog_mut() {
        dialog.toggle_all();
      }
    });

  let rows = if listed.is_empty() {
    col().child(note("commit-files-none", "No changed files."))
  } else {
    col().children(listed.iter().map(|change| {
      file(theme, change, !dialog.excluded.contains(&change.path))
    }))
  };

  col().w_full().child(header).child(hairline(p.line)).child(
    rows
      .key("commit-file-list")
      .w_full()
      .max_h(LIST)
      .py(space::SPACE_1)
      .scroll(ScrollSpec::default()),
  )
}

fn label(theme: &Theme, name: &str) -> El {
  text(name.to_owned())
    .font(typography::LABEL)
    .color(theme.palette.ink_secondary)
}
