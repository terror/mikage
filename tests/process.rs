use super::*;

pub(crate) struct Process {
  buffer: Vec<u8>,
  child: Child,
  deadline: Duration,
  stderr: Option<JoinHandle<String>>,
  stdout: Receiver<Vec<u8>>,
}

impl Process {
  #[track_caller]
  fn fill(&mut self) -> bool {
    match self.stdout.recv_timeout(self.deadline) {
      Ok(bytes) => {
        self.buffer.extend(bytes);
        true
      }
      Err(RecvTimeoutError::Disconnected) => false,
      Err(RecvTimeoutError::Timeout) => panic!(
        "timed out after reading {:?}",
        str::from_utf8(&self.buffer).unwrap(),
      ),
    }
  }

  #[track_caller]
  pub(crate) fn finish(self) -> String {
    let (stdout, stderr) = self.output();
    assert_eq!(stderr, "");
    stdout
  }

  pub(crate) fn interrupt(self) -> Self {
    assert!(
      Command::new("kill")
        .args(["-INT", &self.child.id().to_string()])
        .status()
        .unwrap()
        .success()
    );
    self
  }

  #[track_caller]
  pub(crate) fn line(mut self, prefix: &str) -> Self {
    loop {
      if let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n') {
        let line = self.buffer.drain(..=end).collect::<Vec<u8>>();

        if line.starts_with(prefix.as_bytes()) {
          return self;
        }
      } else {
        assert!(self.fill(), "exited before writing `{prefix}`");
      }
    }
  }

  pub(crate) fn new(mut command: Command, deadline: Duration) -> Self {
    let mut child = command
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .unwrap();

    let (sender, stdout) = mpsc::channel();

    let mut output = child.stdout.take().unwrap();

    std::thread::spawn(move || {
      let mut bytes = [0; 4096];

      while let Ok(read) = output.read(&mut bytes)
        && read > 0
        && sender.send(bytes[..read].to_vec()).is_ok()
      {}
    });

    let mut errors = child.stderr.take().unwrap();

    let stderr = std::thread::spawn(move || {
      let mut stderr = String::new();
      errors.read_to_string(&mut stderr).unwrap();
      stderr
    });

    Self {
      buffer: Vec::new(),
      child,
      deadline,
      stderr: Some(stderr),
      stdout,
    }
  }

  #[track_caller]
  pub(crate) fn output(mut self) -> (String, String) {
    while self.fill() {}

    let status = self.child.wait().unwrap();

    let stderr = self.stderr.take().unwrap().join().unwrap();

    assert_eq!(status.code(), Some(0), "{stderr}");

    (
      String::from_utf8(mem::take(&mut self.buffer)).unwrap(),
      stderr,
    )
  }

  #[track_caller]
  pub(crate) fn reads(mut self, expected: &str) -> Self {
    while self.buffer.len() < expected.len()
      && expected.as_bytes().starts_with(&self.buffer)
      && self.fill()
    {}

    let len = self.buffer.len().min(expected.len());

    let read = self.buffer.drain(..len).collect::<Vec<u8>>();

    assert_eq!(String::from_utf8(read).unwrap(), expected);

    self
  }

  #[track_caller]
  pub(crate) fn success(self) {
    assert_eq!(self.finish(), "");
  }

  pub(crate) fn write(mut self, input: &str) -> Self {
    self
      .child
      .stdin
      .as_mut()
      .unwrap()
      .write_all(input.as_bytes())
      .unwrap();
    self
  }
}

impl Drop for Process {
  fn drop(&mut self) {
    self.child.kill().ok();
    self.child.wait().ok();
  }
}
