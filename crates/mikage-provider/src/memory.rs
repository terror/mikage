use {
  super::*,
  std::{ffi::OsStr, os::unix::process::ExitStatusExt},
  tokio::{io::duplex, task::JoinSet},
};

impl Process {
  const BUFFER: usize = 1 << 16;

  pub fn fake<T: Future<Output = i32> + Send + 'static>(
    command: &mut Command,
    stderr: Stderr,
    name: &str,
    program: impl FnOnce(
      Vec<String>,
      Vec<(String, String)>,
      Reader,
      Writer,
      Writer,
    ) -> T,
  ) -> io::Result<Self> {
    let std = command.as_std();

    if std.get_program() != name {
      return Self::spawn(command, stderr);
    }

    let text = |text: &OsStr| text.to_str().unwrap().to_owned();

    let args = std.get_args().map(text).collect();

    let env = std
      .get_envs()
      .filter_map(|(key, value)| Some((text(key), text(value?))))
      .collect();

    Ok(Self::memory(stderr, |stdin, stdout, stderr| {
      program(args, env, stdin, stdout, stderr)
    }))
  }

  #[must_use]
  pub fn held(self, gate: Arc<tokio::sync::Mutex<()>>) -> Self {
    Self {
      running: Box::new(Held {
        gate,
        running: self.running,
      }),
      ..self
    }
  }

  pub fn memory<T: Future<Output = i32> + Send + 'static>(
    stderr: Stderr,
    program: impl FnOnce(Reader, Writer, Writer) -> T,
  ) -> Self {
    let (stdin, input) = duplex(Self::BUFFER);

    let (output, stdout) = duplex(Self::BUFFER);

    let (log, stderr) = match stderr {
      Stderr::File(file) => {
        (Box::new(tokio::fs::File::from_std(file)) as Writer, None)
      }
      Stderr::Null => (Box::new(tokio::io::sink()) as Writer, None),
      Stderr::Piped => {
        let (log, stderr) = duplex(Self::BUFFER);

        (Box::new(log) as Writer, Some(Box::new(stderr) as Reader))
      }
    };

    let mut running = JoinSet::new();

    running.spawn(program(Box::new(input), Box::new(output), log));

    Self {
      running: Box::new(running),
      stderr,
      stdin: Some(Box::new(stdin)),
      stdout: Some(Box::new(stdout)),
    }
  }
}

impl Running for JoinSet<i32> {
  fn kill(&mut self) -> BoxFuture<'_, io::Result<()>> {
    Box::pin(async {
      self.shutdown().await;
      Ok(())
    })
  }

  fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>> {
    Box::pin(async {
      let code = self.join_next().await.unwrap()?;

      Ok(ExitStatus::from_raw(code << 8))
    })
  }
}
