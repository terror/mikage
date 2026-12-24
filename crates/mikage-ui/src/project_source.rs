use {super::*, component::glyph};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ProjectSource {
  Folder,
  Form(AddKind),
}

impl ProjectSource {
  pub(crate) const ALL: [Self; 3] = all![
    Self::Form(AddKind::New),
    Self::Folder,
    Self::Form(AddKind::Clone),
  ];

  pub(crate) fn detail(self) -> &'static str {
    match self {
      Self::Folder => "Browse a folder on disk",
      Self::Form(AddKind::Clone) => "Clone a Git repository from a remote",
      Self::Form(AddKind::New) => "Start a new Git repository from a name",
    }
  }

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Folder => &glyph::FOLDER,
      Self::Form(AddKind::Clone) => &glyph::GLOBE,
      Self::Form(AddKind::New) => &glyph::BRANCH,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Folder => "Open folder\u{2026}",
      Self::Form(AddKind::Clone) => "Clone from URL",
      Self::Form(AddKind::New) => "New project",
    }
  }

  pub(crate) fn open(self, s: &mut State, tx: &mut Tx) {
    match self {
      Self::Folder => State::browse(tx),
      Self::Form(kind) => {
        s.overlays.dialog = Some(Dialog::AddProject(AddProject::new(
          kind,
          &s.projects_folder(),
        )));

        tx.focus_when_shown(component::project_form::SUBJECT, false);
      }
    }
  }
}
