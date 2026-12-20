use super::*;

const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

const LOCAL: &str = "local";

const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

const WIDTH: f32 = 640.0;

pub(crate) fn adding(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let adding = s.adding.as_ref()?;

  let p = theme.palette;

  let steps = [
    (AddStep::Provider, "Provider"),
    (AddStep::Identity, "Identity"),
    (AddStep::Config, "Config"),
  ];

  let current = steps
    .iter()
    .position(|(step, _)| *step == adding.step)
    .unwrap_or_default();

  let strip = row()
    .key("add-provider-steps")
    .w_full()
    .gap(space::SPACE_2)
    .children(steps.iter().enumerate().map(|(index, (_, name))| {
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
        .child(text(*name).font(typography::UI).color(if index == current {
          p.ink
        } else {
          p.ink_secondary
        }))
    }));

  let lens = provider::lens(|s: &mut State| {
    &mut s.adding.get_or_insert_default().instance
  });

  let body = match adding.step {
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
              &mut s.adding.get_or_insert_default().instance.label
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
            |s: &mut State| &mut s.adding.get_or_insert_default().id,
          ),
        ),
      ],
    ),
    AddStep::Config => settings::group(
      theme,
      provider::fields(
        theme,
        "add-provider",
        &adding.instance,
        &lens,
        &adding.template(&s.builtins),
      ),
    ),
  };

  let error = adding.instance.error.clone().map(|error| {
    text(error)
      .key("add-provider-error")
      .font(typography::CAPTION)
      .color(p.danger)
      .wrap()
      .w_full()
  });

  let next = if adding.step == AddStep::Config {
    "Add provider"
  } else {
    "Next"
  };

  let footer = row()
    .w_full()
    .px(space::SPACE_6)
    .py(space::SPACE_4)
    .gap(space::SPACE_2)
    .justify_end()
    .fill(p.ink.alpha(0.022))
    .child(
      Button::new("add-provider-cancel", "Cancel")
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .on_press(|s: &mut State| s.adding = None),
    )
    .children((adding.step != AddStep::Provider).then(|| {
      Button::new("add-provider-back", "Back")
        .variant(ButtonVariant::Outline)
        .build(theme)
        .on_press(|s: &mut State| s.add_back())
    }))
    .child(
      Button::new("add-provider-next", next)
        .variant(ButtonVariant::Primary)
        .build(theme)
        .on_press(|s: &mut State| s.add_next()),
    );

  let card = el()
    .key("add-provider-dialog")
    .w(WIDTH.min(width - space::SPACE_8))
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .child(
      col()
        .w_full()
        .clip_rounded(radius::XL)
        .child(
          col()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_6)
            .gap(space::SPACE_4)
            .child(
              col()
                .w_full()
                .gap(space::SPACE_1)
                .child(text("Add provider").font(TITLE).color(p.ink))
                .child(
                  text(
                    "Run another agent on this server: a copy of a built-in \
                     harness with its own settings, or any local ACP command.",
                  )
                  .font(BODY)
                  .color(p.ink_secondary)
                  .wrap()
                  .w_full(),
                ),
            )
            .child(strip)
            .child(body)
            .children(error),
        )
        .child(hairline(p.line))
        .child(footer),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("add-provider-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.adding = None),
      )
      .child(card),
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
        if let Some(adding) = &mut s.adding {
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
      if let Some(adding) = &mut s.adding {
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
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(label.to_owned())
    .child(mark)
    .child(
      text(label.to_owned())
        .font(typography::UI)
        .color(p.ink)
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .children(
      selected.then(|| icon(&glyph::CHECK, 14.0).color(theme.palette.ink)),
    )
}
