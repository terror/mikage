use super::*;

const READABLE: f32 = 4.8;

const VISIBLE: f32 = 3.2;

pub(crate) struct Seed {
  pub(crate) accent: u32,
  pub(crate) canvas: u32,
  pub(crate) colors: BTreeMap<String, u32>,
  pub(crate) tone: Tone,
}

impl Seed {
  fn derive(&self) -> Palette {
    let base = Palette::tokens(self.tone);

    let page = Color::srgba(self.canvas | 0xff);

    let accent = Color::srgba(self.accent | 0xff);

    let [canvas, a, b, _] = page.to_oklab();

    let (floor, away, wash, [sidebar, recessed, float, raised, soft]) =
      match self.tone {
        Tone::Dark => (0.145, 0.04, 0.08, [-0.015, -0.02, 0.025, 0.05, 0.06]),
        Tone::Light => (0.0, -0.04, 0.06, [-0.02, -0.02, 0.015, 0.02, -0.035]),
      };

    let surface = |step: f32| {
      let start = if step > 0.0 {
        canvas.max(floor)
      } else {
        canvas
      };

      Color::from_oklab([(start + step).clamp(0.0, 1.0), a, b, 1.0])
    };

    let surfaces = [
      page,
      surface(sidebar),
      surface(recessed),
      surface(float),
      surface(raised),
      surface(soft),
    ];

    let tint = (0.02 / a.hypot(b).max(0.02)).min(1.0);

    let tinted = |ink: Color| {
      Color::from_oklab([ink.to_oklab()[0], a * tint, b * tint, 1.0])
    };

    let strong =
      rune_kit::legible_on_all(tinted(base.ink_strong), &surfaces, READABLE);

    let selected =
      |surface: Color| blend(surface, strong, base.fill_selected.a);

    let grounds = surfaces
      .into_iter()
      .chain([page, surface(sidebar)].map(selected))
      .collect::<Vec<Color>>();

    let readable =
      |color: Color| rune_kit::legible_on_all(color, &grounds, READABLE);

    let visible =
      |color: Color| rune_kit::legible_on_all(color, &grounds, VISIBLE);

    let fill = |fill: Color| strong.alpha(fill.a);

    let primary = visible(accent);

    let shift = |step: f32| {
      let [l, a, b, alpha] = primary.to_oklab();
      Color::from_oklab([(l + step).clamp(0.0, 1.0), a, b, alpha])
    };

    let (blush, danger) = (readable(base.blush), readable(base.danger));

    let (add, del) = (readable(base.diff_add), readable(base.diff_del));

    let [page, bg_sidebar, recessed, float, raised, soft] = surfaces;

    Palette {
      bg_page: page,
      bg_sidebar,
      blush,
      blush_wash: blush.alpha(base.blush_wash.a),
      danger,
      danger_wash: danger.alpha(base.danger_wash.a),
      diff_add: add,
      diff_add_wash: blend(page, add, wash),
      diff_del: del,
      diff_del_wash: blend(page, del, wash),
      fill_hover: fill(base.fill_hover),
      fill_press: fill(base.fill_press),
      fill_selected: fill(base.fill_selected),
      focus: primary,
      ink: readable(tinted(base.ink)),
      ink_disabled: tinted(base.ink_disabled),
      ink_secondary: readable(tinted(base.ink_secondary)),
      ink_strong: strong,
      ink_tertiary: readable(tinted(base.ink_tertiary)),
      keycap: fill(base.keycap),
      line: fill(base.line),
      line_strong: fill(base.line_strong),
      link: readable(accent),
      on_primary: rune_kit::legible(page, primary, READABLE),
      primary,
      primary_hover: shift(away),
      primary_press: shift(-away),
      selection: primary.alpha(0.3),
      signal_connected: visible(base.signal_connected),
      signal_connecting: visible(base.signal_connecting),
      surface_float: float,
      surface_raised: raised,
      surface_recessed: recessed,
      surface_soft: soft,
      ..base
    }
  }

  pub(crate) fn new(tone: Tone, canvas: u32, accent: u32) -> Self {
    Self {
      accent,
      canvas,
      colors: BTreeMap::new(),
      tone,
    }
  }

  pub(crate) fn palette(&self) -> Palette {
    let mut palette = self.derive();

    let page = self.colors.get("bg.page").copied().unwrap_or(self.canvas);

    for (token, color) in &self.colors {
      if let Some(role) = palette.role(token) {
        *role = Color::srgba(match token.as_str() {
          "diff.add.wash" | "diff.del.wash" => {
            swatch::composite(*color, page | 0xff)
          }
          _ => *color,
        });
      }
    }

    palette
  }
}

fn blend(bottom: Color, top: Color, amount: f32) -> Color {
  let (bottom, top) = (bottom.to_oklab(), top.to_oklab());

  Color::from_oklab(std::array::from_fn(|lane| {
    bottom[lane] + (top[lane] - bottom[lane]) * amount
  }))
}
