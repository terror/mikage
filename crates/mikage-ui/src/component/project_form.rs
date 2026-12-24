use super::*;

const LOCATION: &str = "add-project-location";

pub(crate) const SUBJECT: &str = "add-project-subject";

const WIDTH: f32 = 480.0;

pub(crate) fn project_form(
  theme: &Theme,
  window: f32,
  form: &AddProject,
) -> El {
  let p = theme.palette;

  let (title, body, subject, placeholder, location, action, sending) =
    match form.kind {
      AddKind::Clone => (
        "Clone from URL",
        "Clone a Git repository and add it as a project.",
        "Git URL",
        "Enter Git clone URL",
        "Destination",
        "Clone",
        "Cloning\u{2026}",
      ),
      AddKind::New => (
        "New project",
        "Start a new Git repository from a name.",
        "Name",
        "Project name",
        "Location",
        "Create",
        "Creating\u{2026}",
      ),
    };

  let labelled = |label: &str, control: El| {
    col()
      .w_full()
      .gap(space::SPACE_1_5)
      .child(
        text(label.to_owned())
          .font(typography::LABEL)
          .color(p.ink_secondary),
      )
      .child(control)
  };

  let input = |key: &'static str,
               label: &str,
               edit: &TextEdit,
               placeholder: &str,
               lens: fn(&mut AddProject) -> &mut TextEdit| {
    field::field(theme).grow(1.0).shrink().min_w(0.0).child(
      text_input(edit, typography::UI)
        .single_line()
        .key(key)
        .label(label.to_owned())
        .placeholder(placeholder.to_owned(), p.ink_tertiary)
        .color(p.ink)
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .on_edit_opt(move |s: &mut State| match &mut s.overlays.dialog {
          Some(Dialog::AddProject(form)) => Some(lens(form)),
          _ => None,
        })
        .on_input_change_handler(TxHandler::new(|s: &mut State, _| {
          if let Some(Dialog::AddProject(form)) = &mut s.overlays.dialog {
            form.phase.dismiss();
            form.retarget();
          }
        }))
        .on_submit(|s: &mut State, _| s.submit_dialog()),
    )
  };

  let note = match (form.phase.refusal(), form.kind, form.target()) {
    (Some(refusal), ..) => Some((refusal.to_owned(), p.danger)),
    (None, AddKind::New, Some(target)) => {
      Some((format!("Creates {target}"), p.ink_tertiary))
    }
    (None, ..) => None,
  };

  let content = col()
    .gap(space::SPACE_4)
    .child(dialog::heading(theme, title, body))
    .child(labelled(
      subject,
      row().w_full().child(input(
        SUBJECT,
        subject,
        &form.subject,
        placeholder,
        |form| &mut form.subject,
      )),
    ))
    .child(labelled(
      location,
      row()
        .w_full()
        .gap(space::SPACE_2)
        .center_y()
        .child(input(LOCATION, location, &form.location, "", |form| {
          &mut form.location
        }))
        .child(
          Button::new("add-project-choose", "Choose\u{2026}")
            .variant(ButtonVariant::Outline)
            .build(theme)
            .on_press(|_: &mut State, tx: &mut Tx| State::choose_location(tx)),
        ),
    ))
    .children(note.map(|(note, color)| {
      text(note)
        .key("add-project-note")
        .font(typography::CAPTION)
        .color(color)
        .wrap_anywhere()
        .w_full()
    }));

  dialog::shell(
    theme,
    "add-project",
    [WIDTH, window],
    content,
    [
      dialog::cancel(theme, "add-project"),
      Button::new(
        "add-project-confirm",
        match form.phase {
          FormPhase::Editing | FormPhase::Refused(_) => action,
          FormPhase::Sent(_) => sending,
        },
      )
      .variant(ButtonVariant::Primary)
      .build(theme)
      .on_press(State::submit_dialog),
    ],
  )
}
