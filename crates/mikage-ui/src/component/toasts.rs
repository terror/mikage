use super::*;

const PADDING: f32 = 14.0;

const WIDTH: f32 = 340.0;

fn toast(s: &State, theme: &Theme, toast: &Toast) -> El {
  let p = theme.palette;

  let line = toast.line.as_ref().map(|line| {
    text(line.clone())
      .font(typography::CAPTION)
      .color(p.ink_secondary)
      .truncate()
  });

  let actions = toast.actions.iter().map(|action| {
    let button =
      Button::new(format!("{}/{}", toast.key, action.name()), action.label())
        .size(ButtonSize::Sm);

    let button = match action {
      ToastAction::Allow { .. } => button.variant(ButtonVariant::Primary),
      ToastAction::Open(thread) if s.next_waiting() == Some(*thread) => button
        .variant(ButtonVariant::Outline)
        .keys(Action::Review.keys()),
      ToastAction::Open(_) => button.variant(ButtonVariant::Outline),
    };

    let action = action.clone();

    button
      .build(theme)
      .on_press(move |s: &mut State| action.perform(s))
  });

  headless::Toast::new(toast.key.clone())
    .label(toast.title.clone())
    .description(toast.line.clone().unwrap_or_default())
    .content(
      col()
        .w(WIDTH)
        .px(PADDING)
        .py(space::SPACE_3)
        .gap(space::SPACE_2)
        .radius(radius::LG)
        .fill(p.surface_raised)
        .elevate(&shadow::pop(theme.dark))
        .cursor(Cursor::Default)
        .on_press(|_: &mut State| {})
        .child(
          row()
            .w_full()
            .gap(space::SPACE_2)
            .child(
              el()
                .h(typography::UI_STRONG.line_height)
                .center()
                .child(status_glyph::status_glyph(theme, toast.status)),
            )
            .child(
              col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(space::SPACE_0_5)
                .child(
                  text(toast.title.clone())
                    .font(typography::UI_STRONG)
                    .color(p.ink)
                    .truncate(),
                )
                .children(line),
            ),
        )
        .child(
          row()
            .w_full()
            .justify_end()
            .gap(space::SPACE_2)
            .children(actions),
        ),
    )
    .build()
    .transition(
      Transition::opacity()
        .combined(Transition::offset(0.0, -6.0))
        .springs(motion::pair::SETTLE),
    )
}

pub(crate) fn toasts(s: &State, theme: &Theme, top: f32) -> El {
  ToastRegion::new()
    .key("toasts")
    .pin(None, Some(top), Some(space::SPACE_3), None)
    .gap(space::SPACE_2)
    .toasts(s.toasts.shown().map(|entry| toast(s, theme, entry)))
    .on_hover_change(|s: &mut State, over, _| s.toasts.hover(over, unix_ms()))
    .build()
}
