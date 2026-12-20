use super::*;

pub(crate) const DELAY: i64 = 400;

const STATUS: f32 = 20.0;

const FADE: &[rune::Beat] = &[
  rune::Beat::new(0.0).opacity(0.0).scale(0.98),
  rune::Beat::new(0.15).easing(Easing::EASE_OUT),
];

pub(crate) fn loading(theme: &Theme, boot: Boot, shown: bool) -> El {
  let p = theme.palette;

  col()
    .key("loading")
    .w_full()
    .h_full()
    .fill(p.bg_page)
    .center()
    .window_drag()
    .children(shown.then(|| {
      col()
        .key("loading-mark")
        .items_center()
        .looping(LoopSpec::sequence(rune::Sequence::new(FADE)))
        .child(el().h(STATUS + space::SPACE_6))
        .child(logo::logo(64.0, p.ink_strong, p.bg_page, p.logo_cheek))
        .child(
          row()
            .key("loading-status")
            .h(STATUS)
            .mt(space::SPACE_6)
            .gap(space::SPACE_1_5)
            .center_y()
            .label(boot.word())
            .child(status_glyph::status_glyph(theme, Status::Working))
            .child(
              text(boot.word())
                .font(typography::CAPTION)
                .color(p.ink_tertiary),
            ),
        )
    }))
}
