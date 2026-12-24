use super::*;

fn menu(s: &State, theme: &Theme, popover: &Popover) -> Option<(El, El)> {
  let close = |s: &mut State, _: &mut Tx| s.close_popover();

  Some(match popover {
    Popover::Branches(picker) => {
      (scrim("branch", close), branches::menu(s, theme, picker))
    }
    Popover::Git => (scrim("git", close), details::menu(s, theme)?),
    Popover::Permissions => {
      (scrim("permissions", close), permissions::menu(s, theme)?)
    }
    Popover::Picker(picker) => (
      scrim("picker", State::toggle_picker),
      picker::menu(s, theme, picker),
    ),
    Popover::Placement => {
      (scrim("placement", close), placement::menu(s, theme)?)
    }
  })
}

pub(crate) fn popover(s: &State, theme: &Theme, open: bool, owner: El) -> El {
  let Some((scrim, menu)) = s
    .popover()
    .filter(|_| open)
    .and_then(|popover| self::menu(s, theme, popover))
  else {
    return owner;
  };

  owner.portal("overlay", scrim).portal("overlay", menu)
}

pub(crate) fn scrim(key: &str, close: fn(&mut State, &mut Tx)) -> El {
  el()
    .key(format!("{key}-scrim"))
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .cursor(Cursor::Default)
    .on_press(close)
}

pub(crate) fn surface(theme: &Theme, key: &str) -> El {
  col()
    .key(key)
    .radius(radius::LG)
    .fill(theme.palette.surface_float)
    .elevate(&shadow::pop(theme.palette))
    .cursor(Cursor::Default)
    .on_press(|_: &mut State| {})
}
