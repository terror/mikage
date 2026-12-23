use super::*;

#[derive(Debug)]
pub(crate) struct AddProject {
  base: String,
  derived: String,
  pub(crate) kind: AddKind,
  pub(crate) location: TextEdit,
  pub(crate) phase: FormPhase,
  pub(crate) subject: TextEdit,
}

impl AddProject {
  pub(crate) fn command(&self) -> Result<Command, String> {
    let location = self.location.text.trim();

    let subject = self.subject.text.trim();

    match self.kind {
      AddKind::Clone => {
        let url = subject.parse::<CloneUrl>().map_err(|error| match error {
          CloneUrlError::Invalid { .. } => "Enter a Git clone URL.".into(),
          CloneUrlError::Credentials | CloneUrlError::Password => {
            error.to_string()
          }
        })?;

        if location.is_empty() {
          return Err("Choose a destination.".into());
        }

        Ok(Command::CloneProject {
          root: location.into(),
          url,
        })
      }
      AddKind::New => {
        if subject.is_empty()
          || subject.contains('/')
          || matches!(subject, "." | "..")
        {
          return Err("Enter a project name without slashes.".into());
        }

        if location.is_empty() {
          return Err("Choose a location.".into());
        }

        Ok(Command::CreateProject {
          root: Utf8Path::new(location).join(subject),
        })
      }
    }
  }

  fn destination(&self) -> String {
    self
      .subject
      .text
      .trim()
      .parse::<CloneUrl>()
      .ok()
      .as_ref()
      .and_then(CloneUrl::name)
      .map_or_else(
        || self.base.clone(),
        |name| Utf8Path::new(&self.base).join(name).into(),
      )
  }

  pub(crate) fn new(kind: AddKind, base: &str) -> Self {
    Self {
      base: base.into(),
      derived: base.into(),
      kind,
      location: TextEdit::new(base),
      phase: FormPhase::Editing,
      subject: TextEdit::default(),
    }
  }

  pub(crate) fn relocate(&mut self, folder: &str) {
    self.base = folder.into();

    self.derived = match self.kind {
      AddKind::Clone => self.destination(),
      AddKind::New => folder.into(),
    };

    self.location = TextEdit::new(self.derived.clone());
  }

  pub(crate) fn retarget(&mut self) {
    if self.kind != AddKind::Clone {
      return;
    }

    let derived = self.destination();

    if self.location.text == self.derived {
      self.location = TextEdit::new(derived.clone());
    }

    self.derived = derived;
  }

  pub(crate) fn target(&self) -> Option<Utf8PathBuf> {
    match self.command() {
      Ok(
        Command::CloneProject { root, .. } | Command::CreateProject { root },
      ) => Some(root),
      _ => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn command() {
    fn command(
      kind: AddKind,
      subject: &str,
      location: &str,
    ) -> Result<Command, String> {
      AddProject {
        location: TextEdit::new(location),
        subject: TextEdit::new(subject),
        ..AddProject::new(kind, "/foo")
      }
      .command()
    }

    assert_eq!(
      command(AddKind::New, " bar ", "/foo"),
      Ok(Command::CreateProject {
        root: "/foo/bar".into(),
      }),
    );

    assert_eq!(
      command(AddKind::New, "", "/foo"),
      Err("Enter a project name without slashes.".into()),
    );

    assert_eq!(
      command(AddKind::New, "bar/baz", "/foo"),
      Err("Enter a project name without slashes.".into()),
    );

    assert_eq!(
      command(AddKind::New, "bar", ""),
      Err("Choose a location.".into()),
    );

    assert_eq!(
      command(AddKind::Clone, "https://bar/baz", "/foo/baz"),
      Ok(Command::CloneProject {
        root: "/foo/baz".into(),
        url: "https://bar/baz".parse().unwrap(),
      }),
    );

    assert_eq!(
      command(AddKind::Clone, "-bar", "/foo"),
      Err("Enter a Git clone URL.".into()),
    );

    assert_eq!(
      command(AddKind::Clone, "https://foo:bar@baz/qux", "/foo"),
      Err(
        "Remove the credentials from the clone URL and use a Git credential \
         helper instead."
          .into(),
      ),
    );

    assert_eq!(
      command(AddKind::Clone, "https://bar/baz", " "),
      Err("Choose a destination.".into()),
    );
  }

  #[test]
  fn retarget() {
    let mut form = AddProject::new(AddKind::Clone, "/foo");

    form.subject = TextEdit::new("https://bar/baz.git");

    form.retarget();

    assert_eq!(form.location.text, "/foo/baz");

    form.relocate("/qux");

    assert_eq!(form.location.text, "/qux/baz");

    form.location = TextEdit::new("/qux/bob");

    form.subject = TextEdit::new("https://bar/foo.git");

    form.retarget();

    assert_eq!(form.location.text, "/qux/bob");
  }
}
