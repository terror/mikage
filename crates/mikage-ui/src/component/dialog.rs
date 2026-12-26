use super::*;

pub(crate) const CONFIRM: f32 = 448.0;

const JOBS: &str = "This ends what is running in your terminals and clears \
                    their history.";

pub(crate) const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

const TURNS: &str = "The new version restarts the server, which ends the \
                     turns that are running. Their history is kept, and you \
                     can send to them again.";

pub(crate) fn cancel(theme: &Theme, key: &str) -> El {
  dismiss(theme, key, "Cancel")
}

fn confirm(
  s: &State,
  theme: &Theme,
  window: f32,
  confirm: &Confirm,
) -> Option<El> {
  let ConfirmSpec {
    action,
    body,
    dismiss,
    key,
    title,
    variant,
    width,
  } = spec(s, confirm)?;

  let confirm = confirm.clone();

  Some(shell(
    theme,
    key,
    [width, window],
    heading(theme, &title, &body),
    [
      self::dismiss(theme, key, dismiss),
      Button::new(format!("{key}-confirm"), action)
        .size(ButtonSize::Md)
        .variant(variant)
        .build(theme)
        .on_press(move |s: &mut State, tx: &mut Tx| {
          s.confirm(confirm.clone(), tx);
        }),
    ],
  ))
}

fn counted(count: usize, noun: &str) -> String {
  let plural = if count == 1 { "" } else { "s" };

  format!("{count} {noun}{plural}")
}

fn dismiss(theme: &Theme, key: &str, label: &str) -> El {
  Button::new(format!("{key}-cancel"), label)
    .size(ButtonSize::Md)
    .variant(ButtonVariant::Outline)
    .build(theme)
    .on_press(State::close_top)
}

pub(crate) fn dialog(
  s: &State,
  theme: &Theme,
  [window, height]: [f32; 2],
) -> Option<El> {
  match s.overlays.dialog.as_ref()? {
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

  modal::modal(theme, key, State::close_top, card).center()
}

fn spec(s: &State, confirm: &Confirm) -> Option<ConfirmSpec> {
  Some(match confirm {
    Confirm::CloseTerminal { id, .. } => {
      s.drawer()?.terminal(*id)?;

      ConfirmSpec::new(
        "close-terminal",
        format!("Close terminal \u{201c}Terminal {id}\u{201d}?"),
        "This stops the running process and clears its history.",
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

      ConfirmSpec::new("commit", format!("Commit to {branch}?"), body, action)
        .primary()
    }
    Confirm::Push { branch, .. } => ConfirmSpec::new(
      "commit",
      format!("Push {branch}?"),
      format!("This pushes your commits straight to {branch}."),
      "Push",
    )
    .primary(),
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

      ConfirmSpec::new("delete", title, body, "Confirm")
    }
    Confirm::McpServer(server) => ConfirmSpec::new(
      "mcp-remove",
      format!("Remove the MCP server \u{201c}{server}\u{201d}?"),
      "Its settings and stored secrets are removed, and new agent sessions \
       stop getting it.",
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

      ConfirmSpec::new("instance", title, body, action).width(480.0)
    }
    Confirm::Quit => ConfirmSpec::new(
      "quit",
      format!(
        "Quit and stop {}?",
        counted(s.drawers.jobs(), "terminal job")
      ),
      JOBS,
      "Quit",
    ),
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

      ConfirmSpec::new(
        "remove",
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
    Confirm::Restart => {
      let (stopped, body) = [
        (s.busy(), "running conversation", TURNS),
        (s.drawers.jobs(), "terminal job", JOBS),
      ]
      .into_iter()
      .filter(|(count, ..)| *count > 0)
      .map(|(count, noun, body)| (counted(count, noun), body))
      .unzip::<String, &str, Vec<String>, Vec<&str>>();

      ConfirmSpec::new(
        "restart",
        format!("Restart and stop {}?", stopped.join(" and ")),
        body.join(" "),
        "Restart",
      )
      .dismiss("Not now")
    }
  })
}
