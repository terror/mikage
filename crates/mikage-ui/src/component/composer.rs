use super::*;

const PLACEHOLDER: &str = "Ask anything. @ files, / commands";

pub(crate) const WIDTH: f32 = 652.0;

pub(crate) fn composer(s: &State, theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let thread = s.thread();

  let running = thread.and_then(|thread| s.running(thread));

  let pending = thread.and_then(|thread| s.pending(thread));

  let shown = s.approval().is_some();

  let strip = match (shown, pending, running) {
    (false, Some(_), _) => Some(held(theme)),
    (false, None, Some(run)) => Some(strip(s, theme, run, now)),
    _ => worktree(s, theme).or_else(|| notice(s, theme)),
  };

  let face = match pending.filter(|_| shown) {
    Some((id, data)) => approval::approval(s, theme, id, data, now),
    None => editor(s, theme, running, now),
  };

  let mut card = col()
    .key("composer-card")
    .w_full()
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::float(theme.dark))
    .motion(motion::REFLOW);

  if let Some(strip) = strip {
    card = card.child(strip).child(hairline(p.line));
  }

  let (options, config) = s.options();

  let below =
    picker::mode(theme, "mode", (s.active(), options, &config)).map(|mode| {
      row()
        .w_full()
        .pt(space::SPACE_1)
        .px(space::SPACE_2)
        .child(el().grow(1.0))
        .child(mode)
    });

  col()
    .w_full()
    .children(menu(s, theme))
    .children(thread.and_then(|thread| queued(s, theme, thread)))
    .child(card.child(face))
    .children(below)
}

fn attach(theme: &Theme) -> El {
  let p = theme.palette;

  el()
    .key("attach")
    .size(28.0, 28.0)
    .center()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label("Attach files")
    .help("Attach files")
    .child(icon(&glyph::PAPERCLIP, 16.0).color(p.ink_secondary))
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

  let (branches, current) = s.branches.get(&project)?;

  let label = s.base.clone().or_else(|| current.clone())?;

  let menu = branches
    .iter()
    .take(40)
    .fold(PopupMenu::new(), |menu, branch| {
      menu.item(PopupItem::new(branch.clone(), branch))
    });

  let current = current.clone();

  Some(
    chip::chip(
      theme,
      Some(&glyph::BRANCH),
      label,
      typography::UI,
      p.ink_tertiary,
    )
    .key("branch")
    .max_w(200.0)
    .help("Branch to start from")
    .hover_fill(p.fill_hover)
    .on_press(move |_: &mut State, tx: &mut Tx| {
      let current = current.clone();

      tx.popup_menu(menu.clone(), "branch", move |s: &mut State, picked, _| {
        if let Some(picked) = picked.map(ToString::to_string) {
          s.base = (Some(&picked) != current.as_ref()).then_some(picked);
        }
      });
    }),
  )
}

fn editor(s: &State, theme: &Theme, running: Option<RunId>, now: i64) -> El {
  let p = theme.palette;

  let draft = !s.composer.text.trim().is_empty();

  let placeholder = match (s.offline(), running) {
    (true, _) => "Offline. Your draft is kept.",
    (false, Some(_)) => "Running · esc to stop",
    (false, None) => PLACEHOLDER,
  };

  let attachments = (!s.attachments.is_empty()).then(|| {
    col()
      .key("attachments")
      .w_full()
      .gap(space::SPACE_1)
      .mb(space::SPACE_3)
      .children(s.attachments.iter().enumerate().map(|(index, attachment)| {
        let directory = attachment
          .path()
          .parent()
          .map_or_default(ToString::to_string);

        let removed = attachment.clone();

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
          .child(
            el()
              .key(format!("attachment-{index}/remove"))
              .size(24.0, 24.0)
              .center()
              .radius(radius::MD)
              .hover_fill(p.fill_hover)
              .press_fill(p.fill_press)
              .hover_motion(Anim::INSTANT, Anim::INSTANT)
              .label(format!("Remove {}", attachment.name()))
              .help("Remove")
              .child(icon(&glyph::CROSS, 12.0).color(p.ink_secondary))
              .on_press(move |s: &mut State| s.detach(&removed)),
          )
      }))
  });

  let field = text_input(&s.composer, typography::BODY)
    .key("composer")
    .label("Prompt")
    .placeholder(placeholder, p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .return_inserts_newline(s.send_key == SendKey::CommandEnter)
    .on_edit(|s: &mut State| &mut s.composer)
    .on_submit(|s: &mut State, tx: &mut Tx| submit(s, tx));

  let follow_up = if s.thread().and_then(|thread| s.pending(thread)).is_some() {
    format!("{} to decline and queue", s.send_key.send())
  } else {
    format!(
      "{} to queue · {} to steer",
      s.send_key.send(),
      s.send_key.steer(),
    )
  };

  let state = if s.offline() {
    SendState::Empty
  } else {
    SendState::new(
      draft,
      running.is_some(),
      running.is_some_and(|run| s.stopping(run, now)),
    )
  };

  col()
    .key("composer-editor")
    .w_full()
    .child(
      col()
        .w_full()
        .pt(space::SPACE_4)
        .px(space::SPACE_4)
        .pb(space::SPACE_2)
        .children(attachments)
        .child(auto_grow(field, 2, 9)),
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
        .children(branch(s, theme))
        .child(el().key("toolbar-spacer").grow(1.0))
        .children(running.map(|_| {
          text(follow_up)
            .key("follow-up")
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .truncate_fade()
            .shrink()
            .min_w(0.0)
        }))
        .child(picker::picker(s, theme))
        .child(send(theme, state, running, s.send_key).key("send")),
    )
}

fn held(theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("strip")
    .w_full()
    .h(32.0)
    .pl(14.0)
    .pr(space::SPACE_1)
    .gap(space::SPACE_2)
    .center_y()
    .child(status_glyph::status_glyph(theme, Status::NeedsYou))
    .child(text("Waiting for you").font(typography::UI).color(p.ink))
    .child(el().grow(1.0))
    .child(
      Button::new("review", "Review")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .keys(&["⌘", "⇧", "A"])
        .build(theme)
        .on_press(|s: &mut State| s.review = true),
    )
}

fn menu(s: &State, theme: &Theme) -> Option<El> {
  const OVERLAP: f32 = 17.0;

  const ROWS: usize = 9;

  let p = theme.palette;

  let completions = s.completions()?;

  let chosen = s
    .slash
    .get(&s.composer.text)
    .min(completions.len().saturating_sub(1));

  let start = chosen.saturating_sub(ROWS - 1);

  let rows = completions.iter().enumerate().skip(start).take(ROWS).map(
    |(index, completion)| {
      let (glyph, name, detail) = match completion {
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
      };

      row()
        .key(format!("slash-{index}"))
        .w_full()
        .h(30.0)
        .px(space::SPACE_2)
        .gap(space::SPACE_2)
        .center_y()
        .radius(radius::MD)
        .fill(if index == chosen {
          p.fill_selected
        } else {
          Color::TRANSPARENT
        })
        .hover_fill(if index == chosen {
          p.fill_selected
        } else {
          p.fill_hover
        })
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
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
      text(match s.mention() {
        None => "No matching command.",
        Some(_)
          if s
            .scope()
            .and_then(|scope| s.files.get(&scope))
            .is_some_and(Option::is_some) =>
        {
          "No matching files."
        }
        Some(_) => "Searching workspace files...",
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
          .elevate(&shadow::pop(theme.dark))
          .children(rows)
          .children(empty),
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
          .on_press(|s: &mut State| s.settings = Some(Pane::Providers)),
      ),
  )
}

fn queued(s: &State, theme: &Theme, thread: ThreadId) -> Option<El> {
  let p = theme.palette;

  let queued = s.queued(thread);

  if queued.is_empty() {
    return None;
  }

  let paused = s.paused(thread).then(|| {
    row()
      .key("paused")
      .w_full()
      .h(28.0)
      .pl(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .child(icon(&glyph::PAUSE, 14.0).color(p.ink_tertiary))
      .child(
        text(format!("Paused · {} queued", queued.len()))
          .font(typography::UI)
          .color(p.ink_secondary)
          .grow(1.0),
      )
      .child(
        Button::new("resume", "Resume")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Outline)
          .build(theme)
          .on_press(move |s: &mut State| s.resume(thread)),
      )
  });

  let rows = queued.into_iter().map(|(run, data)| {
    let prompt = data.prompt.lines().next().unwrap_or_default().to_owned();

    row()
      .key(format!("queued-{run}"))
      .w_full()
      .h(28.0)
      .pl(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .child(
        canvas(Shape::new().view_box(14.0, 14.0).stroke_svg(
          &status_glyph::circle(7.0, 7.0, 4.5),
          1.0,
          LineCap::Round,
          p.ink_tertiary,
        ))
        .size(14.0, 14.0),
      )
      .child(
        text("Queued")
          .font(typography::CAPTION)
          .color(p.ink_secondary),
      )
      .child(
        text(prompt)
          .font(typography::UI)
          .color(p.ink)
          .truncate_fade()
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .help(data.prompt.clone()),
      )
      .child(
        el()
          .key(format!("queued-{run}/remove"))
          .size(24.0, 24.0)
          .center()
          .radius(radius::MD)
          .hover_fill(p.fill_hover)
          .press_fill(p.fill_press)
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .label("Remove queued message")
          .help("Remove")
          .child(icon(&glyph::CROSS, 12.0).color(p.ink_secondary))
          .on_press(move |s: &mut State| s.dequeue(run)),
      )
  });

  Some(
    col()
      .key("queued")
      .w_full()
      .px(space::SPACE_3)
      .mb(space::SPACE_2)
      .gap(space::SPACE_0_5)
      .children(paused)
      .children(rows),
  )
}

fn send(
  theme: &Theme,
  state: SendState,
  running: Option<RunId>,
  key: SendKey,
) -> El {
  let p = theme.palette;

  let glyph = |chord: &str| chord.replace("Enter", "↩");

  let arrow = |color: Color| icon(&glyph::ARROW_UP, 14.0).color(color);

  let square = || el().size(10.0, 10.0).radius(2.5).fill(p.on_primary);

  let button = el()
    .size(32.0, 32.0)
    .center()
    .radius(radius::FULL)
    .hover_motion(Anim::INSTANT, Anim::INSTANT);

  match (state, running) {
    (SendState::Empty, _) => button
      .key("send")
      .fill(p.keycap)
      .child(arrow(p.ink_disabled)),
    (SendState::Queue, _) => button
      .key("send")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label("Queue")
      .help(format!(
        "Queue  {} · Steer  {}",
        glyph(key.send()),
        glyph(key.steer()),
      ))
      .child(arrow(p.on_primary))
      .on_press(submit),
    (SendState::Send, _) => button
      .key("send")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label("Send")
      .help(format!("Send  {}", glyph(key.send())))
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
  }
}

fn strip(s: &State, theme: &Theme, run: RunId, now: i64) -> El {
  let p = theme.palette;

  let data = &s.model.runs()[&run];

  let items = s.streams.get(&run).unwrap_or(&data.transcript).items();

  let elapsed = s
    .timings
    .get(&run)
    .map(|timing| timing.elapsed(now).clock());

  let thinking = matches!(items.last(), Some(Item::Thought { .. }) | None);

  let latest = items.iter().rev().find_map(|item| match item {
    Item::ToolCall { title, .. } => Some(title.clone()),
    _ => None,
  });

  let mut strip = row()
    .key("strip")
    .w_full()
    .h(32.0)
    .px(14.0)
    .gap(space::SPACE_2)
    .center_y()
    .child(status_glyph::status_glyph(theme, Status::Working));

  let dot = || text("·").font(typography::UI).color(p.ink_tertiary);

  let ignored = s.ignored(run, now);

  if s.stopping(run, now) || ignored {
    strip = strip.child(
      text(if ignored {
        "Not responding to stop"
      } else {
        "Stopping…"
      })
      .font(typography::UI)
      .color(p.ink_secondary),
    );
  } else {
    strip = strip.child(shimmer::shimmer(
      theme,
      "status",
      if thinking { "Thinking" } else { "Working" },
      typography::UI,
    ));
  }

  if let Some(elapsed) = elapsed {
    strip = strip.child(dot()).child(
      text(elapsed)
        .font(typography::MONO_SM)
        .color(p.ink_tertiary),
    );
  }

  if !thinking && let Some(latest) = latest {
    strip = strip.child(dot()).child(
      text(latest)
        .font(typography::UI)
        .color(p.ink_secondary)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    );
  }

  strip = strip.child(el().grow(1.0));

  if ignored {
    return strip.child(
      Button::new("force-stop", "Force stop")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Danger)
        .build(theme)
        .on_press(move |s: &mut State| s.force_stop(run)),
    );
  }

  strip.child(
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(keycap::keycap(theme, &["esc"]))
      .child(
        text("to stop")
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
      ),
  )
}

fn submit(s: &mut State, tx: &mut Tx) {
  if s.composer.text.trim().is_empty() {
    return;
  }

  s.submit(false);

  tx.scroll_to_bottom("transcript");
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

  let thread = s.model.threads().get(&s.thread()?)?;

  let (status, title, detail) = match &thread.worktree_state {
    WorktreeState::Adding => {
      (Status::Working, "Creating worktree".to_owned(), None)
    }
    WorktreeState::Failed { message } => (
      Status::Failed,
      "Worktree setup failed".to_owned(),
      Some(message.clone()),
    ),
    WorktreeState::Ready => return None,
    WorktreeState::Setup { command } => (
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
            support: None,
            version: None,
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

    case(ProbeStatus::Checking, Vec::new(), None);
    case(ProbeStatus::Ready, Vec::new(), None);
    case(
      ProbeStatus::Disabled,
      Vec::new(),
      Some(("foo is turned off", None)),
    );
    case(
      ProbeStatus::Error,
      Vec::new(),
      Some(("foo is unavailable", Some("bar"))),
    );
    case(
      ProbeStatus::Missing,
      Vec::new(),
      Some(("foo is not installed", Some("bar"))),
    );
    case(
      ProbeStatus::Warning,
      Vec::new(),
      Some(("foo needs attention", Some("bar"))),
    );
    case(
      ProbeStatus::Unauthenticated,
      Vec::new(),
      Some(("Sign in to foo", None)),
    );
    case(
      ProbeStatus::Unauthenticated,
      vec![method(None, AuthKind::Agent)],
      Some(("Sign in to foo", Some("qux"))),
    );
    case(
      ProbeStatus::Unauthenticated,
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
      vec![method(Some("quux"), AuthKind::Agent)],
      Some(("Sign in to foo", Some("quux"))),
    );
  }

  #[test]
  fn unavailable_version() {
    #[track_caller]
    fn case(support: Support, expected: Option<&str>) {
      assert_eq!(
        super::unavailable(
          "foo",
          &Probe {
            account: None,
            auth: Vec::new(),
            message: None,
            options: Vec::new(),
            status: ProbeStatus::Ready,
            support: Some(support),
            version: Some("1.2".into()),
          },
        ),
        expected.map(|title| (title.into(), None)),
      );
    }

    case(Support::Broken, Some("foo 1.2 is known to be broken"));
    case(Support::Limited, None);
    case(Support::Supported, None);
    case(Support::Unsupported, Some("foo 1.2 is unsupported"));
  }
}
