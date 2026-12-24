use super::*;

const LOCAL: &str = "local";

const WIDTH: f32 = 640.0;

pub(crate) fn adding(
  s: &State,
  theme: &Theme,
  window: f32,
  adding: &AddProvider,
) -> El {
  let p = theme.palette;

  let steps = ["Provider", "Identity", "Config"];

  let current = match adding.step {
    AddStep::Provider => 0,
    AddStep::Identity => 1,
    AddStep::Config(_) => 2,
  };

  let strip = row()
    .key("add-provider-steps")
    .w_full()
    .gap(space::SPACE_2)
    .children(steps.into_iter().enumerate().map(|(index, name)| {
      let marker = if index < current {
        el()
          .size(20.0, 20.0)
          .center()
          .radius(radius::FULL)
          .fill(p.primary)
          .child(icon(&glyph::CHECK, 12.0).color(p.on_primary))
      } else {
        el()
          .size(20.0, 20.0)
          .center()
          .radius(radius::FULL)
          .box_shadow(shadow::ring(p.line_strong))
          .child(
            text((index + 1).to_string())
              .font(typography::CAPTION)
              .color(p.ink_secondary),
          )
      };

      row()
        .grow(1.0)
        .flex_basis(0.0)
        .h(32.0)
        .px(space::SPACE_2)
        .gap(space::SPACE_2)
        .center_y()
        .radius(radius::MD)
        .fill(if index == current {
          p.fill_selected
        } else {
          Color::TRANSPARENT
        })
        .child(marker)
        .child(text(name).font(typography::UI).color(if index == current {
          p.ink
        } else {
          p.ink_secondary
        }))
    }));

  let lens = provider::lens(|s: &mut State| {
    Some(&mut s.overlays.form_mut::<AddProvider>()?.instance)
  });

  let body = match &adding.step {
    AddStep::Provider => providers(s, theme, adding),
    AddStep::Identity => settings::group(
      theme,
      [
        provider::block(
          theme,
          "Label",
          "Shown in the provider list and the model picker.",
          provider::input(
            theme,
            "add-provider-label".into(),
            "Label",
            &adding.instance.label,
            &adding.id.text,
            |s: &mut State| {
              Some(&mut s.overlays.form_mut::<AddProvider>()?.instance.label)
            },
          ),
        ),
        provider::block(
          theme,
          "Instance ID",
          "Lowercase letters and digits, with hyphens between words. Names \
           the harness in settings, the CLI and agent tools.",
          provider::input(
            theme,
            "add-provider-id".into(),
            "Instance ID",
            &adding.id,
            "e.g. my-agent",
            |s: &mut State| Some(&mut s.overlays.form_mut::<AddProvider>()?.id),
          ),
        ),
      ],
    ),
    AddStep::Config(name) => settings::group(
      theme,
      provider::fields(
        theme,
        "add-provider",
        &adding.instance,
        &lens,
        &adding.template(name, &s.builtins),
      ),
    ),
  };

  let error = adding.instance.phase.refusal().map(|refusal| {
    text(refusal.to_owned())
      .key("add-provider-error")
      .font(typography::CAPTION)
      .color(p.danger)
      .wrap()
      .w_full()
  });

  let next = match adding.step {
    AddStep::Config(_) => "Add provider",
    AddStep::Identity | AddStep::Provider => "Next",
  };

  let cancel = Button::new("add-provider-cancel", "Cancel")
    .size(ButtonSize::Md)
    .variant(ButtonVariant::Quiet)
    .build(theme)
    .on_press(State::close_top);

  let back = (adding.step != AddStep::Provider).then(|| {
    Button::new("add-provider-back", "Back")
      .size(ButtonSize::Md)
      .variant(ButtonVariant::Outline)
      .build(theme)
      .on_press(|s: &mut State| {
        if let Some(adding) = s.overlays.form_mut::<AddProvider>() {
          adding.back();
        }
      })
  });

  let next = Button::new("add-provider-next", next)
    .size(ButtonSize::Md)
    .variant(ButtonVariant::Primary)
    .build(theme)
    .on_press(|s: &mut State| s.add_next());

  let heading = col()
    .w_full()
    .gap(space::SPACE_1)
    .child(text("Add provider").font(dialog::TITLE).color(p.ink))
    .child(
      text(
        "Run another agent on this server: a copy of a built-in harness with \
         its own settings, or any local ACP command.",
      )
      .font(typography::ROW)
      .color(p.ink_secondary)
      .wrap()
      .w_full(),
    );

  dialog::shell(
    theme,
    "add-provider",
    [WIDTH, window],
    col()
      .gap(space::SPACE_4)
      .child(heading)
      .child(strip)
      .child(body)
      .children(error),
    [cancel].into_iter().chain(back).chain([next]),
  )
}

fn providers(s: &State, theme: &Theme, adding: &AddProvider) -> El {
  let tiles = s
    .builtins
    .iter()
    .map(|info| {
      let name = info.name.clone();

      tile(
        theme,
        format!("add-provider-{name}"),
        brand::mark(theme, &name, 18.0),
        &info.label,
        adding.base.as_ref() == Some(&name),
      )
      .on_press(move |s: &mut State| {
        if let Some(adding) = s.overlays.form_mut::<AddProvider>() {
          adding.base = Some(name.clone());
        }
      })
    })
    .chain([tile(
      theme,
      format!("add-provider-{LOCAL}"),
      icon(&glyph::TERMINAL, 18.0).color(theme.palette.ink_secondary),
      "Local ACP command",
      adding.base.is_none(),
    )
    .on_press(|s: &mut State| {
      if let Some(adding) = s.overlays.form_mut::<AddProvider>() {
        adding.base = None;
      }
    })])
    .collect::<Vec<El>>();

  let mut tiles = tiles.into_iter();

  let mut rows = Vec::new();

  while let Some(first) = tiles.next() {
    let second = tiles
      .next()
      .unwrap_or_else(|| el().grow(1.0).flex_basis(0.0).px(space::SPACE_3));

    rows.push(
      row()
        .w_full()
        .gap(space::SPACE_2)
        .child(first)
        .child(second),
    );
  }

  col().w_full().gap(space::SPACE_2).children(rows)
}

fn tile(
  theme: &Theme,
  key: String,
  mark: El,
  label: &str,
  selected: bool,
) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .grow(1.0)
    .flex_basis(0.0)
    .h(44.0)
    .px(space::SPACE_3)
    .gap(space::SPACE_2_5)
    .center_y()
    .radius(radius::LG)
    .box_shadow(if selected {
      shadow::ring(p.focus)
    } else {
      shadow::ring(p.line)
    })
    .hover_fill(p.fill_hover)
    .label(label.to_owned())
    .child(mark)
    .child(
      text(label.to_owned())
        .font(typography::UI)
        .color(p.ink)
        .flex_w(),
    )
    .children(
      selected.then(|| icon(&glyph::CHECK, 14.0).color(theme.palette.ink)),
    )
}
