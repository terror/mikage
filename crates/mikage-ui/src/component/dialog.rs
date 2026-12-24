use super::*;

pub(crate) const CONFIRM: f32 = 448.0;

pub(crate) const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

pub(crate) fn cancel(theme: &Theme, key: &str) -> El {
  dismiss(theme, key, "Cancel")
}

fn confirm(
  s: &State,
  theme: &Theme,
  window: f32,
  confirm: &Confirm,
) -> Option<El> {
  let (key, width, title, body, action) = match confirm {
    Confirm::CloseTerminal { id, .. } => {
      s.drawer()?.terminal(*id)?;

      (
        "close-terminal",
        CONFIRM,
        format!("Close terminal \u{201c}Terminal {id}\u{201d}?"),
        "This stops the running process and clears its history.".to_owned(),
        "Confirm",
      )
    }
    Confirm::Commit {
      branch, publish, ..
    } => {
      let (body, action) = if *publish == Publish::Commit {
        (
          format!(
            "This commits straight to {branch}. It includes every changed \
             file, also ones the agent didn\u{2019}t touch."
          ),
          "Commit",
        )
      } else {
        (
          format!(
            "This commits and pushes straight to {branch}. It includes every \
             changed file, also ones the agent didn\u{2019}t touch."
          ),
          "Commit and push",
        )
      };

      (
        "commit",
        CONFIRM,
        format!("Commit to {branch}?"),
        body,
        action,
      )
    }
    Confirm::Push { branch, .. } => (
      "commit",
      CONFIRM,
      format!("Push {branch}?"),
      format!("This pushes your commits straight to {branch}."),
      "Push",
    ),
    Confirm::DeleteThreads(threads) => {
      let (title, body) = match threads.as_slice() {
        [id] => (
          format!(
            "Delete thread \u{201c}{}\u{201d}?",
            line::flatten(&s.model.threads().get(id)?.title)
          ),
          "This permanently clears conversation history for this thread.",
        ),
        threads => (
          match threads
            .iter()
            .filter(|thread| s.model.threads().contains_key(thread))
            .count()
          {
            1 => "Delete 1 thread?".to_owned(),
            count => format!("Delete {count} threads?"),
          },
          "This permanently clears conversation history for these threads.",
        ),
      };

      ("delete", CONFIRM, title, body.to_owned(), "Confirm")
    }
    Confirm::McpServer(server) => (
      "mcp-remove",
      CONFIRM,
      format!("Remove the MCP server \u{201c}{server}\u{201d}?"),
      "Its settings and stored secrets are removed, and new agent sessions \
       stop getting it."
        .to_owned(),
      "Remove",
    ),
    Confirm::Provider { action, harness } => {
      let label = s.label(harness);

      let (title, body, action) = match action {
        ProviderAction::Remove => (
          format!("Remove the {label} provider?"),
          "Its saved settings, including its binary path, arguments and \
           variables, are removed. Threads that used it keep their history.",
          "Remove",
        ),
        ProviderAction::Reset => (
          format!("Reset the {label} provider to its defaults?"),
          "Its label, binary path, arguments, variables and model \
           preferences return to the built-in ones.",
          "Reset",
        ),
      };

      ("instance", 480.0, title, body.to_owned(), action)
    }
    Confirm::RemoveProject(id) => {
      let project = s.model.projects().get(id)?;

      let threads = s.model.threads_of(*id).count();

      let name = &project.name;

      let (title, deleted) = match threads {
        0 => (
          format!("Remove project \u{201c}{name}\u{201d}?"),
          "Its scheduled tasks are deleted.",
        ),
        1 => (
          format!(
            "Remove project \u{201c}{name}\u{201d} and delete its 1 thread?"
          ),
          "That thread, its worktree and the project's scheduled tasks \
           are deleted.",
        ),
        _ => (
          format!(
            "Remove project \u{201c}{name}\u{201d} and delete its {threads} \
             threads?"
          ),
          "Those threads, their worktrees and the project's scheduled tasks \
           are deleted.",
        ),
      };

      (
        "remove",
        CONFIRM,
        title,
        format!(
          "Path: {}. {deleted} Worktrees with uncommitted changes are kept, \
           and the files in the project folder stay on disk. This action \
           cannot be undone.",
          project.root,
        ),
        "Remove",
      )
    }
    Confirm::Restart => (
      "restart",
      CONFIRM,
      match s.busy() {
        1 => "Restart and stop 1 running conversation?".to_owned(),
        count => format!("Restart and stop {count} running conversations?"),
      },
      "The new version restarts the server, which ends the turns that are \
       running. Their history is kept, and you can send to them again."
        .to_owned(),
      "Restart",
    ),
  };

  let variant =
    if matches!(confirm, Confirm::Commit { .. } | Confirm::Push { .. }) {
      ButtonVariant::Primary
    } else {
      ButtonVariant::Danger
    };

  let dismiss = if *confirm == Confirm::Restart {
    "Not now"
  } else {
    "Cancel"
  };

  let confirm = confirm.clone();

  Some(shell(
    theme,
    key,
    [width, window],
    heading(theme, &title, &body),
    [
      self::dismiss(theme, key, dismiss),
      Button::new(format!("{key}-confirm"), action)
        .variant(variant)
        .build(theme)
        .on_press(move |s: &mut State, tx: &mut Tx| {
          s.confirm(confirm.clone(), tx);
        }),
    ],
  ))
}

fn dismiss(theme: &Theme, key: &str, label: &str) -> El {
  Button::new(format!("{key}-cancel"), label)
    .variant(ButtonVariant::Outline)
    .build(theme)
    .on_press(|s: &mut State| s.dialog = None)
}

pub(crate) fn dialog(
  s: &State,
  theme: &Theme,
  [window, height]: [f32; 2],
) -> Option<El> {
  match s.dialog.as_ref()? {
    Dialog::AddProject(form) => {
      Some(project_form::project_form(theme, window, form))
    }
    Dialog::AddProvider(adding) => {
      Some(adding::adding(s, theme, window, adding))
    }
    Dialog::Commit(dialog) => commit::commit(s, theme, window, dialog),
    Dialog::Confirm(confirm) => self::confirm(s, theme, window, confirm),
    Dialog::McpServer(form) => {
      Some(mcp_servers::form(theme, [window, height], form))
    }
    Dialog::Rewind(run) => rewind::rewind(s, theme, window, *run),
    Dialog::Snooze(form) => Some(triage::custom(s, theme, window, form)),
  }
}

pub(crate) fn heading(theme: &Theme, title: &str, body: &str) -> El {
  let p = theme.palette;

  col()
    .gap(space::SPACE_2)
    .child(
      text(title.to_owned())
        .font(TITLE)
        .color(p.ink)
        .wrap_anywhere()
        .w_full(),
    )
    .child(
      text(body.to_owned())
        .font(typography::ROW)
        .color(p.ink_secondary)
        .wrap()
        .w_full(),
    )
}

pub(crate) fn shell(
  theme: &Theme,
  key: &str,
  [width, window]: [f32; 2],
  content: El,
  buttons: impl IntoIterator<Item = El>,
) -> El {
  let p = theme.palette;

  let card = el()
    .key(format!("{key}-dialog"))
    .role("dialog")
    .cursor(Cursor::Default)
    .on_press(|_: &mut State| {})
    .w(width.min(window - space::SPACE_8))
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.palette))
    .child(
      col()
        .w_full()
        .clip_rounded(radius::XL)
        .child(content.w_full().px(space::SPACE_6).py(space::SPACE_6))
        .child(hairline(p.line))
        .child(
          row()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_4)
            .gap(space::SPACE_2)
            .justify_end()
            .fill(p.ink.alpha(0.022))
            .children(buttons),
        ),
    );

  modal::modal(theme, key, |s| s.dialog = None, card).center()
}
