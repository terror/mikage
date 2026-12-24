use {super::*, tokio::io::AsyncReadExt};

pub(crate) struct Watched(pub(crate) Process);

impl Watched {
  const LINE: usize = 8000;

  async fn pump(
    mut pipe: Reader,
    report: &Mutex<impl FnMut(Vec<String>) + Send>,
  ) {
    let mut line = Vec::new();

    let mut chunk = [0; 4096];

    let mut previous = b'\n';

    loop {
      let count = pipe.read(&mut chunk).await.unwrap_or_default();

      let mut lines = Vec::new();

      for byte in &chunk[..count] {
        match (previous, byte) {
          (b'\r', b'\n') => {}
          (_, b'\r' | b'\n') => {
            lines.extend(Self::text(mem::take(&mut line)));
          }
          _ if line.len() < Self::LINE => line.push(*byte),
          _ => {}
        }

        previous = *byte;
      }

      if count == 0 && !line.is_empty() {
        lines.extend(Self::text(mem::take(&mut line)));
      }

      if !lines.is_empty() {
        report.lock().unwrap()(lines);
      }

      if count == 0 {
        break;
      }
    }
  }

  pub(crate) async fn run(
    self,
    cancelled: impl Future<Output = ()>,
    report: impl FnMut(Vec<String>) + Send,
  ) -> io::Result<Option<process::ExitStatus>> {
    let Self(mut process) = self;

    let (_, stdout) = process.pipes();

    let stderr = process.stderr();

    let report = Mutex::new(report);

    let status = {
      let finished = async {
        tokio::join!(
          Self::pump(stdout, &report),
          Self::pump(stderr, &report),
          process.wait(),
        )
        .2
      };

      tokio::select! {
        biased;
        () = cancelled => None,
        status = finished => Some(status),
      }
    };

    let Some(status) = status else {
      process.kill().await?;

      return Ok(None);
    };

    status.map(Some)
  }

  fn text(mut line: Vec<u8>) -> Option<String> {
    if line.len() == Self::LINE
      && let Err(error) = str::from_utf8(&line)
      && error.error_len().is_none()
    {
      line.truncate(error.valid_up_to());
    }

    String::from_utf8(line).ok()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tokio::process::Command};

  #[tokio::test]
  async fn run() {
    async fn case(
      script: &str,
      cancelled: impl Future<Output = ()>,
    ) -> (Option<i32>, Vec<String>) {
      let mut lines = Vec::new();

      let status = Watched(
        Process::spawn(Command::new("sh").args(["-c", script]), Stdio::piped())
          .unwrap(),
      )
      .run(cancelled, |reported| lines.extend(reported))
      .await
      .unwrap();

      lines.sort();

      (status.map(|status| status.code().unwrap()), lines)
    }

    assert_eq!(
      case(
        "printf 'foo\\rbar\\r\\n\\nbaz'; echo qux >&2; sleep 60 & exit 3",
        std::future::pending(),
      )
      .await,
      (
        Some(3),
        ["", "bar", "baz", "foo", "qux"].map(str::to_owned).into(),
      ),
    );

    assert_eq!(
      case(
        "printf foo; yes é | head -5000 | tr -d '\\n'",
        std::future::pending(),
      )
      .await,
      (Some(0), vec![format!("foo{}", "é".repeat(3998))]),
    );

    assert_eq!(case("sleep 60", async {}).await, (None, Vec::new()));
  }
}
