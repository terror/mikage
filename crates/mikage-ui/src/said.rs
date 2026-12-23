use super::*;

pub(crate) struct Said<'a> {
  pub(crate) at: i64,
  pub(crate) author: Author,
  pub(crate) site: String,
  pub(crate) text: &'a str,
  pub(crate) thread: ThreadId,
}
