use super::*;

pub(crate) struct FrameReader<R> {
  buffer: Vec<u8>,
  reader: R,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
  fn decode<T: DeserializeOwned>(&mut self) -> Result<Option<T>> {
    let Some((prefix, rest)) = self.buffer.split_first_chunk::<4>() else {
      return Ok(None);
    };

    let length =
      usize::try_from(u32::from_be_bytes(*prefix)).unwrap_or(usize::MAX);

    ensure!(length <= FRAME_LIMIT, error::FrameLength { length });

    let Some(payload) = rest.get(..length) else {
      return Ok(None);
    };

    let message = postcard::from_bytes(payload).context(error::Decode)?;

    self.buffer.drain(..4 + length);

    Ok(Some(message))
  }

  pub(crate) fn new(reader: R) -> Self {
    Self {
      buffer: Vec::new(),
      reader,
    }
  }

  pub(crate) async fn receive<T: DeserializeOwned>(
    &mut self,
  ) -> Result<Option<T>> {
    loop {
      if let Some(message) = self.decode()? {
        return Ok(Some(message));
      }

      if self
        .reader
        .read_buf(&mut self.buffer)
        .await
        .context(error::Receive)?
        == 0
      {
        ensure!(self.buffer.is_empty(), error::Truncated);
        return Ok(None);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  async fn encode<T: Serialize>(message: &T) -> Result<Vec<u8>> {
    let mut frame = Vec::new();

    FrameWriter::new(&mut frame).send(message).await?;

    Ok(frame)
  }

  async fn receive(data: &[u8]) -> Result<Option<Vec<u8>>> {
    FrameReader::new(data).receive().await
  }

  #[tokio::test]
  async fn errors() {
    struct Foo;

    impl Serialize for Foo {
      fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(ser::Error::custom("foo"))
      }
    }

    assert_eq!(
      encode(&Foo).await.unwrap_err().to_string(),
      "failed to encode frame",
    );

    assert_eq!(
      receive(&[0, 0, 0, 1, 1]).await.unwrap_err().to_string(),
      "failed to decode frame",
    );
  }

  #[tokio::test]
  async fn frames_are_limited() {
    let frame = encode(&vec![0u8; FRAME_LIMIT - 4]).await.unwrap();

    assert_eq!(
      receive(&frame).await.unwrap(),
      Some(vec![0; FRAME_LIMIT - 4]),
    );

    assert_eq!(
      encode(&vec![0u8; FRAME_LIMIT - 3])
        .await
        .unwrap_err()
        .to_string(),
      "frame of 16777217 bytes exceeds the limit of 16777216 bytes",
    );
  }

  #[tokio::test]
  #[hegel::test]
  async fn frames_survive_fragmentation(tc: TestCase) {
    let messages = tc.draw(generators::vecs(generators::binary()).max_size(8));

    let size =
      tc.draw(generators::integers::<usize>().min_value(1).max_value(64));

    let (reader, writer) = duplex(size);

    let (received, ()) = tokio::join!(
      async {
        let mut reader = FrameReader::new(reader);

        let mut received = Vec::new();

        while let Some(message) =
          timeout(Duration::from_secs(1), reader.receive::<Vec<u8>>())
            .await
            .unwrap()
            .unwrap()
        {
          received.push(message);
        }

        received
      },
      async {
        let mut writer = FrameWriter::new(writer);

        for message in &messages {
          writer.send(message).await.unwrap();
        }
      },
    );

    assert_eq!(received, messages);
  }

  #[tokio::test]
  #[hegel::test]
  async fn messages_round_trip(tc: TestCase) {
    let client = tc.draw(generators::default::<ClientMessage>());
    let server = tc.draw(generators::default::<ServerMessage>());

    assert_eq!(
      FrameReader::new(encode(&client).await.unwrap().as_slice())
        .receive::<ClientMessage>()
        .await
        .unwrap(),
      Some(client),
    );

    assert_eq!(
      FrameReader::new(encode(&server).await.unwrap().as_slice())
        .receive::<ServerMessage>()
        .await
        .unwrap(),
      Some(server),
    );
  }

  #[tokio::test]
  #[hegel::test]
  async fn oversized_frames_are_rejected(tc: TestCase) {
    let length = tc.draw(
      generators::integers::<u32>()
        .min_value(u32::try_from(FRAME_LIMIT).unwrap() + 1),
    );

    let data = tc.draw(generators::binary());

    assert_eq!(
      receive(&[length.to_be_bytes().as_slice(), &data].concat())
        .await
        .unwrap_err()
        .to_string(),
      format!("frame of {length} bytes exceeds the limit of 16777216 bytes",),
    );
  }

  #[tokio::test]
  #[hegel::test]
  async fn truncated_frames_are_rejected(tc: TestCase) {
    let message = tc.draw(generators::binary());

    let frame = encode(&message).await.unwrap();

    let length = tc.draw(
      generators::integers::<usize>()
        .min_value(1)
        .max_value(frame.len() - 1),
    );

    assert_eq!(
      receive(&frame[..length]).await.unwrap_err().to_string(),
      "connection closed in the middle of a frame",
    );
  }
}
