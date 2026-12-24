use super::*;

pub struct Process {
  pub(crate) running: Box<dyn Running>,
  pub(crate) stderr: Option<Reader>,
  pub(crate) stdin: Option<Writer>,
  pub(crate) stdout: Option<Reader>,
}

impl Process {
  pub async fn kill(&mut self) -> io::Result<()> {
    self.running.kill().await
  }

  pub async fn output(self, input: &[u8]) -> io::Result<Output> {
    let Self {
      mut running,
      stderr,
      stdin,
      stdout,
    } = self;

    let mut stdin = stdin.unwrap();

    let (_, status, stdout, stderr) = tokio::join!(
      async move { stdin.write_all(input).await },
      running.wait(),
      Self::read(stdout),
      Self::read(stderr),
    );

    Ok(Output {
      status: status?,
      stdout: stdout?,
      stderr: stderr?,
    })
  }

  pub fn pipes(&mut self) -> (Writer, Reader) {
    (self.stdin.take().unwrap(), self.stdout.take().unwrap())
  }

  async fn read(pipe: Option<Reader>) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();

    if let Some(mut pipe) = pipe {
      pipe.read_to_end(&mut bytes).await?;
    }

    Ok(bytes)
  }

  pub fn spawn(
    command: &mut Command,
    stderr: impl Into<Stdio>,
  ) -> io::Result<Self> {
    let mut process = ChildProcess::spawn(command, stderr)?;

    let child = &mut process.child;

    Ok(Self {
      stderr: child.stderr.take().map(|pipe| Box::new(pipe) as Reader),
      stdin: child.stdin.take().map(|pipe| Box::new(pipe) as Writer),
      stdout: child.stdout.take().map(|pipe| Box::new(pipe) as Reader),
      running: Box::new(process),
    })
  }

  pub fn stderr(&mut self) -> Reader {
    self.stderr.take().unwrap()
  }

  #[must_use]
  pub fn supervise(mut self) -> (Supervisor, Writer, Reader) {
    let (stdin, stdout) = self.pipes();

    let (stalled, stall) = oneshot::channel();

    (
      Supervisor::new(self.running, stall),
      Box::new(Stdin::new(stdin, stalled)),
      stdout,
    )
  }

  pub async fn wait(&mut self) -> io::Result<ExitStatus> {
    self.running.wait().await
  }
}
