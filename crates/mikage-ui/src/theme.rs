use super::*;

pub(crate) mod ansi;
pub(crate) mod color;
pub(crate) mod drop_shadow;
pub(crate) mod elevate;
pub(crate) mod kit;
pub(crate) mod motion;
pub(crate) mod palette;
pub(crate) mod radius;
pub(crate) mod shadow;
pub(crate) mod space;
pub(crate) mod swatch;
pub(crate) mod syntax;
pub(crate) mod typography;

#[derive(Clone, Copy)]
pub(crate) struct Theme {
  pub(crate) dark: bool,
  pub(crate) kit: &'static Kit,
  pub(crate) palette: &'static Palette,
  pub(crate) reduced_motion: bool,
}

impl Theme {
  pub(crate) fn from_cx<S>(cx: &Cx<S>, appearance: Appearance) -> Self {
    Self::new(appearance.dark(cx.system_dark()), cx.is_reduced_motion())
  }

  pub(crate) fn new(dark: bool, reduced_motion: bool) -> Self {
    Self {
      dark,
      kit: kit::get(dark),
      palette: Palette::get(dark),
      reduced_motion,
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    serde_json::Value,
    std::{fmt::Debug, str::FromStr},
  };

  const TOKENS: &str = include_str!("../../../docs/design/tokens.json");

  fn composite(fg: u32, bg: u32) -> u32 {
    let [r, g, b, a] = fg.to_be_bytes();
    let [br, bgreen, bb, _] = bg.to_be_bytes();
    let a = u32::from(a);
    let mix = |f: u8, b: u8| {
      u8::try_from((u32::from(f) * a + u32::from(b) * (255 - a) + 127) / 255)
        .unwrap()
    };
    u32::from_be_bytes([mix(r, br), mix(g, bgreen), mix(b, bb), 255])
  }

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
    let line = |swatch: Swatch| swatch.resolve(dark);
    let shadows = match name {
      "shadow.float" => shadow::float(dark).to_vec(),
      "shadow.none" => Vec::new(),
      "shadow.overlay" => shadow::overlay(dark).to_vec(),
      "shadow.pop" => shadow::pop(dark).to_vec(),
      "shadow.press" => shadow::press(dark).to_vec(),
      "shadow.ring" => vec![shadow::ring(line(color::LINE_STRONG))],
      "shadow.well" => vec![shadow::well(line(color::LINE))],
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

    let swatch = |name: &str| {
      color::ALL
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .unwrap()
        .1
    };

    for dark in [true, false] {
      let resolve = |name: &str| {
        let swatch = swatch(name);
        if dark { swatch.dark } else { swatch.light }
      };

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
            "{text} on {ground} is {ratio:.2}:1 (dark: {dark})",
          );
        }
      }

      assert!(contrast_ratio(resolve("on-primary"), resolve("primary")) >= 4.5);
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
