use super::*;

pub(crate) struct Commit {
  pub(crate) email: String,
  pub(crate) sha: String,
  pub(crate) subject: String,
}

impl Commit {
  pub(crate) fn pull_request(&self) -> Option<(u64, &str)> {
    let (title, number) = self.subject.strip_suffix(')')?.rsplit_once(" (#")?;

    Some((number.parse().ok()?, title))
  }
}

impl FromStr for Commit {
  type Err = Error;

  fn from_str(line: &str) -> Result<Self> {
    let mut fields = line.splitn(3, '\x1f');

    let (Some(sha), Some(email), Some(subject)) =
      (fields.next(), fields.next(), fields.next())
    else {
      return error::Log { line }.fail();
    };

    Ok(Self {
      email: email.into(),
      sha: sha.into(),
      subject: subject.into(),
    })
  }
}
