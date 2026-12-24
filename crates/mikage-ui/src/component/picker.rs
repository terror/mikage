use super::*;

const BOUNDS: f32 = 4096.0;

const HEIGHT: f32 = 346.0;

const LEVELS: f32 = 192.0;

const LIST: f32 = 316.0;

pub(crate) const MARK: f32 = 38.0;

const RAIL: f32 = 44.0;

const ROW: f32 = 32.0;

const STACK: f32 = 328.0;

const STEPS: f32 = 168.0;

const TALLEST: f32 = 0.95;

const TOP: f32 = 44.0;

const WIDE: f32 = RAIL + LIST + LEVELS + 2.0;

const YIELD: f32 = 1000.0;

fn choose(
  at: Selection,
  harness: &HarnessName,
  option: &ConfigOption,
  anchor: String,
) -> impl Fn(&mut State, &mut Tx) + 'static {
  let menu = option.values.iter().fold(PopupMenu::new(), |menu, value| {
    menu.item(PopupItem::new(value.value.clone(), value.name.clone()))
  });

  let harness = harness.clone();

  let id = option.id.clone();

  move |_, tx| {
    let harness = harness.clone();

    let id = id.clone();

    tx.popup_menu(menu.clone(), &anchor, move |s: &mut State, picked, _| {
      if let Some(picked) = picked.map(ToString::to_string) {
        s.choose_model(at, harness.clone(), id.clone(), picked);
      }
    });
  }
}

fn chosen<'a>(
  options: &'a [ConfigOption],
  config: &'a BTreeMap<String, String>,
  category: &Category,
) -> Option<&'a str> {
  let option = category.find(options)?;

  Some(option.label(option.chosen(config)))
}

fn footer(s: &State, theme: &Theme, picker: &Picker) -> El {
  let at = picker.at;

  let (harness, options, config) = s.browsing(picker);

  let speed = speed(theme, at, &harness, options, &config);

  let control = mode(theme, at, "picker-mode", (harness, options, &config))
    .map(|control| {
      control
        .child(icon(&glyph::CHEVRON_UP, 12.0).color(theme.palette.ink_tertiary))
    });

  let save = (!s.unsaved(at).is_empty()).then(|| {
    Button::new("picker-default", "Set as default")
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Quiet)
      .build(theme)
      .on_press(move |s: &mut State| s.save_defaults(at))
  });

  let manage = (!s.beside(at)).then(|| {
    Button::new("picker-manage", "Manage providers…")
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Quiet)
      .build(theme)
      .on_press(|s: &mut State| {
        s.close_popover();
        s.overlays.open(Modal::Settings(Pane::Providers));
      })
  });

  col()
    .key("picker-footer")
    .w_full()
    .child(hairline(theme.palette.line))
    .child(
      row()
        .w_full()
        .min_h(44.0)
        .px(space::SPACE_3)
        .py(space::SPACE_2)
        .gap(space::SPACE_2)
        .center_y()
        .flex_wrap()
        .children(speed)
        .children(manage)
        .child(el().grow(1.0))
        .children(save)
        .children(control),
    )
}

pub(crate) fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  let Some(picker) = s.picker() else {
    return false;
  };

  let at = picker.at;

  let models = s.models(picker).shown;

  let len = models.len();

  let chosen = models.get(picker.pick.at(&picker.search.text, len)).map(
    |(harness, option, value)| {
      ((*harness).clone(), option.id.clone(), value.value.clone())
    },
  );

  if let Some(picker) = s.picker_mut()
    && picker.pick.key(&event.key, &picker.search.text, len)
  {
    return true;
  }

  match &event.key {
    Key::Enter => {
      if let Some((harness, option, value)) = chosen {
        s.choose_model(at, harness, option, value);
      }
    }
    Key::Escape => s.toggle_picker(tx),
    _ => return false,
  }

  true
}

fn levels(s: &State, theme: &Theme, picker: &Picker) -> El {
  let p = theme.palette;

  let at = picker.at;

  let (harness, options, config) = s.browsing(picker);

  let config = &config;

  let model = chosen(options, config, &Category::Model).map(short);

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

  let level = Category::ThoughtLevel.find(options);

  let current =
    level.and_then(|_| chosen(options, config, &Category::ThoughtLevel));

  let rows = level.into_iter().flat_map(|option| {
    let harness = &harness;

    option.values.iter().map(move |value| {
      let harness = harness.clone();

      let id = option.id.clone();

      let target = value.value.clone();

      row()
        .key(format!("level-{}", value.value))
        .w_full()
        .h(ROW)
        .px(space::SPACE_2)
        .center_y()
        .radius(radius::XS)
        .hover_fill(p.fill_hover)
        .press_fill(p.fill_press)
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
          s.choose_model(at, harness.clone(), id.clone(), target.clone());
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
        option.category,
        Some(
          Category::Mode
            | Category::Model
            | Category::Speed
            | Category::ThoughtLevel
        )
      )
    })
    .map(|option| {
      let label = option.label(option.chosen(config));

      setting(theme, at, &harness, option, label)
    })
    .collect::<Vec<El>>();

  let divider = (!others.is_empty())
    .then(|| el().w_full().py(space::SPACE_1).child(hairline(p.line)));

  col()
    .key("levels")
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

fn list(s: &State, theme: &Theme, picker: &Picker) -> El {
  let p = theme.palette;

  let Models { folds, shown } = s.models(picker);

  let highlighted = picker.pick.at(&picker.search.text, shown.len());

  let at = picker.at;

  let active = s.active(at);

  let (options, config) = s.options(at);

  let config = &config;

  let current = Category::Model
    .find(options)
    .map(|option| option.chosen(config));

  let field = text_input(&picker.search, typography::BODY)
    .key("model-search")
    .label("Search models")
    .placeholder("Search models...", p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .on_edit_opt(|s: &mut State| {
      s.picker_mut().map(|picker| &mut picker.search)
    });

  let rows =
    shown
      .iter()
      .enumerate()
      .map(|(index, (harness, option, value))| {
        let selected = **harness == active && current == Some(&value.value);

        let star = star::star(
          s,
          theme,
          format!("star-{harness}-{}", value.value),
          harness,
          &value.value,
          20.0,
        );

        let star = if index == highlighted || s.favorite(harness, &value.value)
        {
          star
        } else {
          star.group_opacity(0.0, 1.0)
        };

        let harness = (*harness).clone();

        let id = option.id.clone();

        let target = value.value.clone();

        selectable::selectable(
          row()
            .key(format!("model-{harness}-{}", value.value))
            .w_full()
            .h(ROW)
            .px(space::SPACE_2)
            .gap(space::SPACE_2)
            .center_y()
            .radius(radius::XS),
          p,
          index == highlighted,
        )
        .hover_group()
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
        .child(el().grow(1.0))
        .child(star)
        .on_press(move |s: &mut State| {
          s.choose_model(at, harness.clone(), id.clone(), target.clone());
        })
      });

  let favorites = picker.favorites();

  let tab = s.tab(picker);

  let panel = s
    .unready(&tab)
    .filter(|_| !favorites && picker.search.text.trim().is_empty())
    .map(|probe| setup(s, theme, &tab, probe));

  let empty = (shown.is_empty() && panel.is_none()).then(|| {
    if favorites {
      return row().w_full().h(ROW).center().child(
        text("No favorites yet")
          .font(typography::BODY)
          .color(p.ink_secondary),
      );
    }

    row().w_full().h(ROW).px(space::SPACE_2).center_y().child(
      text("No models found")
        .font(typography::BODY)
        .color(p.ink_secondary),
    )
  });

  let more = folds.then(|| {
    let label = if picker.more {
      "Show less"
    } else {
      "Show more"
    };

    row()
      .key(Picker::MORE)
      .w_full()
      .h(ROW)
      .px(space::SPACE_2)
      .center_y()
      .radius(radius::XS)
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .label(label)
      .child(text(label).font(typography::BODY).color(p.ink_secondary))
      .on_press(|s: &mut State| {
        if let Some(picker) = s.picker_mut() {
          picker.more = !picker.more;
        }
      })
  });

  col()
    .key("models")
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
        .children(panel)
        .children(rows)
        .children(empty)
        .children(more)
        .scroll(ScrollSpec::default()),
    )
}

pub(crate) fn menu(s: &State, theme: &Theme, picker: &Picker) -> El {
  let p = theme.palette;

  let rule = || el().w(1.0).h_full().fill(p.line);

  let rail = rail(s, theme, picker);

  let list = list(s, theme, picker);

  let levels = levels(s, theme, picker);

  let menu = col()
    .key("model-menu")
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.palette))
    .clip_x();

  let beside = s.beside(picker.at);

  let menu = if beside {
    menu
      .anchored(side_chat::CARD, Side::Top, Align::Start, 6.0)
      .anchored_in(side_chat::KEY)
  } else {
    menu
      .anchored("model-picker", Side::Top, Align::End, 6.0)
      .anchored_in("model-bounds")
  };

  let menu = if beside || s.frame.width() < WIDE + space::SPACE_2 * 2.0 {
    menu
      .w(STACK)
      .max_h_frac(TALLEST)
      .child(
        row()
          .w_full()
          .h(HEIGHT - STEPS)
          .shrink()
          .min_h(0.0)
          .child(rail)
          .child(rule())
          .child(list.w(STACK - RAIL - 1.0)),
      )
      .child(hairline(p.line))
      .child(levels.w_full().h(STEPS).shrink().min_h(0.0))
  } else {
    menu.w(WIDE).child(
      row()
        .w_full()
        .h(HEIGHT)
        .child(rail)
        .child(rule())
        .child(list.w(LIST))
        .child(rule())
        .child(levels.w(LEVELS).h_full()),
    )
  };

  menu.child(footer(s, theme, picker))
}

pub(crate) fn mode(
  theme: &Theme,
  at: Selection,
  key: &str,
  (harness, options, config): (
    HarnessName,
    &[ConfigOption],
    &BTreeMap<String, String>,
  ),
) -> Option<El> {
  let p = theme.palette;

  let option = Category::Mode.find(options)?;

  let label = chosen(options, config, &Category::Mode)?.to_owned();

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
      .label(option.name.clone())
      .help(option.name.clone())
      .child(text(label).font(typography::CAPTION).color(p.ink_tertiary))
      .on_press(choose(at, &harness, option, key.to_owned())),
  )
}

pub(crate) fn picker(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let open = s.picker().is_some_and(|picker| picker.at == s.selection);

  let harness = s.active(s.selection);

  let (options, config) = s.options(s.selection);

  let config = &config;

  let label = match (
    chosen(options, config, &Category::Model),
    chosen(options, config, &Category::ThoughtLevel),
  ) {
    (Some(model), Some(level)) => format!("{} {level}", short(model)),
    (Some(model), None) => short(model),
    (None, _) => s.label(&harness),
  };

  let help = format!("{} · {label}", s.label(&harness));

  let trigger = row()
    .key("model-picker")
    .h(28.0)
    .min_w(MARK)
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
    .label("Model")
    .child(brand::mark(theme, &harness, 16.0))
    .child(
      text(label)
        .font(typography::UI_STRONG)
        .color(p.ink_secondary)
        .truncate_fade()
        .max_w(224.0)
        .min_w(0.0)
        .shrink(),
    );

  let trigger = match s.choices_blocked(s.selection) {
    Some(reason) => trigger.opacity(0.4).help(reason),
    None => trigger
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .help(help)
      .on_press(|s: &mut State, tx: &mut Tx| s.toggle_picker(tx)),
  };

  let container = el().min_w(MARK).shrink_by(YIELD).child(trigger);

  let container = container.children(open.then(|| {
    el().key("model-bounds").pin(
      Some(-BOUNDS),
      Some(-BOUNDS),
      Some(-space::SPACE_2),
      Some(0.0),
    )
  }));

  popover::popover(s, theme, open, container)
}

fn rail(s: &State, theme: &Theme, picker: &Picker) -> El {
  let p = theme.palette;

  let listed = s.listed(picker.at);

  let (ready, unready) = listed.split_at(
    listed
      .iter()
      .take_while(|harness| s.unready(harness).is_none())
      .count(),
  );

  let favorites = tile(theme, "rail-favorites", picker.rail == Rail::Favorites)
    .label("Favorites")
    .help("Favorites")
    .child(icon(&glyph::STAR_FILLED, 18.0).color(p.ink))
    .on_press(|s: &mut State| {
      if let Some(picker) = s.picker_mut() {
        picker.rail = Rail::Favorites;
      }
    });

  let divider = (!ready.is_empty() && !unready.is_empty()).then(|| {
    el()
      .key("rail-divider")
      .size(36.0, 9.0)
      .center()
      .child(el().size(20.0, 1.0).fill(p.line_strong))
  });

  let add = tile(theme, "picker-add-provider", false)
    .label("Add provider")
    .help("Add provider")
    .child(icon(&glyph::PLUS, 16.0).color(p.ink_secondary))
    .on_press(|s: &mut State, tx: &mut Tx| {
      s.close_popover();
      s.add_provider(tx);
    });

  col()
    .key("rail")
    .w(RAIL)
    .h_full()
    .padding(space::SPACE_1)
    .gap(space::SPACE_1)
    .child(favorites)
    .child(
      col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::SPACE_1)
        .children(
          ready
            .iter()
            .map(|harness| rail_item(s, theme, picker, harness)),
        )
        .children(divider)
        .children(
          unready
            .iter()
            .map(|harness| rail_item(s, theme, picker, harness)),
        )
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(space::SPACE_6),
    )
    .child(add)
}

fn rail_item(
  s: &State,
  theme: &Theme,
  picker: &Picker,
  harness: &HarnessName,
) -> El {
  let p = theme.palette;

  let label = s.label(harness);

  let unready = s.unready(harness);

  let selected = picker.rail != Rail::Favorites && *harness == s.tab(picker);

  let mark = brand::mark(theme, harness, 20.0);

  let badge = unready.map(|probe| {
    let color = match probe.status {
      ProbeStatus::Checking => p.ink_tertiary,
      ProbeStatus::Unauthenticated | ProbeStatus::Warning => p.blush,
      ProbeStatus::Disabled
      | ProbeStatus::Error
      | ProbeStatus::Missing
      | ProbeStatus::Ready => p.danger,
    };

    el()
      .key(format!("rail-{harness}/badge"))
      .size(7.0, 7.0)
      .radius(radius::FULL)
      .fill(color)
      .box_shadow(shadow::ring(p.surface_float))
      .pin(None, None, Some(6.0), Some(6.0))
  });

  let item = tile(theme, &format!("rail-{harness}"), selected)
    .label(label.clone())
    .child(if unready.is_some() {
      mark.opacity(0.4)
    } else {
      mark
    })
    .children(badge);

  if s.locked(picker.at).is_some_and(|locked| locked != harness) {
    return item.opacity(0.4).help(format!(
      "{label} is unavailable in this thread. Start a new thread to \
       switch harnesses."
    ));
  }

  let help = match unready {
    Some(probe) => format!("{label}: {}", providers::status(probe)),
    None => s
      .model
      .harnesses()
      .get(harness)
      .and_then(|probe| composer::unavailable(&label, probe))
      .map_or(label, |(title, _)| title),
  };

  let name = harness.clone();

  item.help(help).on_press(move |s: &mut State| {
    if let Some(picker) = s.picker_mut() {
      picker.rail = Rail::Harness(name.clone());
    }
  })
}

fn setting(
  theme: &Theme,
  at: Selection,
  harness: &HarnessName,
  option: &ConfigOption,
  label: &str,
) -> El {
  let p = theme.palette;

  let key = format!("setting-{}", option.id);

  row()
    .key(key.clone())
    .w_full()
    .py(space::SPACE_1)
    .px(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::XS)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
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
    .on_press(choose(at, harness, option, key))
}

fn setup(s: &State, theme: &Theme, harness: &HarnessName, probe: &Probe) -> El {
  let p = theme.palette;

  let message = probe.message.clone().map(|message| {
    text(message.clone())
      .font(typography::CAPTION)
      .color(p.ink_tertiary)
      .wrap()
      .max_lines(4)
      .w_full()
      .help(message)
  });

  let methods = probe
    .auth
    .iter()
    .filter(|_| probe.status == ProbeStatus::Unauthenticated)
    .map(|method| {
      providers::sign_in(s, theme, "picker", harness, method.clone())
    });

  let action = match probe.status {
    ProbeStatus::Checking
    | ProbeStatus::Ready
    | ProbeStatus::Unauthenticated => None,
    ProbeStatus::Error | ProbeStatus::Warning => {
      let harness = harness.clone();

      Some(
        Button::new("picker-recheck", "Re-check")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Outline)
          .build(theme)
          .on_press(move |s: &mut State| s.probe(Some(harness.clone()))),
      )
    }
    ProbeStatus::Disabled | ProbeStatus::Missing => Some(
      Button::new("picker-providers", "Open Providers settings")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(|s: &mut State| {
          s.close_popover();
          s.overlays.open(Modal::Settings(Pane::Providers));
        }),
    ),
  };

  col()
    .key("picker-setup")
    .w_full()
    .px(space::SPACE_2)
    .py(space::SPACE_2)
    .gap(space::SPACE_2)
    .child(
      row()
        .gap(space::SPACE_2)
        .center_y()
        .child(brand::mark(theme, harness, 16.0))
        .child(
          text(s.label(harness))
            .font(typography::UI_STRONG)
            .color(p.ink),
        ),
    )
    .child(
      text(providers::status(probe))
        .key("picker-setup/status")
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .w_full(),
    )
    .children(message)
    .children(methods)
    .children(action)
}

fn short(name: &str) -> String {
  name
    .strip_prefix("Claude ")
    .or_else(|| name.strip_prefix("GPT-"))
    .map_or_else(|| name.to_owned(), |rest| rest.replacen('-', " ", 1))
}

fn speed(
  theme: &Theme,
  at: Selection,
  harness: &HarnessName,
  options: &[ConfigOption],
  config: &BTreeMap<String, String>,
) -> Option<El> {
  let p = theme.palette;

  let option = Category::Speed.find(options)?;

  let current = option.chosen(config);

  Some(
    row()
      .key("picker-speed")
      .h(28.0)
      .px(2.0)
      .gap(2.0)
      .center_y()
      .radius(radius::MD)
      .fill(p.fill_hover)
      .label(option.name.clone())
      .children(option.values.iter().map(|value| {
        let on = value.value == current;

        let harness = harness.clone();

        let id = option.id.clone();

        let target = value.value.clone();

        row()
          .key(format!("speed-{}", value.value))
          .h(24.0)
          .px(space::SPACE_2)
          .center_y()
          .radius(radius::SM)
          .fill(if on {
            p.fill_selected
          } else {
            Color::TRANSPARENT
          })
          .hover_fill(p.fill_selected)
          .label(value.name.clone())
          .child(
            text(value.name.clone())
              .font(typography::CAPTION)
              .color(if on { p.ink } else { p.ink_secondary }),
          )
          .on_press(move |s: &mut State| {
            s.choose_model(at, harness.clone(), id.clone(), target.clone());
          })
      })),
  )
}

fn tile(theme: &Theme, key: &str, selected: bool) -> El {
  let p = theme.palette;

  el()
    .key(key)
    .size(36.0, 36.0)
    .center()
    .radius(radius::MD)
    .fill(if selected {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .children(selected.then(|| {
      el().size(3.0, 20.0).radius(radius::FULL).fill(p.ink).pin(
        None,
        Some(8.0),
        Some(-4.0),
        None,
      )
    }))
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
