use {
  super::*,
  tokio::io::{AsyncBufReadExt, BufReader},
};

pub struct Lines<R> {
  limit: u64,
  reader: BufReader<R>,
}

impl<R: AsyncRead + Unpin> Lines<R> {
  const LIMIT: u64 = 2 * Attachment::IMAGES;

  pub fn new(reader: R) -> Self {
    Self {
      limit: Self::LIMIT,
      reader: BufReader::new(reader),
    }
  }

  pub async fn next(&mut self) -> Option<Vec<u8>> {
    let mut line = Vec::new();

    let count = (&mut self.reader)
      .take(self.limit)
      .read_until(b'\n', &mut line)
      .await
      .ok()?;

    if u64::try_from(count).unwrap() == self.limit && !line.ends_with(b"\n") {
      eprintln!("error: agent sent a line over {} bytes", self.limit);
      return None;
    }

    (count > 0).then_some(line)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn next() {
    async fn case(input: &str, expected: &[&str]) {
      let mut lines = Lines {
        limit: 4,
        reader: BufReader::new(input.as_bytes()),
      };

      for expected in expected {
        assert_eq!(lines.next().await.unwrap(), expected.as_bytes());
      }

      assert_eq!(lines.next().await, None);
    }

    case("foo\nbar", &["foo\n", "bar"]).await;
    case("foo\nquux\n", &["foo\n"]).await;
  }
}
