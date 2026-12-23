use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MenuRow {
  pub(crate) action: Action,
  pub(crate) children: Vec<MenuRow>,
  pub(crate) chord: Option<Chord>,
  pub(crate) enabled: bool,
  pub(crate) section: u8,
  pub(crate) title: String,
}

impl MenuRow {
  pub(crate) fn item(&self) -> MenuItem<State> {
    let action = self.action;

    let item = if self.children.is_empty() {
      MenuItem::with_action(
        self.title.clone(),
        move |s: &mut State, tx: &mut Tx| {
          action.pick(s, tx);
        },
      )
    } else {
      MenuItem::submenu(
        self.title.clone(),
        self.children.iter().map(Self::item),
      )
    };

    let item = item.id(action.id()).enabled(self.enabled);

    match self
      .chord
      .filter(|_| self.enabled)
      .and_then(Chord::shortcut)
    {
      Some(shortcut) => item.key_equivalent(shortcut).keys_first(),
      None => item,
    }
  }

  pub(crate) fn new(action: Action, section: u8, s: &State) -> Self {
    let children = if action == Action::Page(Page::CopyOther) {
      Action::COPY_OTHER
        .into_iter()
        .map(|action| Self::new(action, section, s))
        .collect()
    } else {
      Vec::new()
    };

    let spec = action.spec();

    let title = if action == Action::OpenSettings {
      "Settings…".into()
    } else {
      action.name(s)
    };

    Self {
      action,
      children,
      chord: s.keymap.chords(action).first().copied(),
      enabled: s.reaches(spec.area) && action.available(s.thread(), s),
      section,
      title,
    }
  }
}
