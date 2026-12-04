use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Hello {
  instance: u64,
  magic: [u8; 6],
  version: u32,
}

impl Hello {
  const MAGIC: [u8; 6] = *b"mikage";
  const VERSION: u32 = 1;

  pub async fn accept<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    reader: &mut FrameReader<R>,
    writer: &mut FrameWriter<W>,
    instance: u64,
  ) -> Result {
    let hello = Self::receive(reader).await?;

    writer.send(&Self::new(instance)).await?;

    hello.check()
  }

  fn check(self) -> Result {
    ensure!(
      self.version == Self::VERSION,
      error::Version {
        ours: Self::VERSION,
        theirs: self.version,
      },
    );

    Ok(())
  }

  pub async fn connect<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    reader: &mut FrameReader<R>,
    writer: &mut FrameWriter<W>,
  ) -> Result<u64> {
    writer.send(&Self::new(0)).await?;

    let hello = Self::receive(reader).await?;

    hello.check()?;

    Ok(hello.instance)
  }

  fn new(instance: u64) -> Self {
    Self {
      instance,
      magic: Self::MAGIC,
      version: Self::VERSION,
    }
  }

  async fn receive<R: AsyncRead + Unpin>(
    reader: &mut FrameReader<R>,
  ) -> Result<Self> {
    let hello = reader.receive::<Self>().await?.context(error::Closed)?;

    ensure!(hello.magic == Self::MAGIC, error::Handshake);

    Ok(hello)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  async fn accept(hello: Option<Hello>) -> (Result, Option<Hello>) {
    let (client, server) = duplex(64);

    within(async {
      tokio::join!(
        async {
          let (reader, writer) = split(server);

          Hello::accept(
            &mut FrameReader::new(reader),
            &mut FrameWriter::new(writer),
            2,
          )
          .await
        },
        async {
          let (reader, mut writer) = split(client);

          if let Some(hello) = hello {
            FrameWriter::new(&mut writer).send(&hello).await.unwrap();
          } else {
            writer.shutdown().await.unwrap();
          }

          FrameReader::new(reader).receive().await.unwrap()
        },
      )
    })
    .await
  }

  async fn connect(hello: Option<Hello>) -> (Result<u64>, Option<Hello>) {
    let (client, server) = duplex(64);

    within(async {
      tokio::join!(
        async {
          let (reader, writer) = split(client);

          Hello::connect(
            &mut FrameReader::new(reader),
            &mut FrameWriter::new(writer),
          )
          .await
        },
        async {
          let (reader, writer) = split(server);

          let received = FrameReader::new(reader).receive().await.unwrap();

          if let Some(hello) = hello {
            FrameWriter::new(writer).send(&hello).await.unwrap();
          }

          received
        },
      )
    })
    .await
  }

  #[tokio::test]
  async fn accepting() {
    async fn case(
      hello: Option<Hello>,
      expected: Result<(), &str>,
      reply: Option<Hello>,
    ) {
      let (result, received) = accept(hello).await;

      assert_eq!(
        result.map_err(|error| error.to_string()),
        expected.map_err(str::to_owned),
      );

      assert_eq!(received, reply);
    }

    case(Some(Hello::new(1)), Ok(()), Some(Hello::new(2))).await;

    case(None, Err("connection closed"), None).await;

    case(
      Some(Hello {
        magic: *b"foobar",
        ..Hello::new(1)
      }),
      Err("peer does not speak the mikage protocol"),
      None,
    )
    .await;

    case(
      Some(Hello {
        version: Hello::VERSION + 1,
        ..Hello::new(1)
      }),
      Err("protocol version mismatch: ours is 1 but theirs is 2"),
      Some(Hello::new(2)),
    )
    .await;
  }

  #[tokio::test]
  async fn connecting() {
    async fn case(hello: Option<Hello>, expected: Result<u64, &str>) {
      let (result, received) = connect(hello).await;

      assert_eq!(
        result.map_err(|error| error.to_string()),
        expected.map_err(str::to_owned),
      );

      assert_eq!(received, Some(Hello::new(0)));
    }

    case(Some(Hello::new(2)), Ok(2)).await;

    case(None, Err("connection closed")).await;

    case(
      Some(Hello {
        magic: *b"foobar",
        ..Hello::new(2)
      }),
      Err("peer does not speak the mikage protocol"),
    )
    .await;

    case(
      Some(Hello {
        version: Hello::VERSION + 1,
        ..Hello::new(2)
      }),
      Err("protocol version mismatch: ours is 1 but theirs is 2"),
    )
    .await;
  }
}
