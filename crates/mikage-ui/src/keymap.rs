use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(
  not(target_arch = "wasm32"),
  derive(Deserialize, Serialize),
  serde(
    from = "BTreeMap<String, Option<String>>",
    into = "BTreeMap<String, Option<String>>"
  )
)]
pub(crate) struct Keymap {
  bindings: Vec<(Action, Binding)>,
  pub(crate) problems: Vec<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl ConfigFile for Keymap {
  const FILE: &'static str = "keybindings.json";

  const NAME: &'static str = "keybindings";
}

#[cfg(not(target_arch = "wasm32"))]
impl From<BTreeMap<String, Option<String>>> for Keymap {
  fn from(file: BTreeMap<String, Option<String>>) -> Self {
    let mut keymap = Self::default();

    let mut problems = Vec::new();

    for (command, key) in file {
      match Self::read(&command, key.as_deref()) {
        Ok((action, binding)) => keymap.set(action, binding),
        Err(problem) => problems.push(problem),
      }
    }

    while let Some((action, binding, holder)) =
      keymap.bindings.iter().find_map(|(action, binding)| {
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

    Self { problems, ..keymap }
  }
}

#[cfg(not(target_arch = "wasm32"))]
impl From<Keymap> for BTreeMap<String, Option<String>> {
  fn from(keymap: Keymap) -> Self {
    keymap
      .bindings
      .into_iter()
      .map(|(action, binding)| {
        let key = match binding {
          Binding::Default | Binding::Unassigned => None,
          Binding::Key(chord) => Some(chord.to_string()),
        };

        (action.id().to_owned(), key)
      })
      .collect()
  }
}

impl Keymap {
  pub(crate) fn action(&self, chord: Chord) -> Option<Action> {
    Action::ALL
      .into_iter()
      .find(|action| self.chords(*action).contains(&chord))
  }

  pub(crate) fn binding(&self, action: Action) -> Binding {
    self
      .bindings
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
    self.bindings.is_empty()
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

  pub(crate) fn set(&mut self, action: Action, binding: Binding) {
    self.bindings.retain(|(bound, _)| *bound != action);

    self.problems.clear();

    if binding.chords(action) != action.spec().chords {
      self.bindings.push((action, binding));
      self.bindings.sort_by_key(|(action, _)| action.id());
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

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
  fn documented() {
    fn keys(text: &str) -> BTreeSet<String> {
      text
        .replace("</kbd> <kbd>", "")
        .split("<kbd>")
        .filter_map(|text| Some(text.split_once("</kbd>")?.0.to_owned()))
        .collect()
    }

    let page = include_str!("../../../docs/reference/shortcuts.md");

    let tables = page
      .lines()
      .filter(|line| line.starts_with("| "))
      .collect::<String>();

    let reserved =
      Reserved::ALL
        .into_iter()
        .flat_map(|reserved| match reserved {
          Reserved::Edit | Reserved::Thread => &[],
          Reserved::Menu
          | Reserved::NextMatch
          | Reserved::PasteInline
          | Reserved::PreviousMatch
          | Reserved::Undo => reserved.chords(),
        });

    let bound = Action::ALL
      .into_iter()
      .flat_map(|action| action.spec().chords)
      .chain(reserved)
      .map(|chord| chord.keys().concat())
      .collect::<BTreeSet<String>>();

    let (documented, listed) = (keys(page), keys(&tables));

    assert_eq!(
      (
        bound
          .difference(&documented)
          .map(String::as_str)
          .collect::<Vec<&str>>(),
        listed
          .difference(&bound)
          .map(String::as_str)
          .collect::<Vec<&str>>(),
      ),
      (vec![], vec!["9", "Esc", "Tab", "⇧⌘D", "⌘1", "⌘W", "⌥↑"]),
    );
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
      assert_eq!(
        serde_json::from_str::<Keymap>(json).unwrap(),
        Keymap {
          bindings: expected.into(),
          problems: problems.iter().map(ToString::to_string).collect(),
        },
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
