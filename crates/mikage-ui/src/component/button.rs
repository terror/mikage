use super::*;

pub(crate) struct Button<'a> {
  key: String,
  keys: Vec<String>,
  label: &'a str,
  size: ButtonSize,
  variant: ButtonVariant,
}

impl<'a> Button<'a> {
  pub(crate) fn build(self, theme: &Theme) -> El {
    let p = theme.palette;

    let (fill, hover, press, ink) = match self.variant {
      ButtonVariant::Danger => {
        (Color::TRANSPARENT, p.fill_hover, p.fill_press, p.danger)
      }
      ButtonVariant::Ghost | ButtonVariant::Outline => {
        (Color::TRANSPARENT, p.fill_hover, p.fill_press, p.ink)
      }
      ButtonVariant::Primary => {
        (p.primary, p.primary_hover, p.primary_press, p.on_primary)
      }
      ButtonVariant::Quiet => (
        Color::TRANSPARENT,
        p.fill_hover,
        p.fill_press,
        p.ink_secondary,
      ),
    };

    let mut button = row()
      .key(self.key)
      .h(self.size.height())
      .px(self.size.padding())
      .gap(space::SPACE_1_5)
      .center()
      .radius(radius::FULL)
      .fill(fill)
      .hover_fill(hover)
      .press_fill(press)
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
      .press_scale(motion::PRESS)
      .child(
        text(self.label.to_owned())
          .font(self.size.font())
          .color(ink),
      );

    if matches!(self.variant, ButtonVariant::Danger | ButtonVariant::Outline) {
      button = button.box_shadow(shadow::ring(p.line_strong));
    }

    if !self.keys.is_empty() {
      button = button.child(if self.variant == ButtonVariant::Primary {
        keycap::keycap_on(
          &self.keys,
          p.on_primary.alpha(0.12),
          p.on_primary.alpha(0.6),
        )
      } else {
        keycap::keycap(theme, &self.keys)
      });
    }

    button
  }

  pub(crate) fn keys(
    self,
    keys: impl IntoIterator<Item = impl Into<String>>,
  ) -> Self {
    Self {
      keys: keys.into_iter().map(Into::into).collect(),
      ..self
    }
  }

  pub(crate) fn new(key: impl Into<String>, label: &'a str) -> Self {
    Self {
      key: key.into(),
      keys: Vec::new(),
      label,
      size: ButtonSize::Md,
      variant: ButtonVariant::Ghost,
    }
  }

  pub(crate) fn size(self, size: ButtonSize) -> Self {
    Self { size, ..self }
  }

  pub(crate) fn variant(self, variant: ButtonVariant) -> Self {
    Self { variant, ..self }
  }
}
