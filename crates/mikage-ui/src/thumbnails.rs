use super::*;

#[derive(Default)]
pub(crate) struct Thumbnails {
  cache: Option<ImageCache>,
  full: RefCell<Option<(Attachment, Image)>>,
  images: RefCell<BTreeMap<Attachment, Image>>,
}

impl Thumbnails {
  const BOX: [f32; 2] = [320.0, 320.0];

  const SCALE: f32 = 2.0;

  pub(crate) fn full(&self, attachment: &Attachment) -> Option<Image> {
    let cache = self.cache.as_ref()?;

    let mut full = self.full.borrow_mut();

    if let Some((current, image)) = &*full
      && current == attachment
    {
      return Some(image.clone());
    }

    let image = cache.file(attachment.path(), Self::BOX[0], Self::SCALE);

    *full = Some((attachment.clone(), image.clone()));

    Some(image)
  }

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
      full: RefCell::default(),
      images: RefCell::default(),
    }
  }

  pub(crate) fn release(&self) {
    self.full.take();
  }
}
