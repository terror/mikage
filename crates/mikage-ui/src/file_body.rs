#[derive(Debug, PartialEq)]
pub(crate) enum FileBody {
  Binary,
  Failed(String),
  Loading,
  Text { truncated: bool },
}
