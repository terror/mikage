use super::*;

const CARD: f32 = 186.0;

const DOT: f32 = 14.0;

const PREVIEW: f32 = 84.0;

fn card(s: &State, theme: &Theme, skin: &Skin) -> El {
  let p = theme.palette;

  let chosen = s.theme(p.tone).id == skin.id;

  let tone = skin.sample(p.tone).map(|look| look.palette.tone);

  let id = skin.id.clone();

  col()
    .key(format!("theme-{}", skin.id))
    .w(CARD)
    .px(space::SPACE_2)
    .py(space::SPACE_2)
    .gap(space::SPACE_2)
    .radius(radius::LG)
    .box_shadow(if chosen {
      Shadow {
        spread: 2.0,
        ..shadow::ring(p.focus)
      }
    } else {
      shadow::ring(p.line)
    })
    .hover_fill(p.fill_hover)
    .label(&skin.name)
    .child(
      row()
        .w_full()
        .h(PREVIEW)
        .clip_rounded(radius::MD)
        .children(skin.looks.iter().map(|look| preview(&look.palette))),
    )
    .child(
      row()
        .w_full()
        .px(space::SPACE_1)
        .gap(space::SPACE_1)
        .center_y()
        .child(
          text(skin.name.clone())
            .font(typography::ROW_STRONG)
            .color(p.ink)
            .truncate_fade()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .children(skin.looks.iter().map(|look| {
          dot(p, look.palette.bg_page, DOT).center().child(
            el()
              .size(DOT / 2.0, DOT / 2.0)
              .radius(radius::FULL)
              .fill(look.palette.primary),
          )
        })),
    )
    .child(
      row()
        .w_full()
        .gap(space::SPACE_1)
        .children(skin.looks.iter().map(|look| mode(s, theme, skin, look))),
    )
    .on_press(move |s: &mut State| s.choose_theme(&id, tone))
}

fn dot(p: &Palette, color: Color, size: f32) -> El {
  el()
    .size(size, size)
    .radius(radius::FULL)
    .fill(color)
    .box_shadow(shadow::ring(p.line_strong))
}

fn mode(s: &State, theme: &Theme, skin: &Skin, look: &Look) -> El {
  let p = theme.palette;

  let tone = look.palette.tone;

  let chosen = s.theme(tone).id == skin.id;

  let ink = if chosen { p.ink } else { p.ink_secondary };

  let name = tone.name();

  let id = skin.id.clone();

  selectable::selectable(
    row()
      .key(format!("theme-{}-{}", skin.id, name.to_lowercase()))
      .grow(1.0)
      .flex_basis(0.0)
      .h(24.0)
      .gap(space::SPACE_1)
      .center()
      .radius(radius::MD),
    p,
    chosen,
  )
  .label(format!("Use {} in {} mode", skin.name, name.to_lowercase()))
  .children(chosen.then(|| icon(&glyph::CHECK, 12.0).color(ink)))
  .child(text(name).font(typography::CAPTION).color(ink))
  .on_press(move |s: &mut State| s.choose_theme(&id, Some(tone)))
}

fn preview(p: &Palette) -> El {
  let bar = |width: f32, ink: Color| {
    el().w(width).h(4.0).radius(radius::FULL).fill(ink)
  };

  row()
    .grow(1.0)
    .flex_basis(0.0)
    .min_w(0.0)
    .h_full()
    .fill(p.bg_page)
    .child(el().w(18.0).h_full().fill(p.bg_sidebar))
    .child(el().w(1.0).h_full().fill(p.line))
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .px(space::SPACE_2)
        .py(space::SPACE_2_5)
        .gap(space::SPACE_1_5)
        .child(bar(40.0, p.ink))
        .child(bar(28.0, p.ink_tertiary))
        .child(el().grow(1.0))
        .child(
          row()
            .w_full()
            .h(18.0)
            .px(space::SPACE_1)
            .center_y()
            .radius(radius::SM)
            .fill(p.surface_float)
            .box_shadow(shadow::ring(p.line_strong))
            .child(el().grow(1.0))
            .child(el().size(10.0, 10.0).radius(radius::FULL).fill(p.primary)),
        ),
    )
}

pub(crate) fn swatches(theme: &Theme, look: &Look) -> El {
  row().gap(space::SPACE_1).children(
    [look.palette.bg_page, look.palette.primary]
      .map(|color| dot(theme.palette, color, 12.0)),
  )
}

pub(crate) fn themes(s: &State, theme: &Theme) -> El {
  #[cfg(not(target_arch = "wasm32"))]
  let add = Some(
    Button::new("theme-add", "Add theme")
      .size(ButtonSize::Sm)
      .variant(ButtonVariant::Outline)
      .build(theme)
      .on_press(|_: &mut State, tx: &mut Tx| State::browse_themes(tx)),
  );

  #[cfg(target_arch = "wasm32")]
  let add = None::<El>;

  col()
    .w_full()
    .pt(space::SPACE_4)
    .gap(space::SPACE_3)
    .child(
      row()
        .w_full()
        .center_y()
        .child(settings::heading(theme, "Themes").grow(1.0))
        .children(add),
    )
    .child(
      row()
        .key("themes")
        .w_full()
        .flex_wrap()
        .gap(space::SPACE_3)
        .children(s.gallery.skins.iter().map(|skin| card(s, theme, skin))),
    )
}
