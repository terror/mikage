use super::*;

const ATTACHED: f32 = 110.0;

const DESCRIBE: &str = "Describe what should run and when…";

const FEW: usize = 3;

const LONG: usize = 8;

const PLACEHOLDER: &str = "Ask anything. @ files, / commands";

const QUEUE: f32 = 254.0;

const SHELF: usize = 4;

const THUMBNAIL: f32 = 64.0;

pub(crate) const WIDTH: f32 = 652.0;

pub(crate) fn composer(s: &State, theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let thread = s.thread();

  let running = thread.and_then(|thread| s.running(thread));

  let strips = [
    editing(s, theme)
      .or_else(|| worktree(s, theme))
      .or_else(|| notice(s, theme))
      .or_else(|| neighbor(s, theme)),
    fresh(s, theme, thread.filter(|_| s.fresh())),
  ];

  let face = editor(s, theme, running, now);

  let mut card = col()
    .key("composer-card")
    .w_full()
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::float(theme.palette))
    .motion(motion::REFLOW);

  if !cfg!(target_arch = "wasm32") {
    card = card
      .on_drop_files(|s: &mut State, files, _| s.attach_paths(files))
      .on_drop_hover(|s: &mut State, over, _| {
        s.drop_ring = if over {
          Visibility::Shown
        } else {
          Visibility::Hidden
        };
      });
  }

  if s.drop_ring == Visibility::Shown {
    card = card.border(2.0, p.focus);
  }

  for strip in strips.into_iter().flatten() {
    card = card.child(strip).child(hairline(p.line));
  }

  let docked = menu(s, theme).or_else(|| question(s, theme));

  col()
    .w_full()
    .children(thread.and_then(|thread| queued(s, theme, thread)))
    .children(docked)
    .child(card.child(face))
    .children(thread.is_none().then(|| options(s, theme)))
}

fn attach(theme: &Theme) -> El {
  icon_button::tinted(
    theme,
    "attach",
    (&glyph::PAPERCLIP, 16.0, theme.palette.ink_secondary),
    28.0,
    "Attach files",
  )
  .on_press(|_: &mut State, tx: &mut Tx| State::choose_attachments(tx))
}

fn branch(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  if s.thread().is_some() {
    return None;
  }

  let project = s.hero()?;

  if s.model.scratch() == Some(project) {
    return None;
  }

  let Placement::Worktree { base } = s.placement(project) else {
    return None;
  };

  let chip = |label| {
    chip::chip(
      theme,
      Some(&glyph::BRANCH),
      label,
      typography::UI,
      p.ink_tertiary,
    )
    .key("branch")
    .max_w(200.0)
    .hover_fill(p.fill_hover)
  };

  let Branches { current, names, .. } = match s.branches.get(&project)? {
    Listing::Failed => {
      return Some(
        chip("List branches again".into())
          .help("Branches could not be listed")
          .on_press(move |s: &mut State| s.list_branches(project)),
      );
    }
    Listing::Loading => return None,
    Listing::Ready(branches) => branches,
  };

  let label = base
    .or_else(|| current.clone())
    .unwrap_or_else(|| "HEAD".into());

  let menu = names
    .iter()
    .take(40)
    .fold(PopupMenu::new(), |menu, branch| {
      menu.item(PopupItem::new(branch.clone(), branch))
    });

  let current = current.clone();

  Some(chip(label).help("Branch to start from").on_press(
    move |_: &mut State, tx: &mut Tx| {
      let current = current.clone();

      tx.popup_menu(menu.clone(), "branch", move |s: &mut State, picked, _| {
        if let Some(picked) = picked.map(ToString::to_string) {
          if Some(&picked) == current.as_ref() {
            s.placement.clear();
          } else {
            s.placement
              .set(project, Placement::Worktree { base: Some(picked) });
          }
        }
      });
    },
  ))
}

fn editing(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  s.editing()?;

  let waiting = s
    .thread()
    .filter(|thread| !s.review(*thread).comments.is_empty())
    .map(|_| "Comments wait for the next message");

  let waiting = waiting.map(|waiting| {
    text(waiting)
      .font(typography::CAPTION)
      .color(p.ink_tertiary)
      .truncate_fade()
      .shrink()
      .min_w(0.0)
      .help(waiting)
  });

  Some(
    row()
      .key("editing")
      .w_full()
      .h(32.0)
      .pl(14.0)
      .pr(space::SPACE_1)
      .gap(space::SPACE_2)
      .center_y()
      .child(icon(&glyph::PENCIL, 14.0).color(p.ink_tertiary))
      .child(
        text("Editing in the composer")
          .font(typography::UI)
          .color(p.ink),
      )
      .children(waiting)
      .child(el().grow(1.0))
      .child(
        Button::new("editing-cancel", "Cancel")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Ghost)
          .build(theme)
          .on_press(|s: &mut State, tx: &mut Tx| {
            s.cancel_edit();
            tx.focus("composer", false);
          }),
      ),
  )
}

fn editor(s: &State, theme: &Theme, running: Option<RunId>, now: i64) -> El {
  let p = theme.palette;

  let automating = s.selection == Selection::Automations;

  let Draft {
    attachments: staged,
    review,
    text: edit,
    ..
  } = s.composed();

  let (label, verb, key) = if automating {
    (
      "Describe a scheduled task",
      "Set up scheduled task",
      "automation-submit",
    )
  } else {
    ("Prompt", "Send", "send")
  };

  let pending = s.thread().and_then(|thread| s.pending(thread));

  let editing = s.editing().is_some();

  let question = s
    .question()
    .filter(|_| !editing)
    .map(|(id, approval)| (id, approval.input));

  let placeholder = match (s.offline(), automating, question, pending) {
    (true, ..) => "Offline. Your draft is kept.",
    (false, true, ..) => DESCRIBE,
    (false, false, Some((_, true)), _) => "Type your answer",
    (false, false, Some((_, false)), _) => "Choose an option above",
    (false, false, None, Some(_)) => "Send feedback to decline this request",
    (false, false, None, None) => {
      s.suggestion().map_or(PLACEHOLDER, |(_, prompt)| prompt)
    }
  };

  let mut images = Vec::new();

  let mut files = Vec::new();

  let media = staged
    .iter()
    .filter(|attachment| s.thumbnails.get(attachment).is_some())
    .cloned()
    .collect::<Vec<Attachment>>();

  for (index, attachment) in staged.iter().enumerate() {
    match s.thumbnails.get(attachment) {
      Some(image) => {
        let media = media.clone();

        let position = images.len();

        images.push(thumbnail(s, theme, index, attachment, &image).on_press(
          move |s: &mut State| {
            s.open_viewer(media.clone(), position);
          },
        ));
      }
      None => files.push((index, attachment)),
    }
  }

  let images = (!images.is_empty()).then(|| {
    row()
      .key("thumbnails")
      .w_full()
      .flex_wrap()
      .gap(space::SPACE_2)
      .mb(space::SPACE_3)
      .children(images)
  });

  let rows = files.len() + review.comments.len();

  let attachments = (rows > 0).then(|| {
    let shelved = rows > SHELF;

    let list = col()
      .key("attachments")
      .w_full()
      .gap(space::SPACE_1)
      .mb(space::SPACE_3)
      .children(files.into_iter().map(|(index, attachment)| {
        let directory = attachment
          .path()
          .parent()
          .map_or_default(ToString::to_string);

        row()
          .key(format!("attachment-{index}"))
          .w_full()
          .h(28.0)
          .gap(space::SPACE_2)
          .center_y()
          .help(attachment.to_string())
          .child(icon(&glyph::FILE, 14.0).color(p.ink_tertiary))
          .child(
            text(attachment.name().to_owned())
              .font(typography::BODY)
              .color(p.ink)
              .truncate_fade()
              .shrink(),
          )
          .child(
            text(directory)
              .font(typography::CAPTION)
              .color(p.ink_tertiary)
              .truncate_fade()
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .child(remove(theme, index, attachment))
      }))
      .children(
        review
          .comments
          .iter()
          .map(|comment| comment::staged(theme, comment)),
      );

    if shelved {
      list
        .h(ATTACHED)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(space::SPACE_6)
    } else {
      list
    }
  });

  let field = text_input(edit, typography::BODY)
    .key(s.field())
    .label(label)
    .placeholder(placeholder, p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .wrap_anywhere()
    .return_inserts_newline(s.preferences.send_key == SendKey::CommandEnter)
    .on_edit(|s: &mut State| &mut s.composed_mut().text)
    .on_submit(|s: &mut State, tx: &mut Tx| submit(s, tx));

  #[cfg(not(target_arch = "wasm32"))]
  let field =
    field.on_input_paste(|s: &mut State, content, _| s.paste_file(content));

  let answering = question.is_some_and(|(_, input)| input);

  let draft = s.sendable();

  let state = match (s.offline(), editing, draft) {
    (true, ..) | (false, true, false) => SendState::Empty,
    (false, true, true) => SendState::Update,
    (false, false, _) => SendState::new(
      draft && !answering,
      running.is_some(),
      running.is_some_and(|run| s.stopping(run, now)),
    ),
  };

  let answer = question.filter(|(_, input)| *input).map(|(id, _)| {
    Button::new(format!("question-{id}/submit"), "Submit")
      .variant(ButtonVariant::Primary)
      .size(ButtonSize::Sm)
      .build(theme)
      .on_press(|s: &mut State| s.submit(false))
  });

  col()
    .key("composer-editor")
    .w_full()
    .child(
      col()
        .w_full()
        .pt(space::SPACE_4)
        .px(space::SPACE_4)
        .pb(space::SPACE_2)
        .children(images)
        .children(attachments)
        .child(auto_grow(field, 2, 9))
        .cursor(Cursor::Text)
        .on_press(|s: &mut State, tx: &mut Tx| tx.focus(s.field(), false)),
    )
    .child(
      row()
        .w_full()
        .h(40.0)
        .px(space::SPACE_2)
        .pb(space::SPACE_2)
        .gap(space::SPACE_1_5)
        .center_y()
        .children((!cfg!(target_arch = "wasm32")).then(|| attach(theme)))
        .child(el().key("toolbar-spacer").grow(1.0))
        .child(picker::picker(s, theme))
        .children(context::context(s, theme))
        .children(answer)
        .children(s.thread().and_then(|_| {
          permissions::permissions(
            s,
            theme,
            typography::UI_STRONG,
            p.ink_secondary,
          )
        }))
        .child(
          send(
            theme,
            state,
            running,
            s.preferences.send_key,
            [s.follow_up(false), s.follow_up(true)],
            verb,
            submit,
          )
          .key(key),
        ),
    )
}

pub(crate) fn fresh(
  s: &State,
  theme: &Theme,
  thread: Option<ThreadId>,
) -> Option<El> {
  let p = theme.palette;

  let thread = thread.filter(|thread| s.fresh_in(*thread))?;

  Some(
    row()
      .key("fresh")
      .w_full()
      .pl(14.0)
      .pr(space::SPACE_1)
      .py(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .child(icon(&glyph::ERASER, 14.0).color(p.ink_tertiary))
      .child(
        col()
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .child(
            text("Your next message starts a fresh session")
              .font(typography::UI)
              .color(p.ink)
              .wrap(),
          )
          .child(
            text("The agent won't see earlier messages in this thread.")
              .font(typography::CAPTION)
              .color(p.ink_tertiary)
              .wrap(),
          ),
      )
      .child(
        Button::new("fresh-keep", "Keep the current session")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Ghost)
          .build(theme)
          .on_press(move |s: &mut State, tx: &mut Tx| {
            s.draft_in_mut(thread).fresh = false;
            tx.focus(s.field_of(thread), false);
          }),
      ),
  )
}

fn menu(s: &State, theme: &Theme) -> Option<El> {
  const OVERLAP: f32 = 17.0;

  const ROWS: usize = 9;

  let p = theme.palette;

  if s.selection == Selection::Automations {
    return None;
  }

  let completions = s.completions()?;

  let chosen = s.slash.at(&s.composed().text.text, completions.len());

  let start = chosen.saturating_sub(ROWS - 1);

  let rows = completions.iter().enumerate().skip(start).take(ROWS).map(
    |(index, completion)| {
      let (glyph, name, detail) = match completion {
        Completion::Btw => {
          (None, "/btw".to_owned(), "Same as /side".to_owned())
        }
        Completion::Clear => (
          None,
          "/clear".to_owned(),
          "Start a fresh session; earlier messages stay visible".to_owned(),
        ),
        Completion::Command(command) => (
          None,
          format!("/{}", command.name),
          command.description.clone(),
        ),
        Completion::File(path) => {
          let (directory, name) = path.rsplit_once('/').unwrap_or(("", path));
          (
            Some(icon(&glyph::FILE, 14.0).color(p.ink_tertiary)),
            name.to_owned(),
            directory.to_owned(),
          )
        }
        Completion::Side => (
          None,
          "/side".to_owned(),
          "Ask a side question in a new side chat".to_owned(),
        ),
      };

      selectable::selectable(
        row()
          .key(format!("slash-{index}"))
          .w_full()
          .h(30.0)
          .px(space::SPACE_2)
          .gap(space::SPACE_2)
          .center_y()
          .radius(radius::MD),
        p,
        index == chosen,
      )
      .children(glyph)
      .child(
        text(name)
          .font(typography::LABEL)
          .color(p.ink)
          .truncate_fade()
          .max_w(240.0)
          .shrink(),
      )
      .child(
        text(detail.clone())
          .font(typography::CAPTION)
          .color(p.ink_secondary)
          .truncate_fade()
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .help(detail),
      )
      .on_press(move |s: &mut State, tx: &mut Tx| {
        s.complete(index);
        tx.focus("composer", false);
      })
    },
  );

  let empty = completions.is_empty().then(|| {
    el().w_full().h(30.0).px(space::SPACE_2).center_y().child(
      text(if s.mention().is_none() {
        "No matching command."
      } else {
        match s.scope().and_then(|scope| s.files.get(&scope)) {
          Some(Listing::Failed) => "Could not list files.",
          Some(Listing::Loading) | None => "Searching workspace files...",
          Some(Listing::Ready(_)) => "No matching files.",
        }
      })
      .font(typography::CAPTION)
      .color(p.ink_secondary),
    )
  });

  Some(
    col()
      .key("slash-menu")
      .w_full()
      .px(space::SPACE_3)
      .mb(-OVERLAP)
      .child(
        col()
          .w_full()
          .padding(space::SPACE_1)
          .pb(OVERLAP + space::SPACE_1)
          .corners([radius::XL, radius::XL, 0.0, 0.0])
          .fill(p.surface_raised)
          .elevate(&shadow::pop(theme.palette))
          .children(rows)
          .children(empty),
      ),
  )
}

fn neighbor(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let (id, thread) = s.neighbor()?;

  let doing = if s.model.running(id).is_none() && thread.paused() {
    "has queued messages for this checkout"
  } else {
    "is working in this checkout too"
  };

  Some(
    row()
      .key("neighbor")
      .w_full()
      .h(32.0)
      .pl(14.0)
      .pr(space::SPACE_1)
      .gap(space::SPACE_2)
      .center_y()
      .child(status_glyph::status_glyph(theme, Status::of_thread(s, id)))
      .child(
        row()
          .gap(space::SPACE_1)
          .center_y()
          .shrink()
          .min_w(0.0)
          .child(
            text(line::flatten(&thread.title))
              .font(typography::UI)
              .color(p.ink)
              .truncate_fade()
              .shrink()
              .min_w(0.0)
              .help(thread.title.clone()),
          )
          .child(text(doing).font(typography::UI).color(p.ink_secondary)),
      )
      .child(el().grow(1.0))
      .child(
        Button::new("neighbor-open", "Open")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Ghost)
          .build(theme)
          .on_press(move |s: &mut State| s.select(Selection::Thread(id))),
      ),
  )
}

fn notice(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let harness = s.active();

  let probe = s.model.harnesses().get(&harness)?;

  let (title, detail) = unavailable(&s.label(&harness), probe)?;

  let sign_in = probe
    .auth
    .iter()
    .find(|method| method.kind == AuthKind::Agent)
    .filter(|_| probe.status == ProbeStatus::Unauthenticated)
    .map(|method| {
      let harness = harness.clone();

      let method = method.id.clone();

      Button::new("notice-sign-in", "Sign in")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Ghost)
        .build(theme)
        .on_press(move |s: &mut State| {
          s.sign_in(harness.clone(), method.clone());
        })
    });

  let status =
    if matches!(probe.status, ProbeStatus::Error | ProbeStatus::Missing)
      || probe.support == Some(Support::Broken)
    {
      Status::Failed
    } else {
      Status::NeedsYou
    };

  let detail = detail.map_or_else(
    || el().grow(1.0),
    |detail| {
      text(detail.clone())
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .truncate_fade()
        .help(detail)
    },
  );

  Some(
    row()
      .key("notice")
      .w_full()
      .h(32.0)
      .pl(14.0)
      .pr(space::SPACE_1)
      .gap(space::SPACE_2)
      .center_y()
      .child(status_glyph::status_glyph(theme, status))
      .child(text(title).font(typography::UI).color(p.ink))
      .child(detail)
      .children(sign_in)
      .child(
        Button::new("notice-refresh", "Refresh")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Ghost)
          .build(theme)
          .on_press(move |s: &mut State| s.probe(Some(harness.clone()))),
      )
      .child(
        Button::new("notice-setup", "Open provider setup")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Ghost)
          .build(theme)
          .on_press(|s: &mut State| {
            s.modal = Some(Modal::Settings(Pane::Providers));
          }),
      ),
  )
}

fn options(s: &State, theme: &Theme) -> El {
  row()
    .key("hero-options")
    .w_full()
    .pt(space::SPACE_1_5)
    .px(space::SPACE_1_5)
    .gap(space::SPACE_1)
    .center_y()
    .children(placement::placement(s, theme))
    .children(project(s, theme))
    .child(el().grow(1.0))
    .children(branch(s, theme))
    .children(permissions::permissions(
      s,
      theme,
      typography::UI,
      theme.palette.ink_tertiary,
    ))
}

fn project(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  if s.selection != Selection::Automations {
    return None;
  }

  let project = s.project();

  let scratch = s.model.scratch();

  let (glyph, label, unplaced) = match project {
    Some(project) if Some(project) != scratch => {
      (&glyph::FOLDER, s.project_name(project).to_owned(), false)
    }
    None if s.automation_draft.destination != Destination::Scratch => {
      return None;
    }
    _ => (
      &glyph::FOLDER_DASHED,
      mikage_protocol::Project::SCRATCH.to_owned(),
      true,
    ),
  };

  let menu = s
    .projects()
    .into_iter()
    .filter(|id| Some(*id) != scratch)
    .fold(PopupMenu::new(), |menu, id| {
      menu.item(
        PopupItem::new(id.to_string(), s.project_name(id))
          .checked(Some(id) == project),
      )
    })
    .separator()
    .item(
      PopupItem::new("scratch", mikage_protocol::Project::SCRATCH)
        .checked(unplaced),
    );

  Some(
    chip::chip(theme, Some(glyph), label, typography::UI, p.ink_tertiary)
      .key("automation-request-project")
      .max_w(200.0)
      .help("Project to set it up in")
      .hover_fill(p.fill_hover)
      .on_press(move |_: &mut State, tx: &mut Tx| {
        tx.popup_menu(
          menu.clone(),
          "automation-request-project",
          |s: &mut State, picked, _| match picked {
            Some("scratch") => s.automation_project(None),
            Some(picked) => {
              if let Ok(project) = picked.parse::<ProjectId>() {
                s.automation_project(Some(project));
              }
            }
            None => {}
          },
        );
      }),
  )
}

fn question(s: &State, theme: &Theme) -> Option<El> {
  const OVERLAP: f32 = 17.0;

  let p = theme.palette;

  let (id, approval) = s.question()?;

  Some(
    col()
      .key("question")
      .w_full()
      .px(space::SPACE_3)
      .mb(-OVERLAP)
      .child(
        col()
          .w_full()
          .pb(OVERLAP)
          .corners([radius::XL, radius::XL, 0.0, 0.0])
          .fill(p.surface_raised)
          .elevate(&shadow::pop(theme.palette))
          .child(approval::question(s, theme, id, approval, false)),
      ),
  )
}

pub(crate) fn queued(s: &State, theme: &Theme, thread: ThreadId) -> Option<El> {
  let p = theme.palette;

  let queued = s.queued(thread);

  if queued.is_empty() {
    return None;
  }

  let count = queued.len();

  let paused = s.paused(thread);

  let fold = format!("queued-{thread}");

  let whole = s.expanded.contains(&fold);

  let editing = s.edited(thread);

  let toggle = (count > FEW).then(|| {
    Button::new(
      "queued-more",
      if whole { "Show fewer" } else { "Show more" },
    )
    .size(ButtonSize::Sm)
    .variant(ButtonVariant::Quiet)
    .build(theme)
    .on_press(move |s: &mut State| s.toggle(&fold))
  });

  let resume = paused.then(|| {
    Button::new("resume", "Resume")
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Outline)
      .build(theme)
      .on_press(move |s: &mut State| {
        s.run(Command::Resume { thread });
      })
  });

  let header = row()
    .key(if paused { "paused" } else { "queued-count" })
    .w_full()
    .h(28.0)
    .pl(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
    .children(paused.then(|| icon(&glyph::PAUSE, 14.0).color(p.ink_tertiary)))
    .child(
      text(if paused {
        format!("Paused · {count} queued")
      } else {
        format!("{count} queued")
      })
      .font(if paused {
        typography::UI
      } else {
        typography::CAPTION
      })
      .color(p.ink_secondary)
      .grow(1.0),
    )
    .children(toggle)
    .children(resume);

  let shown = if whole { count } else { FEW };

  let rows = queued.into_iter().take(shown).map(|(run, data)| {
    let message = data.message();

    let free = editing != Some(run);

    let now = (free && !data.fresh && !data.steer).then(|| {
      Button::new(format!("queued-{run}/now"), "Send now")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .help(if paused {
          "Start a turn with this message"
        } else {
          "Send into the current turn"
        })
        .on_press(move |s: &mut State| {
          s.run(Command::SteerRun { run });
        })
    });

    let moves = [
      (false, "up", &glyph::CHEVRON_UP, "Move up"),
      (true, "down", &glyph::CHEVRON_DOWN, "Move down"),
    ]
    .into_iter()
    .filter(|_| free && count > 1)
    .map(|(down, name, glyph, help)| {
      let button = icon_button::tinted(
        theme,
        format!("queued-{run}/{name}"),
        (glyph, 12.0, p.ink_secondary),
        24.0,
        help,
      );

      match s.shift(run, down) {
        Some(command) => {
          button
            .group_opacity(0.0, 1.0)
            .on_press(move |s: &mut State| {
              s.run(command.clone());
            })
        }
        None => button.group_opacity(0.0, 0.4).disabled(true),
      }
    })
    .collect::<Vec<El>>();

    row()
      .key(format!("queued-{run}"))
      .w_full()
      .h(28.0)
      .pl(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .hover_group()
      .child(
        canvas(Shape::new().view_box(14.0, 14.0).stroke_svg(
          &status_glyph::circle(7.0, 7.0, 4.5),
          1.0,
          LineCap::Round,
          p.ink_tertiary,
        ))
        .size(14.0, 14.0),
      )
      .children(data.fresh.then(|| {
        text("New session")
          .font(typography::CAPTION)
          .color(p.ink_secondary)
      }))
      .child(
        text(line::flatten(&message))
          .font(typography::UI)
          .color(p.ink)
          .truncate_fade()
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .help(message),
      )
      .children(now)
      .child(row().children(moves))
      .child(
        icon_button::tinted(
          theme,
          format!("queued-{run}/edit"),
          (&glyph::PENCIL, 12.0, p.ink_secondary),
          24.0,
          "Edit in the composer  ⌥↑",
        )
        .label("Edit queued message")
        .on_press(move |s: &mut State, tx: &mut Tx| {
          s.within(thread, |s| s.edit_queued(run));
          tx.focus(s.field_of(thread), false);
        }),
      )
      .child(
        icon_button::tinted(
          theme,
          format!("queued-{run}/remove"),
          (&glyph::CROSS, 12.0, p.ink_secondary),
          24.0,
          "Remove",
        )
        .label("Remove queued message")
        .on_press(move |s: &mut State| s.dequeue(run)),
      )
  });

  let rows = col()
    .key("queued-rows")
    .w_full()
    .gap(space::SPACE_0_5)
    .children(rows);

  let rows = if shown > LONG {
    rows
      .h(QUEUE)
      .scroll(ScrollSpec::default())
      .scroll_edge_fade(space::SPACE_6)
  } else {
    rows
  };

  Some(
    col()
      .key("queued")
      .w_full()
      .px(space::SPACE_3)
      .mb(space::SPACE_2)
      .gap(space::SPACE_0_5)
      .child(header)
      .child(rows),
  )
}

fn remove(theme: &Theme, index: usize, attachment: &Attachment) -> El {
  let removed = attachment.clone();

  icon_button::tinted(
    theme,
    format!("attachment-{index}/remove"),
    (&glyph::CROSS, 12.0, theme.palette.ink_secondary),
    24.0,
    "Remove",
  )
  .label(format!("Remove {}", attachment.name()))
  .on_press(move |s: &mut State| s.detach(&removed))
}

pub(crate) fn send(
  theme: &Theme,
  state: SendState,
  running: Option<RunId>,
  key: SendKey,
  [follow_up, alternate]: [FollowUp; 2],
  verb: &str,
  submit: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
  let p = theme.palette;

  let glyph = |chord: &str| chord.replace("Enter", "↩");

  let arrow = |color: Color| icon(&glyph::ARROW_UP, 14.0).color(color);

  let square = || el().size(10.0, 10.0).radius(2.5).fill(p.on_primary);

  let button = el().size(32.0, 32.0).center().radius(radius::FULL);

  let follow = format!("{}  {}", follow_up.name(), glyph(key.send()));

  let follow = if alternate == follow_up {
    follow
  } else {
    format!(
      "{follow} · {}  {}",
      alternate.name(),
      glyph(key.alternate())
    )
  };

  match (state, running) {
    (SendState::Empty, _) => button
      .key("send")
      .fill(p.keycap)
      .child(arrow(p.ink_disabled)),
    (SendState::Follow, _) => button
      .key("send")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label(format!("{} message", follow_up.name()))
      .help(follow)
      .child(arrow(p.on_primary))
      .on_press(submit),
    (SendState::Send, _) => button
      .key("send")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label(verb)
      .help(format!("{verb}  {}", glyph(key.send())))
      .child(arrow(p.on_primary))
      .on_press(submit),
    (SendState::Stop, Some(run)) => button
      .key("stop")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label("Stop")
      .help("Stop  esc")
      .child(square())
      .on_press(move |s: &mut State| s.stop(run, unix_ms())),
    (SendState::Stop | SendState::Stopping, _) => button
      .key("stop")
      .fill(p.primary)
      .opacity(0.4)
      .help("Stopping…")
      .child(square()),
    (SendState::Update, _) => button
      .key("send")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label("Update queued message")
      .help(format!("Update queued message  {}", glyph(key.send())))
      .child(icon(&glyph::CHECK, 14.0).color(p.on_primary))
      .on_press(submit),
  }
}

fn submit(s: &mut State, tx: &mut Tx) {
  if !s.sendable() {
    return;
  }

  s.submit(false);

  s.minimap.jumped = None;

  tx.scroll_to_bottom("transcript");
}

fn thumbnail(
  s: &State,
  theme: &Theme,
  index: usize,
  attachment: &Attachment,
  image: &Image,
) -> El {
  let p = theme.palette;

  el()
    .key(format!("attachment-{index}"))
    .size(THUMBNAIL, THUMBNAIL)
    .radius(radius::LG)
    .clip_rounded(radius::LG)
    .fill(p.surface_soft)
    .pixels_fit(image.pixels(), SurfaceFit::Fill)
    .label(attachment.name().to_owned())
    .help(attachment.to_string())
    .cursor(Cursor::Pointer)
    .hover_group()
    .children(
      attachment
        .video()
        .then(|| play_mark::play_mark(24.0, s.thumbnails.duration(attachment))),
    )
    .child(
      remove(theme, index, attachment)
        .size(20.0, 20.0)
        .radius(radius::FULL)
        .fill(p.surface_float)
        .group_opacity(0.0, 1.0)
        .pin(None, Some(space::SPACE_1), Some(space::SPACE_1), None),
    )
}

pub(crate) fn unavailable(
  harness: &str,
  probe: &Probe,
) -> Option<(String, Option<String>)> {
  match probe.status {
    ProbeStatus::Checking | ProbeStatus::Ready => {
      let version = probe.version.as_deref()?;

      match probe.support? {
        Support::Broken => {
          Some((format!("{harness} {version} is known to be broken"), None))
        }
        Support::Limited | Support::Supported => None,
        Support::Unsupported => {
          Some((format!("{harness} {version} is unsupported"), None))
        }
      }
    }
    ProbeStatus::Disabled => Some((format!("{harness} is turned off"), None)),
    ProbeStatus::Error => {
      Some((format!("{harness} is unavailable"), probe.message.clone()))
    }
    ProbeStatus::Missing => {
      Some((format!("{harness} is not installed"), probe.message.clone()))
    }
    ProbeStatus::Warning => {
      Some((format!("{harness} needs attention"), probe.message.clone()))
    }
    ProbeStatus::Unauthenticated => Some((
      format!("Sign in to {harness}"),
      probe.auth.first().map(|method| {
        match (&method.description, &method.kind) {
          (Some(description), _) => description.clone(),
          (None, AuthKind::Agent) => method.name.clone(),
          (None, AuthKind::Terminal { command }) => {
            format!("Run `{command}` in a terminal")
          }
        }
      }),
    )),
  }
}

fn worktree(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let id = s.thread()?;

  let thread = s.model.threads().get(&id)?;

  let (adding, failed) = if s.model.in_checkout(id) {
    ("Opening checkout", "Checkout could not be opened")
  } else {
    ("Creating worktree", "Worktree setup failed")
  };

  let (status, title, detail) = match &thread.worktree_state {
    WorktreeState::Adding | WorktreeState::Setup { command: None } => {
      (Status::Working, adding.to_owned(), None)
    }
    WorktreeState::Failed { message } => {
      (Status::Failed, failed.to_owned(), Some(message.clone()))
    }
    WorktreeState::Ready | WorktreeState::Removed => return None,
    WorktreeState::Setup {
      command: Some(command),
    } => (
      Status::Working,
      "Setting up".to_owned(),
      Some(command.clone()),
    ),
  };

  Some(
    row()
      .key("worktree-notice")
      .w_full()
      .h(32.0)
      .pl(14.0)
      .pr(space::SPACE_3)
      .gap(space::SPACE_2)
      .center_y()
      .child(status_glyph::status_glyph(theme, status))
      .child(text(title).font(typography::UI).color(p.ink))
      .children(detail.map(|detail| {
        text(detail.lines().next().unwrap_or_default().to_owned())
          .font(typography::MONO_SM)
          .color(p.ink_tertiary)
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .truncate_fade()
          .help(detail)
      })),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn unavailable() {
    #[track_caller]
    fn case(
      status: ProbeStatus,
      support: Option<Support>,
      auth: Vec<AuthMethod>,
      expected: Option<(&str, Option<&str>)>,
    ) {
      assert_eq!(
        super::unavailable(
          "foo",
          &Probe {
            account: None,
            auth,
            message: Some("bar".into()),
            options: Vec::new(),
            status,
            support,
            version: Some("1.2".into()),
          },
        ),
        expected.map(|(title, detail)| (title.into(), detail.map(Into::into))),
      );
    }

    let method = |description: Option<&str>, kind: AuthKind| AuthMethod {
      description: description.map(Into::into),
      id: "baz".into(),
      kind,
      name: "qux".into(),
    };

    case(ProbeStatus::Checking, None, Vec::new(), None);
    case(ProbeStatus::Ready, None, Vec::new(), None);
    case(
      ProbeStatus::Ready,
      Some(Support::Broken),
      Vec::new(),
      Some(("foo 1.2 is known to be broken", None)),
    );
    case(ProbeStatus::Ready, Some(Support::Limited), Vec::new(), None);
    case(
      ProbeStatus::Ready,
      Some(Support::Supported),
      Vec::new(),
      None,
    );
    case(
      ProbeStatus::Ready,
      Some(Support::Unsupported),
      Vec::new(),
      Some(("foo 1.2 is unsupported", None)),
    );
    case(
      ProbeStatus::Disabled,
      None,
      Vec::new(),
      Some(("foo is turned off", None)),
    );
    case(
      ProbeStatus::Error,
      None,
      Vec::new(),
      Some(("foo is unavailable", Some("bar"))),
    );
    case(
      ProbeStatus::Missing,
      None,
      Vec::new(),
      Some(("foo is not installed", Some("bar"))),
    );
    case(
      ProbeStatus::Warning,
      None,
      Vec::new(),
      Some(("foo needs attention", Some("bar"))),
    );
    case(
      ProbeStatus::Unauthenticated,
      None,
      Vec::new(),
      Some(("Sign in to foo", None)),
    );
    case(
      ProbeStatus::Unauthenticated,
      None,
      vec![method(None, AuthKind::Agent)],
      Some(("Sign in to foo", Some("qux"))),
    );
    case(
      ProbeStatus::Unauthenticated,
      None,
      vec![method(
        None,
        AuthKind::Terminal {
          command: "foo login".into(),
        },
      )],
      Some(("Sign in to foo", Some("Run `foo login` in a terminal"))),
    );
    case(
      ProbeStatus::Unauthenticated,
      None,
      vec![method(Some("quux"), AuthKind::Agent)],
      Some(("Sign in to foo", Some("quux"))),
    );
  }
}
