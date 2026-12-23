use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Keymap(Vec<(Action, Binding)>);

impl Keymap {
  pub(crate) fn action(&self, chord: Chord) -> Option<Action> {
    Action::ALL
      .into_iter()
      .find(|action| self.chords(*action).contains(&chord))
  }

  pub(crate) fn binding(&self, action: Action) -> Binding {
    self
      .0
      .iter()
      .find(|(bound, _)| *bound == action)
      .map_or(Binding::Default, |(_, binding)| *binding)
  }

  pub(crate) fn chords(&self, action: Action) -> Vec<Chord> {
    self.binding(action).chords(action)
  }

  pub(crate) fn help(&self, action: Action, label: &str) -> String {
    match self.chords(action).first() {
      Some(chord) => format!("{label}  {}", chord.keys().concat()),
      None => label.into(),
    }
  }

  pub(crate) fn holder(
    &self,
    action: Action,
    binding: Binding,
  ) -> Option<Action> {
    let chords = binding.chords(action);

    Action::ALL.into_iter().find(|other| {
      *other != action
        && self
          .chords(*other)
          .iter()
          .any(|chord| chords.contains(chord))
    })
  }

  pub(crate) fn is_default(&self) -> bool {
    self.0.is_empty()
  }

  pub(crate) fn item(
    &self,
    action: Action,
    id: &str,
    title: &str,
  ) -> PopupItem {
    let item = PopupItem::new(id, title);

    match self
      .chords(action)
      .first()
      .and_then(|chord| chord.shortcut())
    {
      Some(shortcut) => item.key_equivalent(shortcut),
      None => item,
    }
  }

  pub(crate) fn keys(&self, action: Action) -> Vec<String> {
    self
      .chords(action)
      .first()
      .map_or_else(Vec::new, |chord| chord.keys())
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn load(path: &Utf8Path) -> (Self, Vec<String>) {
    let file = match KeymapFile::load(path, &KeymapFile::default()) {
      Ok(file) => file.unwrap_or_default(),
      Err(error) => {
        let problem = match std::error::Error::source(&error) {
          Some(source) => format!("{error}: {source}"),
          None => error.to_string(),
        };

        return (Self::default(), vec![problem]);
      }
    };

    let mut keymap = Self::default();

    let mut problems = Vec::new();

    for (command, key) in &file.0 {
      match Self::read(command, key.as_deref()) {
        Ok((action, binding)) => keymap.set(action, binding),
        Err(problem) => problems.push(problem),
      }
    }

    while let Some((action, binding, holder)) =
      keymap.0.iter().find_map(|(action, binding)| {
        keymap
          .holder(*action, *binding)
          .map(|holder| (*action, *binding, holder))
      })
    {
      problems.push(format!(
        "`{}`: `{}` is already used by `{}`",
        action.id(),
        binding
          .chords(action)
          .iter()
          .map(ToString::to_string)
          .collect::<Vec<String>>()
          .join(", "),
        holder.id(),
      ));

      keymap.set(action, Binding::Default);
    }

    (keymap, problems)
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn read(
    command: &str,
    key: Option<&str>,
  ) -> Result<(Action, Binding), String> {
    let action = command
      .parse::<Action>()
      .map_err(|error| error.to_string())?;

    let Some(key) = key else {
      return Ok((action, Binding::Unassigned));
    };

    let chord = key
      .parse::<Chord>()
      .map_err(|error| format!("`{command}`: {error}"))?;

    match chord.refusal() {
      Some(refusal) => Err(format!("`{command}`: {refusal}")),
      None => Ok((action, Binding::Key(chord))),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn save(&self, path: &Utf8Path) -> Result {
    KeymapFile(
      self
        .0
        .iter()
        .map(|(action, binding)| {
          let key = match binding {
            Binding::Default | Binding::Unassigned => None,
            Binding::Key(chord) => Some(chord.to_string()),
          };

          (action.id().to_owned(), key)
        })
        .collect(),
    )
    .save(path)
  }

  pub(crate) fn set(&mut self, action: Action, binding: Binding) {
    self.0.retain(|(bound, _)| *bound != action);

    if binding.chords(action) != action.spec().chords {
      self.0.push((action, binding));
      self.0.sort_by_key(|(action, _)| action.id());
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn defaults() {
    let keymap = Keymap::default();

    for action in Action::ALL {
      assert_eq!(keymap.holder(action, Binding::Default), None);

      for chord in keymap.chords(action) {
        assert_eq!(chord.refusal(), None);

        assert_eq!(chord.to_string().parse::<Chord>().unwrap(), chord);

        assert!(chord.shortcut().is_some());
      }
    }
  }

  #[test]
  fn ids() {
    assert_eq!(
      Action::ALL.map(Action::id),
      [
        "new-thread",
        "new-thread-in",
        "new-thread-without-project",
        "go-to-what-needs-you",
        "retry-failed-run",
        "cancel-worktree-setup",
        "find-in-thread",
        "go-to-file",
        "previous-turn",
        "next-turn",
        "fork-thread",
        "copy-thread",
        "copy-link",
        "rename-thread",
        "pin-thread",
        "settle-thread",
        "snooze-thread",
        "wake-thread",
        "mark-unread",
        "archive-thread",
        "delete-thread",
        "remove-project",
        "copy-other",
        "open-in-editor",
        "add-project",
        "search",
        "go-back",
        "go-forward",
        "previous-thread",
        "next-thread",
        "open-inbox",
        "open-scheduled-tasks",
        "open-usage",
        "open-settings",
        "open-documentation",
        "open-keyboard-shortcuts",
        "check-for-updates",
        "change-appearance",
        "change-theme",
        "actual-size",
        "zoom-in",
        "zoom-out",
        "toggle-thread-details",
        "toggle-diff-panel",
        "toggle-terminal",
        "toggle-sidebar",
        "scope-sidebar",
        "toggle-sidebar-grouping",
      ],
    );
  }

  #[test]
  fn load() {
    #[track_caller]
    fn case(json: &str, expected: &[(Action, Binding)], problems: &[&str]) {
      let dir = TempDir::new().unwrap();

      let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

      std::fs::write(&path, json).unwrap();

      let (keymap, actual) = Keymap::load(&path);

      assert_eq!(
        (keymap.0.as_slice(), actual),
        (
          expected,
          problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>(),
        ),
      );
    }

    case(
      r#"{"toggle-sidebar": "mod+d", "toggle-diff-panel": "shift+mod+B"}"#,
      &[
        (
          Action::ToggleInspector,
          Binding::Key(Chord::command('b').shift()),
        ),
        (Action::ToggleSidebar, Binding::Key(Chord::command('d'))),
      ],
      &[],
    );

    case(
      r#"{"open-usage": null, "toggle-sidebar": "mod+b"}"#,
      &[(Action::OpenUsage, Binding::Unassigned)],
      &[],
    );

    case(r#"{"foo": "mod+e"}"#, &[], &["unknown command `foo`"]);

    case(
      r#"{"toggle-sidebar": "cmd+e"}"#,
      &[],
      &["`toggle-sidebar`: `cmd+e` is not a shortcut like `mod+shift+k`"],
    );

    case(
      r#"{"toggle-sidebar": "mod+q"}"#,
      &[],
      &["`toggle-sidebar`: ⌘Q is reserved by the system."],
    );

    case(
      r#"{"toggle-sidebar": "mod+d"}"#,
      &[],
      &["`toggle-sidebar`: `mod+d` is already used by `toggle-diff-panel`"],
    );
  }
}
