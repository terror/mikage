use super::*;

#[derive(Default)]
pub(crate) struct Thumbnails {
  cache: Option<Rc<ImageCache>>,
  full: RefCell<Option<(Attachment, Image)>>,
  images: RefCell<BTreeMap<Attachment, Image>>,
  inline: Rc<RefCell<BTreeMap<Attachment, Image>>>,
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

  pub(crate) fn inline(
    &self,
    root: Option<Utf8PathBuf>,
  ) -> impl Fn(&str) -> Option<Image> + 'static {
    let cache = self.cache.clone();

    let inline = self.inline.clone();

    move |source| {
      let cache = cache.as_ref()?;

      let picture = Self::picture(root.as_deref(), source)?;

      Some(
        inline
          .borrow_mut()
          .entry(picture)
          .or_insert_with_key(|picture| {
            cache.file(picture.path(), transcript::COLUMN, Self::SCALE)
          })
          .clone(),
      )
    }
  }

  pub(crate) fn new(waker: Waker) -> Self {
    Self {
      cache: Some(Rc::new(ImageCache::new(waker))),
      full: RefCell::default(),
      images: RefCell::default(),
      inline: Rc::default(),
    }
  }

  pub(crate) fn picture(
    root: Option<&Utf8Path>,
    source: &str,
  ) -> Option<Attachment> {
    let path = Utf8Path::new(transcript::local(source)?);

    let path = if path.is_absolute() {
      path.to_owned()
    } else {
      root?.join(path)
    };

    path
      .as_str()
      .parse::<Attachment>()
      .ok()
      .filter(|picture| picture.image().is_some())
  }

  pub(crate) fn release(&self) {
    self.full.take();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn picture() {
    #[track_caller]
    fn case(root: Option<&str>, source: &str, expected: Option<&str>) {
      assert_eq!(
        Thumbnails::picture(root.map(Utf8Path::new), source),
        expected.map(|path| path.parse::<Attachment>().unwrap()),
      );
    }

    case(None, "/foo/bar.png", Some("/foo/bar.png"));
    case(None, "file:///foo/bar.png", Some("/foo/bar.png"));
    case(Some("/foo"), "bar.png", Some("/foo/bar.png"));
    case(None, "bar.png", None);
    case(Some("/foo"), "bar.txt", None);
    case(Some("/foo"), "https://foo/bar.png", None);
  }
}
