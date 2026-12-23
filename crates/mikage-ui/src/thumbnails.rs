use super::*;

#[derive(Default)]
pub(crate) struct Thumbnails {
  cache: Option<Rc<ImageCache>>,
  full: RefCell<Option<(Attachment, Image)>>,
  images: RefCell<BTreeMap<Attachment, Image>>,
  inline: Rc<RefCell<BTreeMap<Attachment, Image>>>,
  posters: Rc<RefCell<BTreeMap<Attachment, Poster>>>,
  seen: RefCell<usize>,
}

impl Thumbnails {
  const BOX: [f32; 2] = [320.0, 320.0];

  pub(crate) const SCALE: f32 = 2.0;

  pub(crate) fn duration(&self, attachment: &Attachment) -> Option<f64> {
    self
      .posters
      .borrow()
      .get(attachment)
      .and_then(|poster| poster.duration.get().copied())
  }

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

    let image = if attachment.video() {
      Self::poster(cache, &self.posters, attachment)
    } else {
      attachment.image()?;

      self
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
        .clone()
    };

    image.error().is_none().then_some(image)
  }

  pub(crate) fn inline(
    &self,
    root: Option<Utf8PathBuf>,
  ) -> impl Fn(&str) -> Option<Image> + 'static {
    let cache = self.cache.clone();

    let inline = self.inline.clone();

    let posters = self.posters.clone();

    move |source| {
      let cache = cache.as_ref()?;

      let picture = Self::picture(root.as_deref(), source)?;

      if picture.video() {
        return Some(Self::poster(cache, &posters, &picture));
      }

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

  pub(crate) fn landed(&self) -> bool {
    let [settled, _] = self.tally();

    self.seen.replace(settled) != settled
  }

  pub(crate) fn new(waker: Waker) -> Self {
    Self {
      cache: Some(Rc::new(ImageCache::new(waker))),
      full: RefCell::default(),
      images: RefCell::default(),
      inline: Rc::default(),
      posters: Rc::default(),
      seen: RefCell::default(),
    }
  }

  pub(crate) fn picture(
    root: Option<&Utf8Path>,
    source: &str,
  ) -> Option<Attachment> {
    let path = Utf8Path::new(Location::parse(source)?.path);

    let path = if path.is_absolute() {
      path.to_owned()
    } else {
      root?.join(path)
    };

    path
      .as_str()
      .parse::<Attachment>()
      .ok()
      .filter(|picture| picture.image().is_some() || picture.video())
  }

  fn poster(
    cache: &ImageCache,
    posters: &RefCell<BTreeMap<Attachment, Poster>>,
    attachment: &Attachment,
  ) -> Image {
    let mut posters = posters.borrow_mut();

    let index = posters.len();

    posters
      .entry(attachment.clone())
      .or_insert_with_key(|attachment| Poster::new(cache, index, attachment))
      .image
      .clone()
  }

  pub(crate) fn release(&self) {
    self.full.take();
  }

  pub(crate) fn settled(&self) -> bool {
    let [settled, total] = self.tally();

    settled == total && *self.seen.borrow() == settled
  }

  fn tally(&self) -> [usize; 2] {
    let posters = self.posters.borrow();

    self
      .full
      .borrow()
      .iter()
      .map(|(_, image)| image)
      .chain(self.images.borrow().values())
      .chain(self.inline.borrow().values())
      .chain(posters.values().map(|poster| &poster.image))
      .fold([0, 0], |[settled, total], image| {
        let landed = image.is_ready() || image.error().is_some();

        [settled + usize::from(landed), total + 1]
      })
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
    case(Some("/foo"), "bar.mp4", Some("/foo/bar.mp4"));
    case(None, "bar.png", None);
    case(Some("/foo"), "bar.txt", None);
    case(Some("/foo"), "https://foo/bar.png", None);
  }
}
