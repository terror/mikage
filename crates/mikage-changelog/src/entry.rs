use super::*;

pub(crate) struct Entry {
  author: String,
  link: Link,
  title: String,
}

impl Entry {
  pub(crate) fn kind(&self) -> Kind {
    Kind::from(self.title.as_str())
  }

  pub(crate) fn new(author: String, link: Link, title: &str) -> Self {
    Self {
      author,
      link,
      title: title.into(),
    }
  }
}

impl Display for Entry {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(
      f,
      "- {} ({} by [{}](https://github.com/{}))",
      self.title, self.link, self.author, self.author,
    )
  }
}
