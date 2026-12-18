use super::*;

pub(crate) fn get(dark: bool) -> &'static Kit {
  static DARK: OnceLock<Kit> = OnceLock::new();
  static LIGHT: OnceLock<Kit> = OnceLock::new();

  (if dark { &DARK } else { &LIGHT }).get_or_init(|| build(dark))
}

fn build(dark: bool) -> Kit {
  let p = Palette::get(dark);

  let mut kit = Kit::from_palette_focus(
    PaletteSeed {
      accent: p.ink,
      bg: p.bg_page,
      fg: p.ink,
    },
    PaletteFocus::Ink,
  );

  let c = &mut kit.c;
  (c.bg_accent, c.icon_accent, c.text_accent) = (p.primary, p.ink, p.ink);
  (c.border_base, c.border_focus, c.border_strong) =
    (p.line, p.focus, p.line_strong);
  (c.border_active, c.info.fg, c.info.icon) = (p.focus, p.ink, p.ink);
  (c.hover, c.pressed, c.scrim) = (p.fill_hover, p.fill_press, p.scrim);
  (c.danger.fg, c.danger.icon, c.danger.bg) =
    (p.danger, p.danger, p.danger_wash);

  kit.roles.added = Some(p.ink);
  kit.roles.link = Some(p.ink);
  kit.roles.removed = Some(p.ink_tertiary);
  kit.elevation.floating = shadow::pop(dark).to_vec();
  kit.elevation.overlay = shadow::overlay(dark).to_vec();
  kit.elevation.raised = shadow::float(dark).to_vec();
  kit.motion.hover = Some((Anim::INSTANT, Anim::INSTANT));
  kit.motion.overlay = motion::SNAP;
  kit.radius = rune_kit::Radius {
    lg: radius::LG,
    md: radius::MD,
    sm: radius::SM,
    xl: radius::XL,
    xs: radius::XS,
  };

  kit
}
