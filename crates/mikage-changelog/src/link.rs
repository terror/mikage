use super::*;

pub(crate) enum Link {
  Commit(String),
  PullRequest(u64),
}

impl Display for Link {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Commit(sha) => write!(
        f,
        "[{}](https://github.com/{REPOSITORY}/commit/{sha})",
        &sha[..7],
      ),
      Self::PullRequest(number) => write!(
        f,
        "[#{number}](https://github.com/{REPOSITORY}/pull/{number})",
      ),
    }
  }
}
