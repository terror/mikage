use super::*;

#[derive(Default)]
pub(crate) struct Thumbnails {
  cache: Option<ImageCache>,
  images: RefCell<BTreeMap<Attachment, Image>>,
}

impl Thumbnails {
  const BOX: [f32; 2] = [320.0, 320.0];

  const SCALE: f32 = 2.0;

  pub(crate) fn get(&self, attachment: &Attachment) -> Option<Image> {
    let cache = self.cache.as_ref()?;

    attachment.image()?;

    let image = self
      .images
      .borrow_mut()
      .entry(attachment.clone())
      .or_insert_with(|| {
        cache.file_resized(
          attachment.path(),
          Self::BOX,
          Self::SCALE,
          SurfaceFit::Fit,
        )
      })
      .clone();

    image.error().is_none().then_some(image)
  }

  pub(crate) fn new(waker: Waker) -> Self {
    Self {
      cache: Some(ImageCache::new(waker)),
      images: RefCell::default(),
    }
  }
}
