use super::*;

pub(crate) const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

pub(crate) const CONFIRM: f32 = 448.0;

pub(crate) const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

pub(crate) fn cancel(theme: &Theme, key: &str, cancel: fn(&mut State)) -> El {
  Button::new(format!("{key}-cancel"), "Cancel")
    .variant(ButtonVariant::Outline)
    .build(theme)
    .on_press(move |s: &mut State| cancel(s))
}

pub(crate) fn confirm(
  theme: &Theme,
  key: &str,
  width: [f32; 2],
  (title, body, action): (&str, &str, &str),
  cancel: fn(&mut State),
  confirm: fn(&mut State, &mut Tx),
) -> El {
  dialog(
    theme,
    key,
    width,
    cancel,
    heading(theme, title, body),
    [
      self::cancel(theme, key, cancel),
      Button::new(format!("{key}-confirm"), action)
        .variant(ButtonVariant::Danger)
        .build(theme)
        .on_press(move |s: &mut State, tx: &mut Tx| confirm(s, tx)),
    ],
  )
}

pub(crate) fn dialog(
  theme: &Theme,
  key: &str,
  [width, window]: [f32; 2],
  cancel: fn(&mut State),
  content: El,
  buttons: impl IntoIterator<Item = El>,
) -> El {
  let p = theme.palette;

  let card = el()
    .key(format!("{key}-dialog"))
    .w(width.min(window - space::SPACE_8))
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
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

  el()
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .center()
    .child(
      el()
        .key(format!("{key}-scrim"))
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(p.scrim)
        .on_press(move |s: &mut State| cancel(s)),
    )
    .child(card)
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
        .font(BODY)
        .color(p.ink_secondary)
        .wrap()
        .w_full(),
    )
}
