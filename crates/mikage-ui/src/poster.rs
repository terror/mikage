use super::*;

#[derive(Clone)]
pub(crate) struct Poster {
  pub(crate) duration: Arc<OnceLock<f64>>,
  pub(crate) image: Image,
}

impl Poster {
  fn frame(
    path: &Utf8Path,
    duration: &OnceLock<f64>,
  ) -> Result<Arc<[u8]>, ImageError> {
    if let Ok(MediaInfo {
      duration: Some(seconds),
      ..
    }) = probe_media(path.as_std_path())
    {
      duration.set(seconds).ok();
    }

    let frames = ThumbnailRequest::new(path.as_std_path())
      .at(0.0)
      .max_size(Self::side())
      .start();

    frames.wait();

    let frame = frames
      .frame(0)
      .ok_or_else(|| ImageError("no frame was requested".into()))?;

    if let Some(error) = frame.error() {
      return Err(ImageError(error.into()));
    }

    let (width, height, rgba) = frame
      .pixels()
      .to_rgba()
      .ok_or_else(|| ImageError("the frame holds no pixels".into()))?;

    encode_png_rgba8(width, height, &rgba).map(Arc::from)
  }

  pub(crate) fn new(
    cache: &ImageCache,
    index: usize,
    attachment: &Attachment,
  ) -> Self {
    let duration = Arc::new(OnceLock::new());

    let mut key = ImageId::default();

    key[..8]
      .copy_from_slice(&u64::try_from(index).unwrap_or(u64::MAX).to_le_bytes());

    let path = attachment.path().to_owned();

    let image =
      cache.fetch_keyed_scaled(key, transcript::COLUMN, Thumbnails::SCALE, {
        let duration = duration.clone();
        move |_| Self::frame(&path, &duration)
      });

    Self { duration, image }
  }

  #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
  fn side() -> u32 {
    (transcript::COLUMN * Thumbnails::SCALE) as u32
  }
}
