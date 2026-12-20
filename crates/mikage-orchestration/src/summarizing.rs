#[derive(Debug, Default)]
pub(crate) struct Summarizing {
  pending: bool,
  requests: usize,
}

impl Summarizing {
  const REQUESTS: usize = 6;

  pub(crate) fn dequeue(&mut self) {
    self.pending = false;
  }

  pub(crate) fn enqueue(&mut self) -> bool {
    if self.pending || self.requests >= Self::REQUESTS {
      return false;
    }

    self.pending = true;

    true
  }

  pub(crate) fn request(&mut self) -> bool {
    if self.requests >= Self::REQUESTS {
      return false;
    }

    self.requests += 1;

    true
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn enqueue() {
    let mut summarizing = Summarizing::default();

    assert!(summarizing.enqueue());

    assert!(!summarizing.enqueue());

    summarizing.dequeue();

    assert!(summarizing.enqueue());
  }

  #[test]
  fn request() {
    let mut summarizing = Summarizing::default();

    for _ in 0..Summarizing::REQUESTS {
      assert!(summarizing.request());
    }

    assert!(!summarizing.request());

    summarizing.dequeue();

    assert!(!summarizing.enqueue());
  }
}
