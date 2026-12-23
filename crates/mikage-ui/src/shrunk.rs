use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Shrunk {
  pub(crate) contents: Vec<u8>,
  pub(crate) name: String,
}

impl Shrunk {
  const EDGE: u32 = 2000;

  const QUALITIES: [u8; 4] = [92, 85, 78, 68];

  const SCALES: [u32; 3] = [100, 75, 55];

  const SOURCE: u64 = 50 << 20;

  fn matte(rgba: &[u8]) -> Vec<u8> {
    rgba
      .as_chunks::<4>()
      .0
      .iter()
      .flat_map(|&[red, green, blue, alpha]| {
        let alpha = u32::from(alpha);

        [red, green, blue].map(|channel| {
          let blended = u32::from(channel) * alpha + 255 * (255 - alpha);

          u8::try_from((blended + 127) / 255).unwrap_or(u8::MAX)
        })
      })
      .collect()
  }

  pub(crate) fn new(name: &str, bytes: &[u8], limit: u64) -> Option<Self> {
    let within =
      |length: usize| u64::try_from(length).is_ok_and(|length| length <= limit);

    let limits = ImageLimits::new();

    let (info, format) = probe_raster_with_format(bytes, limits).ok()?;

    let [width, height] = info.upright_size.unwrap_or(info.encoded_size);

    let longest = width.max(height);

    let fits = longest <= Self::EDGE
      || !matches!(format, RasterFormat::Jpeg | RasterFormat::Png);

    if fits && within(bytes.len()) {
      return None;
    }

    let renamed = if format == RasterFormat::Jpeg {
      name.into()
    } else {
      Utf8Path::new(name).with_extension("jpg").into_string()
    };

    for scale in Self::SCALES {
      let edge = ((longest.min(Self::EDGE) * scale + 50) / 100).max(1);

      let (width, height, rgba) =
        raster_rgba_contain(bytes, edge, edge, limits).ok()?;

      if format == RasterFormat::Png && scale == 100 && !fits {
        let contents = encode_png_rgba8(width, height, &rgba).ok()?;

        if within(contents.len()) {
          return Some(Self {
            contents,
            name: name.into(),
          });
        }
      }

      let rgb = Self::matte(&rgba);

      for quality in Self::QUALITIES {
        let contents = encode_jpeg_rgb8(width, height, &rgb, quality).ok()?;

        if within(contents.len()) {
          return Some(Self {
            contents,
            name: renamed,
          });
        }
      }
    }

    None
  }

  pub(crate) fn read(attachment: &Attachment, limit: u64) -> Option<Self> {
    let path = attachment.path();

    attachment.image()?;

    if path.metadata().ok()?.len() > Self::SOURCE {
      return None;
    }

    Self::new(attachment.name(), &std::fs::read(path).ok()?, limit)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(
      name: &str,
      bytes: &[u8],
      limit: u64,
      expected: Option<(&str, RasterFormat, [u32; 2])>,
    ) {
      assert_eq!(
        Shrunk::new(name, bytes, limit).map(|shrunk| {
          let (info, format) =
            probe_raster_with_format(&shrunk.contents, ImageLimits::new())
              .unwrap();

          assert!(shrunk.contents.len() as u64 <= limit);

          (shrunk.name, format, info.encoded_size)
        }),
        expected.map(|(name, format, size)| (name.into(), format, size)),
      );
    }

    let rgba = |width: u32, height: u32| {
      (0..width * height)
        .flat_map(|pixel| {
          let hash = pixel.wrapping_mul(0x85EB_CA6B);

          let [a, b, c, _] =
            (hash ^ hash >> 13).wrapping_mul(0xC2B2_AE35).to_be_bytes();

          [a, b, c, 255]
        })
        .collect::<Vec<u8>>()
    };

    let png = |width, height| {
      encode_png_rgba8(width, height, &rgba(width, height)).unwrap()
    };

    let jpeg = |width, height| {
      encode_jpeg_rgb8(width, height, &Shrunk::matte(&rgba(width, height)), 92)
        .unwrap()
    };

    let small = png(40, 20);

    let wide = png(2500, 10);

    let limit = Attachment::IMAGE;

    case("foo.png", &small, limit, None);
    case("foo.png", b"bar", limit, None);

    case(
      "foo.png",
      &wide,
      limit,
      Some(("foo.png", RasterFormat::Png, [2000, 8])),
    );

    case(
      "foo.jpeg",
      &jpeg(10, 2500),
      limit,
      Some(("foo.jpeg", RasterFormat::Jpeg, [8, 2000])),
    );

    case(
      "foo.bar.png",
      &small,
      2600,
      Some(("foo.bar.jpg", RasterFormat::Jpeg, [40, 20])),
    );

    case(
      "foo.png",
      &small,
      1500,
      Some(("foo.jpg", RasterFormat::Jpeg, [30, 15])),
    );

    case("foo.png", &small, 100, None);
  }
}
