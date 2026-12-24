use super::*;

pub(crate) const ICON: f32 = 36.0;

const WIDTH: f32 = 264.0;

pub(crate) fn menu(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let harness = s.active(s.selection);

  let (options, config) = s.options(s.selection);

  let option = Category::Mode.find(options)?;

  let current = Permission::of(option.chosen(&config));

  let segments = Permission::ALL.map(|permission| {
    let selected = current == Some(permission);

    let segment = el()
      .key(format!("permission-{}", permission.key()))
      .h(28.0)
      .grow(1.0)
      .center()
      .radius(radius::SM)
      .fill(if selected {
        p.fill_selected
      } else {
        Color::TRANSPARENT
      })
      .label(permission.name())
      .child(icon(permission.icon(), 14.0).color(if selected {
        p.ink
      } else {
        p.ink_secondary
      }));

    let Some(value) = permission.value(option) else {
      return segment.opacity(0.4).help(format!(
        "{} is not available for this agent",
        permission.name(),
      ));
    };

    let harness = harness.clone();

    let id = option.id.clone();

    let value = value.to_owned();

    segment
      .help(permission.name())
      .hover_fill(if selected {
        p.fill_selected
      } else {
        p.fill_hover
      })
      .press_fill(p.fill_press)
      .on_press(move |s: &mut State| {
        s.choose_model(s.selection, harness.clone(), id.clone(), value.clone());
      })
  });

  let menu = col()
    .key("permissions-menu")
    .w(WIDTH)
    .padding(space::SPACE_3)
    .gap(space::SPACE_2)
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.palette))
    .anchored("permissions", Side::Top, Align::End, 6.0)
    .cursor(Cursor::Default)
    .on_press(|_: &mut State| {})
    .child(
      text("Permissions")
        .font(typography::CAPTION)
        .color(p.ink_secondary),
    )
    .child(
      row()
        .w_full()
        .padding(2.0)
        .gap(space::SPACE_0_5)
        .radius(radius::MD)
        .box_shadow(shadow::ring(p.line))
        .children(segments),
    )
    .children(current.map(|permission| {
      col()
        .key("permissions-current")
        .w_full()
        .pt(space::SPACE_1)
        .gap(space::SPACE_0_5)
        .child(
          text(permission.name())
            .font(typography::UI_STRONG)
            .color(p.ink),
        )
        .child(
          text(permission.description())
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .wrap()
            .w_full(),
        )
    }));

  Some(menu)
}

pub(crate) fn permissions(
  s: &State,
  theme: &Theme,
  font: TextStyle,
  ink: Color,
) -> Option<El> {
  let p = theme.palette;

  let (options, config) = s.options(s.selection);

  let option = Category::Mode.find(options)?;

  let value = option.chosen(&config);

  let current = Permission::of(value);

  let label = current.map_or_else(
    || option.label(value).to_owned(),
    |permission| permission.name().to_owned(),
  );

  let open = matches!(s.popover(), Some(Popover::Permissions));

  let help = format!("Permissions: {label}");

  let trigger = row()
    .key("permissions")
    .h(28.0)
    .min_w(ICON)
    .shrink()
    .px(space::SPACE_2)
    .gap(space::SPACE_1_5)
    .center_y()
    .radius(radius::MD)
    .fill(if open {
      p.fill_hover
    } else {
      Color::TRANSPARENT
    })
    .label(help.clone())
    .child(
      icon(current.map_or(&glyph::LOCK, Permission::icon), 14.0).color(ink),
    )
    .child(
      text(label)
        .font(font)
        .color(ink)
        .truncate_fade()
        .max_w(160.0)
        .min_w(0.0)
        .shrink(),
    );

  let trigger = match s.choices_blocked(s.selection) {
    Some(reason) => trigger.opacity(0.4).help(reason),
    None => trigger
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .help(help)
      .on_press(move |s: &mut State| {
        if open {
          s.close_popover();
        } else {
          s.open_popover(Popover::Permissions);
        }
      }),
  };

  let container = el().min_w(ICON).shrink().child(trigger);

  Some(popover::popover(s, theme, open, container))
}
