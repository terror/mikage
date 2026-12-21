use super::*;

const WIDTH: f32 = 264.0;

fn menu(
  theme: &Theme,
  harness: &HarnessName,
  option: &ConfigOption,
  current: Option<Permission>,
) -> El {
  let p = theme.palette;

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
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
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
        s.choose_model(harness.clone(), id.clone(), value.clone());
      })
  });

  col()
    .key("permissions-menu")
    .w(WIDTH)
    .padding(space::SPACE_3)
    .gap(space::SPACE_2)
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.dark))
    .anchored("permissions", Side::Top, Align::End, 6.0)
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
    }))
}

pub(crate) fn permissions(
  s: &State,
  theme: &Theme,
  font: TextStyle,
  ink: Color,
) -> Option<El> {
  let p = theme.palette;

  let harness = s.active();

  let (options, config) = s.options();

  let option = options.iter().find(|option| option.is_mode())?;

  let value = config.get(&option.id).unwrap_or(&option.current);

  let current = Permission::of(value);

  let label = current.map_or_else(
    || {
      option
        .values
        .iter()
        .find(|candidate| candidate.value == *value)
        .map_or_else(|| value.clone(), |candidate| candidate.name.clone())
    },
    |permission| permission.name().to_owned(),
  );

  let open = matches!(s.popover, Some(Popover::Permissions));

  let trigger = row()
    .key("permissions")
    .h(28.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_1_5)
    .center_y()
    .radius(radius::MD)
    .fill(if open {
      p.fill_hover
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(format!("Permissions: {label}"))
    .help(format!("Permissions: {label}"))
    .child(
      icon(current.map_or(&glyph::LOCK, Permission::icon), 14.0).color(ink),
    )
    .child(
      text(label)
        .font(font)
        .color(ink)
        .truncate_fade()
        .max_w(160.0),
    )
    .on_press(move |s: &mut State| {
      s.popover = (!open).then_some(Popover::Permissions);
    });

  let container = el().child(trigger);

  if !open {
    return Some(container);
  }

  let scrim = el()
    .key("permissions-scrim")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .on_press(|s: &mut State| s.popover = None);

  Some(
    container
      .portal("overlay", scrim)
      .portal("overlay", menu(theme, &harness, option, current)),
  )
}
