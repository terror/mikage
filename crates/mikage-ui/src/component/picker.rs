use super::*;

const HEIGHT: f32 = 346.0;

const LEVELS: f32 = 192.0;

const LIST: f32 = 316.0;

const RAIL: f32 = 44.0;

const ROW: f32 = 32.0;

const TOP: f32 = 44.0;

fn chosen<'a>(
  options: &'a [ConfigOption],
  config: &'a BTreeMap<String, String>,
  category: &str,
) -> Option<&'a str> {
  let option = options
    .iter()
    .find(|option| option.category.as_deref() == Some(category))?;

  let value = config.get(&option.id).unwrap_or(&option.current);

  Some(
    option
      .values
      .iter()
      .find(|candidate| candidate.value == *value)
      .map_or(value.as_str(), |candidate| candidate.name.as_str()),
  )
}

fn footer(s: &State, theme: &Theme) -> Option<El> {
  let (harness, options, config) = s.browsing();

  let control = mode(theme, "picker-mode", (harness, options, &config));

  let save = (!s.unsaved().is_empty()).then(|| {
    Button::new("picker-default", "Set as default")
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Quiet)
      .build(theme)
      .on_press(|s: &mut State| s.save_defaults())
  });

  if control.is_none() && save.is_none() {
    return None;
  }

  Some(
    col().w_full().child(hairline(theme.palette.line)).child(
      row()
        .w_full()
        .h(44.0)
        .px(space::SPACE_3)
        .center_y()
        .children(save)
        .child(el().grow(1.0))
        .children(control),
    ),
  )
}

fn levels(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let (harness, options, config) = s.browsing();

  let config = &config;

  let model = chosen(options, config, "model").map(short);

  let header = row()
    .w_full()
    .h(TOP)
    .px(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      text("Reasoning")
        .font(typography::BODY)
        .color(p.ink_secondary),
    )
    .child(el().grow(1.0))
    .children(model.map(|model| {
      text(model)
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .truncate_fade()
        .shrink()
    }));

  let level = options
    .iter()
    .find(|option| option.category.as_deref() == Some("thought_level"));

  let current = level.and_then(|_| chosen(options, config, "thought_level"));

  let rows = level.into_iter().flat_map(|option| {
    let harness = &harness;

    option.values.iter().map(move |value| {
      let harness = harness.clone();

      let id = option.id.clone();

      let picked = value.value.clone();

      row()
        .key(format!("level-{}", value.value))
        .w_full()
        .h(ROW)
        .px(space::SPACE_2)
        .center_y()
        .radius(radius::XS)
        .hover_fill(p.fill_hover)
        .press_fill(p.fill_press)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(
          text(value.name.clone())
            .font(typography::BODY)
            .color(p.ink)
            .grow(1.0)
            .shrink()
            .truncate_fade(),
        )
        .children(
          (current == Some(value.name.as_str()))
            .then(|| icon(&glyph::CHECK, 14.0).color(p.ink)),
        )
        .on_press(move |s: &mut State| {
          s.choose_model(harness.clone(), id.clone(), picked.clone());
        })
    })
  });

  let empty = level.is_none().then(|| {
    row().w_full().h(ROW).px(space::SPACE_2).center_y().child(
      text("No effort levels")
        .font(typography::BODY)
        .color(p.ink_secondary),
    )
  });

  let others = options
    .iter()
    .filter(|option| {
      !matches!(
        option.category.as_deref(),
        Some("model" | "thought_level" | "mode")
      )
    })
    .map(|option| {
      let current = config.get(&option.id).unwrap_or(&option.current);

      let label = option
        .values
        .iter()
        .find(|value| value.value == *current)
        .map_or(current.as_str(), |value| value.name.as_str());

      setting(theme, &harness, option, label)
    })
    .collect::<Vec<El>>();

  let divider = (!others.is_empty())
    .then(|| el().w_full().py(space::SPACE_1).child(hairline(p.line)));

  col()
    .key("levels")
    .w(LEVELS)
    .h_full()
    .child(header)
    .child(el().w_full().px(space::SPACE_3).child(hairline(p.line)))
    .child(
      col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(space::SPACE_2)
        .pt(space::SPACE_1_5)
        .gap(space::SPACE_0_5)
        .children(rows)
        .children(empty)
        .children(divider)
        .children(others)
        .scroll(ScrollSpec::default()),
    )
}

fn list(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let models = s.models();

  let highlighted = s
    .pick
    .get(&s.search.text)
    .min(models.len().saturating_sub(1));

  let active = s.active();

  let (options, config) = s.options();

  let config = &config;

  let current = options
    .iter()
    .find(|option| option.category.as_deref() == Some("model"))
    .map(|option| config.get(&option.id).unwrap_or(&option.current));

  let field = text_input(&s.search, typography::BODY)
    .key("model-search")
    .label("Search models")
    .placeholder("Search models...", p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .on_edit(|s: &mut State| &mut s.search);

  let rows =
    models
      .iter()
      .enumerate()
      .map(|(index, (harness, option, value))| {
        let selected = **harness == active && current == Some(&value.value);

        let harness = (*harness).clone();

        let id = option.id.clone();

        let picked = value.value.clone();

        row()
          .key(format!("model-{harness}-{}", value.value))
          .w_full()
          .h(ROW)
          .px(space::SPACE_2)
          .gap(space::SPACE_2)
          .center_y()
          .radius(radius::XS)
          .fill(if index == highlighted {
            p.fill_selected
          } else {
            Color::TRANSPARENT
          })
          .hover_fill(if index == highlighted {
            p.fill_selected
          } else {
            p.fill_hover
          })
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .child(brand::mark(theme, &harness, 16.0))
          .child(
            text(value.name.clone())
              .font(typography::BODY)
              .color(p.ink)
              .truncate_fade()
              .shrink()
              .min_w(0.0),
          )
          .children(selected.then(|| icon(&glyph::CHECK, 14.0).color(p.ink)))
          .on_press(move |s: &mut State| {
            s.choose_model(harness.clone(), id.clone(), picked.clone());
          })
      });

  let empty = models.is_empty().then(|| {
    row().w_full().h(ROW).px(space::SPACE_2).center_y().child(
      text("No models found")
        .font(typography::BODY)
        .color(p.ink_secondary),
    )
  });

  col()
    .key("models")
    .w(LIST)
    .h_full()
    .fill(p.ink.alpha(0.025))
    .child(
      row()
        .w_full()
        .h(TOP)
        .px(space::SPACE_3)
        .gap(space::SPACE_2)
        .center_y()
        .child(icon(&glyph::SEARCH, 14.0).color(p.ink_tertiary))
        .child(el().grow(1.0).shrink().min_w(0.0).child(field)),
    )
    .child(el().w_full().px(space::SPACE_3).child(hairline(p.line)))
    .child(
      col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(space::SPACE_3)
        .pt(space::SPACE_1_5)
        .gap(space::SPACE_0_5)
        .children(rows)
        .children(empty)
        .scroll(ScrollSpec::default()),
    )
}

pub(crate) fn mode(
  theme: &Theme,
  key: &str,
  (harness, options, config): (
    HarnessName,
    &[ConfigOption],
    &BTreeMap<String, String>,
  ),
) -> Option<El> {
  let p = theme.palette;

  let option = options
    .iter()
    .find(|option| option.category.as_deref() == Some("mode"))?;

  let label = chosen(options, config, "mode")?.to_owned();

  let menu = option.values.iter().fold(PopupMenu::new(), |menu, value| {
    menu.item(PopupItem::new(value.value.clone(), value.name.clone()))
  });

  let id = option.id.clone();

  let anchor = key.to_owned();

  Some(
    row()
      .key(key)
      .h(24.0)
      .px(space::SPACE_2)
      .gap(space::SPACE_1)
      .center_y()
      .radius(radius::SM)
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
      .label(option.name.clone())
      .help(option.name.clone())
      .child(text(label).font(typography::CAPTION).color(p.ink_tertiary))
      .on_press(move |_: &mut State, tx: &mut Tx| {
        let harness = harness.clone();

        let id = id.clone();

        tx.popup_menu(
          menu.clone(),
          &anchor,
          move |s: &mut State, picked, _| {
            if let Some(picked) = picked.map(ToString::to_string) {
              s.choose_model(harness.clone(), id.clone(), picked);
            }
          },
        );
      }),
  )
}

pub(crate) fn picker(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let harness = s.active();

  let (options, config) = s.options();

  let config = &config;

  let label = match (
    chosen(options, config, "model"),
    chosen(options, config, "thought_level"),
  ) {
    (Some(model), Some(level)) => format!("{} {level}", short(model)),
    (Some(model), None) => short(model),
    (None, _) => s.label(&harness),
  };

  let trigger = row()
    .key("model-picker")
    .h(28.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_1_5)
    .center_y()
    .radius(radius::MD)
    .fill(if s.picker {
      p.fill_hover
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label("Model")
    .help(format!("{} · {label}", s.label(&harness)))
    .child(brand::mark(theme, &harness, 16.0))
    .child(
      text(label)
        .font(typography::UI_STRONG)
        .color(p.ink_secondary)
        .truncate_fade()
        .max_w(224.0),
    )
    .on_press(|s: &mut State, tx: &mut Tx| s.toggle_picker(tx));

  let container = el().child(trigger);

  if !s.picker {
    return container;
  }

  let scrim = el()
    .key("picker-scrim")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .on_press(|s: &mut State, tx: &mut Tx| s.toggle_picker(tx));

  container.portal("overlay", scrim).portal(
    "overlay",
    col()
      .key("model-menu")
      .w(RAIL + LIST + LEVELS + 2.0)
      .radius(radius::LG)
      .fill(p.surface_float)
      .elevate(&shadow::pop(theme.dark))
      .clip_x()
      .anchored("model-picker", Side::Top, Align::End, 6.0)
      .child(
        row()
          .w_full()
          .h(HEIGHT)
          .child(rail(s, theme))
          .child(el().w(1.0).h_full().fill(p.line))
          .child(list(s, theme))
          .child(el().w(1.0).h_full().fill(p.line))
          .child(levels(s, theme)),
      )
      .children(footer(s, theme)),
  )
}

fn rail(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let tab = s.tab();

  let locked = s.locked();

  col()
    .key("rail")
    .w(RAIL)
    .h_full()
    .padding(space::SPACE_1)
    .gap(space::SPACE_1)
    .children(s.listed().into_iter().map(|harness| {
      let selected = *harness == tab;

      let label = s.label(harness);

      let item = el()
        .key(format!("rail-{harness}"))
        .size(36.0, 36.0)
        .center()
        .radius(radius::MD)
        .hover_fill(p.fill_hover)
        .press_fill(p.fill_press)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .label(label.clone())
        .child(brand::mark(theme, harness, 20.0))
        .children(selected.then(|| {
          el().size(3.0, 20.0).radius(radius::FULL).fill(p.ink).pin(
            None,
            Some(8.0),
            Some(-4.0),
            None,
          )
        }));

      if locked.is_some_and(|locked| locked != harness) {
        return item.opacity(0.4).help(format!(
          "{label} is unavailable in this thread. Start a new thread to \
           switch harnesses."
        ));
      }

      let name = harness.clone();

      let help = s
        .model
        .harnesses()
        .get(harness)
        .and_then(|probe| composer::unavailable(&label, probe))
        .map_or(label, |(title, _)| title);

      item.help(help).on_press(move |s: &mut State| {
        s.tab = Some(name.clone());
      })
    }))
}

fn setting(
  theme: &Theme,
  harness: &HarnessName,
  option: &ConfigOption,
  label: &str,
) -> El {
  let p = theme.palette;

  let key = format!("setting-{}", option.id);

  let menu = option.values.iter().fold(PopupMenu::new(), |menu, value| {
    menu.item(PopupItem::new(value.value.clone(), value.name.clone()))
  });

  let harness = harness.clone();

  let id = option.id.clone();

  let anchor = key.clone();

  row()
    .key(key)
    .w_full()
    .py(space::SPACE_1)
    .px(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::XS)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(
          text(option.name.clone())
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .truncate_fade(),
        )
        .child(
          text(label.to_owned())
            .font(typography::BODY)
            .color(p.ink)
            .truncate_fade(),
        ),
    )
    .child(icon(&glyph::CHEVRON, 12.0).color(p.ink_tertiary))
    .on_press(move |_: &mut State, tx: &mut Tx| {
      let harness = harness.clone();

      let id = id.clone();

      tx.popup_menu(menu.clone(), &anchor, move |s: &mut State, picked, _| {
        if let Some(picked) = picked.map(ToString::to_string) {
          s.choose_model(harness.clone(), id.clone(), picked);
        }
      });
    })
}

fn short(name: &str) -> String {
  name
    .strip_prefix("Claude ")
    .or_else(|| name.strip_prefix("GPT-"))
    .map_or_else(|| name.to_owned(), |rest| rest.replacen('-', " ", 1))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn shorten() {
    #[track_caller]
    fn case(name: &str, expected: &str) {
      assert_eq!(short(name), expected);
    }

    case("Claude Opus 5.5", "Opus 5.5");
    case("GPT-6.3-Astra", "6.3 Astra");
    case("foo", "foo");
  }
}
