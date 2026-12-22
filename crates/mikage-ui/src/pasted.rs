use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Pasted<'a> {
  Files(&'a [PathBuf]),
  Image(&'a ClipboardImage),
  Inline,
  LargeText(PastedText<'a>),
}

impl<'a> Pasted<'a> {
  pub(crate) const IMAGE: &'static str = "pasted-image.png";

  fn illustrated(html: &str) -> bool {
    let (tags, text) = html
      .split('<')
      .map(|part| part.split_once('>').unwrap_or(("", part)))
      .unzip::<&str, &str, Vec<&str>, String>();

    text.trim().is_empty()
      && tags
        .iter()
        .any(|tag| tag.split_whitespace().next() == Some("img"))
  }

  fn named(text: &str, files: &[PathBuf]) -> bool {
    text.lines().filter(|line| !line.is_empty()).all(|line| {
      files
        .iter()
        .any(|file| file.file_name() == Some(OsStr::new(line)))
    })
  }

  pub(crate) fn new(content: &'a ClipboardContent) -> Self {
    let files = content.files();

    let text = content.text();

    if !files.is_empty() && Self::named(text, files) {
      return Self::Files(files);
    }

    if let Some(image) = content.image()
      && (text.trim().is_empty()
        || content.html().is_some_and(Self::illustrated))
    {
      return Self::Image(image);
    }

    let text = PastedText(text);

    if text.is_large() {
      Self::LargeText(text)
    } else {
      Self::Inline
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(content: &ClipboardContent, expected: &Pasted) {
      assert_eq!(&Pasted::new(content), expected);
    }

    let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

    let files = ["/foo.png", "/foo/bar.rs"].map(PathBuf::from);

    let content =
      |text: &str| ClipboardContent::new(text).with_image(image.clone());

    let copied = |text: &str| content(text).with_files(files.clone());

    case(&content(""), &Pasted::Image(&image));
    case(&content("foo"), &Pasted::Inline);

    case(
      &content("foo").with_html("<p>foo</p><img src=\"bar\">"),
      &Pasted::Inline,
    );

    case(&content("foo").with_html("<p>\n</p>"), &Pasted::Inline);

    case(
      &content("foo").with_html("<p>\n<img src=\"bar\"></p>"),
      &Pasted::Image(&image),
    );

    case(&copied(""), &Pasted::Files(&files));
    case(&copied("bar.rs\nfoo.png\n"), &Pasted::Files(&files));
    case(&copied("foo.png baz"), &Pasted::Inline);
  }
}
