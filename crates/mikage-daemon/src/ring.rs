use super::*;

pub(crate) struct Ring {
  capacity: usize,
  data: VecDeque<u8>,
  end: u64,
}

impl Ring {
  pub(crate) fn end(&self) -> u64 {
    self.end
  }

  pub(crate) fn extend(&mut self, data: &[u8]) {
    self.data.extend(data);
    self.end += data.len() as u64;

    self
      .data
      .drain(..self.data.len().saturating_sub(self.capacity));
  }

  pub(crate) fn new(capacity: usize) -> Self {
    Self {
      capacity,
      data: VecDeque::new(),
      end: 0,
    }
  }

  pub(crate) fn read(&self, offset: u64, limit: usize) -> Option<Vec<u8>> {
    let start = self.end - self.data.len() as u64;

    let skip = usize::try_from(offset.checked_sub(start)?).ok()?;

    (skip <= self.data.len())
      .then(|| self.data.iter().skip(skip).take(limit).copied().collect())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[hegel::test]
  fn reads_match_the_stream(tc: TestCase) {
    let capacity = tc.draw(generators::integers::<usize>().max_value(16));

    let chunks = tc.draw(generators::vecs(generators::binary().max_size(8)));

    let offset = tc.draw(generators::integers::<usize>().max_value(64));
    let limit = tc.draw(generators::integers::<usize>().max_value(64));

    let mut ring = Ring::new(capacity);

    for chunk in &chunks {
      ring.extend(chunk);
    }

    let stream = chunks.concat();

    assert_eq!(ring.end(), stream.len() as u64);

    let expected = (stream.len().saturating_sub(capacity)..=stream.len())
      .contains(&offset)
      .then(|| stream[offset..stream.len().min(offset + limit)].to_vec());

    assert_eq!(ring.read(offset as u64, limit), expected);
  }
}
