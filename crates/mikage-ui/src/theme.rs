use super::*;

macro_rules! tokens {
  {
    $type:ty;
    $($name:ident = $token:literal, $value:expr;)*
  } => {
    $(pub(crate) const $name: $type = $value;)*

    #[cfg(test)]
    pub(crate) const ALL: &[(&str, $type)] = &[$(($token, $name)),*];
  };
}

pub(crate) mod ansi;
pub(crate) mod color;
pub(crate) mod drop_shadow;
pub(crate) mod elevate;
pub(crate) mod flex;
pub(crate) mod gallery;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod hex_color;
pub(crate) mod kit;
pub(crate) mod look;
pub(crate) mod motion;
pub(crate) mod palette;
pub(crate) mod radius;
pub(crate) mod seed;
pub(crate) mod shadow;
pub(crate) mod skin;
pub(crate) mod space;
pub(crate) mod swatch;
pub(crate) mod syntax;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod theme_file;
pub(crate) mod tone;
pub(crate) mod typography;

#[derive(Clone, Copy)]
pub(crate) struct Theme {
  pub(crate) ansi: &'static Ansi,
  pub(crate) dark: bool,
  pub(crate) kit: &'static Kit,
  pub(crate) palette: &'static Palette,
  pub(crate) reduced_motion: bool,
  pub(crate) syntax: &'static SyntaxTheme,
}

impl Theme {
  pub(crate) fn from_cx(cx: &Cx<State>, s: &State) -> Self {
    let tone = Tone::of(s.preferences.appearance.dark(cx.system_dark()));

    Self::new(s.look(tone), cx.is_reduced_motion())
  }

  pub(crate) fn new(look: &'static Look, reduced_motion: bool) -> Self {
    Self {
      ansi: &look.ansi,
      dark: look.palette.tone.dark(),
      kit: &look.kit,
      palette: &look.palette,
      reduced_motion,
      syntax: &look.syntax,
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{swatch::composite, *},
    serde_json::Value,
    std::{fmt::Debug, str::FromStr},
  };

  const TOKENS: &str = include_str!("../../../etc/design/tokens.json");

  fn contrast_ratio(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
  }

  fn hex(value: &Value) -> u32 {
    let hex = value.as_str().unwrap().trim_start_matches('#');
    let hex = if hex.len() == 6 {
      format!("{hex}ff")
    } else {
      hex.into()
    };
    u32::from_str_radix(&hex, 16).unwrap()
  }

  fn luminance(color: u32) -> f64 {
    let [r, g, b, _] = color.to_be_bytes();
    let channel = |c: u8| {
      let c = f64::from(c) / 255.0;
      if c <= 0.040_45 {
        c / 12.92
      } else {
        ((c + 0.055) / 1.055).powf(2.4)
      }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
  }

  fn number(value: &Value) -> f32 {
    value.to_string().parse().unwrap()
  }

  fn points(value: &Value) -> f32 {
    value
      .as_str()
      .unwrap()
      .trim_end_matches("px")
      .parse()
      .unwrap()
  }

  fn seconds<T: FromStr<Err: Debug>>(value: &Value) -> T {
    value
      .as_str()
      .unwrap()
      .trim_end_matches('s')
      .parse()
      .unwrap()
  }

  fn shadows(name: &str, dark: bool) -> Vec<Shadow> {
    let p = Palette::tokens(Tone::of(dark));
    let shadows = match name {
      "shadow.float" => shadow::float(&p).to_vec(),
      "shadow.none" => Vec::new(),
      "shadow.overlay" => shadow::overlay(&p).to_vec(),
      "shadow.pop" => shadow::pop(&p).to_vec(),
      "shadow.ring" => vec![shadow::ring(p.line_strong)],
      "shadow.well" => vec![shadow::well(p.line)],
      _ => panic!("unknown shadow token `{name}`"),
    };
    shadows
      .into_iter()
      .filter(|shadow| *shadow != Shadow::default())
      .collect()
  }

  #[test]
  fn contrast() {
    let surfaces = [
      "bg.sidebar",
      "bg.page",
      "surface.float",
      "surface.raised",
      "surface.recessed",
      "surface.soft",
    ];

    let packed = |color: Color| color.hex().parse::<HexColor>().unwrap().0;

    for (name, look) in Gallery::default()
      .skins
      .iter()
      .flat_map(|skin| skin.looks.iter().map(|look| (&skin.name, look)))
    {
      let mut palette = look.palette;

      let tone = palette.tone;

      let mut resolve = |token| packed(*palette.role(token).unwrap());

      let mut grounds = Vec::new();

      for surface in surfaces {
        grounds.push((surface.to_owned(), resolve(surface)));
      }

      for fill in ["fill.hover", "fill.selected"] {
        for surface in ["bg.sidebar", "bg.page"] {
          grounds.push((
            format!("{fill} on {surface}"),
            composite(resolve(fill), resolve(surface)),
          ));
        }
      }

      for text in [
        "ink.strong",
        "ink",
        "ink.secondary",
        "ink.tertiary",
        "blush",
        "danger",
      ] {
        for (ground, background) in &grounds {
          let ratio = contrast_ratio(resolve(text), *background);
          assert!(
            ratio >= 4.5,
            "{text} on {ground} is {ratio:.2}:1 ({name}, {tone:?})",
          );
        }
      }

      for code in syntax::HUES {
        let ratio =
          contrast_ratio(packed(look.syntax.color(code)), resolve("bg.page"));
        assert!(
          ratio >= 4.5,
          "{code:?} on bg.page is {ratio:.2}:1 ({name}, {tone:?})",
        );
      }

      for primary in ["primary", "primary.hover", "primary.press"] {
        let ratio = contrast_ratio(resolve("on-primary"), resolve(primary));
        assert!(
          ratio >= 4.5,
          "on-primary on {primary} is {ratio:.2}:1 ({name}, {tone:?})",
        );
      }
    }
  }

  #[test]
  fn tokens() {
    let tokens = serde_json::from_str::<Value>(TOKENS).unwrap();

    let colors = tokens["color"]["tokens"].as_array().unwrap();

    assert_eq!(colors.len(), color::ALL.len());

    for token in colors {
      let name = token["name"].as_str().unwrap();

      let (_, swatch) = color::ALL
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .unwrap_or_else(|| panic!("missing color token `{name}`"));

      assert_eq!(
        *swatch,
        Swatch::new(
          hex(&token["value"]["dark"]),
          hex(&token["value"]["light"])
        ),
        "{name}",
      );
    }

    let mut styles = 0;

    for group in tokens["type"]["groups"].as_array().unwrap() {
      for style in group["styles"].as_array().unwrap() {
        let name = style["name"].as_str().unwrap();

        let (_, actual) = typography::ALL
          .iter()
          .find(|(candidate, _)| *candidate == name)
          .unwrap_or_else(|| panic!("missing type token `{name}`"));

        let family = if group["family"] == "mono" {
          Family::SystemMono
        } else {
          Family::Sans
        };

        let features = if style["fontFeatures"] == "tnum" {
          "'tnum' 1"
        } else {
          ""
        };

        let expected = TextStyle::new(
          points(&style["fontSize"]),
          number(&style["fontWeight"]),
        )
        .lh(points(&style["lineHeight"]))
        .tracking(points(&style["letterSpacing"]))
        .family(family)
        .features(features);

        assert_eq!(*actual, expected, "{name}");

        styles += 1;
      }
    }

    assert_eq!(styles, typography::ALL.len());

    for (section, all) in [("spacing", space::ALL), ("radius", radius::ALL)] {
      let tokens = tokens[section]["tokens"].as_array().unwrap();

      assert_eq!(tokens.len(), all.len());

      for token in tokens {
        let name = token["name"].as_str().unwrap();

        let (_, value) = all
          .iter()
          .find(|(candidate, _)| *candidate == name)
          .unwrap_or_else(|| panic!("missing {section} token `{name}`"));

        assert_eq!(*value, points(&token["value"]), "{name}");
      }
    }

    for token in tokens["shadow"]["tokens"].as_array().unwrap() {
      let name = token["name"].as_str().unwrap();

      for (dark, key) in [(true, "dark"), (false, "light")] {
        let css = token["value"][key].as_str().unwrap();

        let expected = if css == "none" {
          Vec::new()
        } else {
          rune_kit::css::box_shadows(css, |color| color)
        };

        assert_eq!(shadows(name, dark), expected, "{name} ({key})");
      }
    }

    let motion = |name: &str| {
      tokens["motion"]["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .find(|token| token["name"] == name)
        .unwrap()["value"]
        .clone()
    };

    for (name, spring) in [
      ("motion.reflow", motion::REFLOW),
      ("motion.settle", motion::SETTLE),
      ("motion.snap", motion::SNAP),
    ] {
      let value = motion(name);
      assert_eq!(
        spring.duration,
        seconds::<f32>(&value["duration"]),
        "{name}"
      );
      assert_eq!(spring.bounce, number(&value["bounce"]));
    }

    assert_eq!(
      seconds::<f64>(&motion("motion.breathe")["period"]),
      motion::BREATHE_PERIOD,
    );

    assert_eq!(
      number(&motion("motion.breathe")["opacity"]),
      motion::BREATHE_LOW,
    );

    assert_eq!(number(&motion("motion.press")["scale"]), motion::PRESS);

    assert_eq!(
      points(&motion("motion.shimmer")["band"]),
      motion::SHIMMER_BAND
    );

    assert_eq!(
      motion("motion.shimmer")["speed"]
        .as_str()
        .unwrap()
        .trim_end_matches("px/s")
        .parse::<f32>()
        .unwrap(),
      motion::SHIMMER_SPEED,
    );

    assert_eq!(
      seconds::<f64>(&motion("motion.spin")["period"]),
      motion::SPIN_PERIOD,
    );

    assert_eq!(
      motion("motion.stream")["wordFade"]
        .as_str()
        .unwrap()
        .trim_end_matches("ms")
        .parse::<f32>()
        .unwrap()
        / 1000.0,
      motion::WORD_FADE,
    );
  }
}
