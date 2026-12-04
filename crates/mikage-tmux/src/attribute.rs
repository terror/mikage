#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Attribute {
  Background,
  Blink,
  Bold,
  Conceal,
  Dim,
  Foreground,
  Italic,
  Overline,
  Reverse,
  Strikethrough,
  Underline,
  UnderlineColor,
}
