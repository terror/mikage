use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mention {
  pub(crate) at: i64,
  pub(crate) author: Author,
  pub(crate) site: String,
  pub(crate) snippet: Snippet,
  pub(crate) thread: ThreadId,
}
