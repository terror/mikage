use super::*;

pub(crate) fn modal(
  theme: &Theme,
  key: &str,
  close: fn(&mut State),
  card: El,
) -> El {
  el()
    .modal_trap()
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .child(
      el()
        .key(format!("{key}-scrim"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(theme.palette.scrim)
        .on_press(close),
    )
    .child(card)
}
