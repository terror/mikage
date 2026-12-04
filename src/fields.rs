use super::*;

pub(crate) struct Fields<'a>(pub(crate) &'a [u8]);

impl<'a> Fields<'a> {
  pub(crate) fn dash(&mut self) -> bool {
    let Some(rest) = self.0.strip_prefix(b"- ") else {
      return false;
    };

    self.0 = rest;

    true
  }

  fn identifier(&mut self, sigil: u8) -> Option<u32> {
    Fields(self.word()?.strip_prefix(&[sigil])?).integer()
  }

  pub(crate) fn integer<T: FromStr>(&mut self) -> Option<T> {
    let word = self.word()?;

    if !word.iter().all(u8::is_ascii_digit) {
      return None;
    }

    str::from_utf8(word).ok()?.parse().ok()
  }

  pub(crate) fn pane(&mut self) -> Option<PaneId> {
    self.identifier(b'%').map(PaneId)
  }

  pub(crate) fn session(&mut self) -> Option<SessionId> {
    self.identifier(b'$').map(SessionId)
  }

  pub(crate) fn string(&mut self) -> Option<String> {
    str::from_utf8(self.word()?).ok().map(Into::into)
  }

  pub(crate) fn text(self) -> Option<String> {
    str::from_utf8(self.0).ok().map(Into::into)
  }

  pub(crate) fn value(&mut self) -> Option<&'a [u8]> {
    while self.word()? != b":" {}

    Some(self.0)
  }

  pub(crate) fn window(&mut self) -> Option<WindowId> {
    self.identifier(b'@').map(WindowId)
  }

  pub(crate) fn word(&mut self) -> Option<&'a [u8]> {
    if self.0.is_empty() {
      return None;
    }

    let end = self
      .0
      .iter()
      .position(|&byte| byte == b' ')
      .unwrap_or(self.0.len());

    let word = &self.0[..end];

    self.0 = self.0.get(end + 1..).unwrap_or_default();

    Some(word)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[hegel::test(test_cases = 1000)]
  fn identifiers_round_trip(tc: TestCase) {
    let id = tc.draw(generators::integers::<u32>());

    assert_eq!(
      Fields(PaneId(id).to_string().as_bytes()).pane(),
      Some(PaneId(id)),
    );

    assert_eq!(
      Fields(SessionId(id).to_string().as_bytes()).session(),
      Some(SessionId(id)),
    );

    assert_eq!(
      Fields(WindowId(id).to_string().as_bytes()).window(),
      Some(WindowId(id)),
    );
  }

  #[hegel::test(test_cases = 1000)]
  fn malformed_identifiers_are_rejected(tc: TestCase) {
    assert_eq!(Fields(&malformed_identifier(&tc, b'%')).pane(), None);
    assert_eq!(Fields(&malformed_identifier(&tc, b'$')).session(), None);
    assert_eq!(Fields(&malformed_identifier(&tc, b'@')).window(), None);
  }
}
