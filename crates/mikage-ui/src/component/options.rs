use super::*;

const CATEGORIES: [&str; 3] = ["model", "thought_level", "mode"];

fn menu(theme: &Theme, option: &ConfigOption, current: &str) -> El {
  let p = theme.palette;

  col()
    .key(format!("option-{}-menu", option.id))
    .w(260.0)
    .max_h(320.0)
    .padding(space::SPACE_1)
    .radius(radius::LG)
    .fill(p.surface_raised)
    .elevate(&shadow::pop(theme.dark))
    .pin(Some(0.0), None, None, Some(32.0))
    .children(option.values.iter().map(|value| {
      let id = option.id.clone();

      let picked = value.value.clone();

      row()
        .key(format!("option-{}-{}", option.id, value.value))
        .w_full()
        .h(32.0)
        .px(space::SPACE_2)
        .gap(space::SPACE_2)
        .center_y()
        .radius(radius::SM)
        .hover_fill(p.fill_hover)
        .press_fill(p.fill_press)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(
          el().size(16.0, 16.0).center().children(
            (value.value == current)
              .then(|| icon(&glyph::CHECK, 14.0).color(p.ink)),
          ),
        )
        .child(
          text(value.name.clone())
            .font(typography::UI)
            .color(p.ink)
            .grow(1.0)
            .shrink()
            .truncate_fade(),
        )
        .on_press(move |s: &mut State| {
          s.menu = None;
          s.configure(id.clone(), picked.clone());
        })
    }))
    .scroll(ScrollSpec::default())
}

pub(crate) fn options(s: &State, theme: &Theme) -> Vec<El> {
  let p = theme.palette;

  let (options, config) = s.options();

  CATEGORIES
    .iter()
    .filter_map(|category| {
      options
        .iter()
        .find(|option| option.category.as_deref() == Some(*category))
    })
    .map(|option| {
      let current = config
        .get(&option.id)
        .map_or(option.current.as_str(), String::as_str);

      let label = option
        .values
        .iter()
        .find(|value| value.value == current)
        .map_or(current, |value| value.name.as_str());

      let id = option.id.clone();

      let open = s.menu.as_deref() == Some(option.id.as_str());

      let trigger = chip::chip(
        theme,
        None,
        label.to_owned(),
        typography::UI,
        p.ink_secondary,
      )
      .child(icon(&glyph::CHEVRON_DOWN, 10.0).color(p.ink_tertiary))
      .px(space::SPACE_1_5)
      .key(format!("option-{}", option.id))
      .label(option.name.clone())
      .help(option.name.clone())
      .on_press(move |s: &mut State| {
        s.menu = if s.menu.as_deref() == Some(id.as_str()) {
          None
        } else {
          Some(id.clone())
        };
      });

      let container = el().child(trigger);

      if open {
        container.child(menu(theme, option, current))
      } else {
        container
      }
    })
    .collect()
}
