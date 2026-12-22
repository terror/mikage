use super::*;

pub(crate) struct Stream {
  buffer: Vec<u8>,
  deadline: Duration,
  receiver: Receiver<Vec<u8>>,
}

impl Stream {
  #[track_caller]
  fn fill(&mut self) -> bool {
    match self.receiver.recv_timeout(self.deadline) {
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
  pub(crate) fn line(&mut self, prefix: &str) {
    loop {
      if let Some(end) = self.buffer.iter().position(|byte| *byte == b'\n') {
        let line = self.buffer.drain(..=end).collect::<Vec<u8>>();

        if line.starts_with(prefix.as_bytes()) {
          return;
        }
      } else {
        assert!(self.fill(), "ended before a line starting with `{prefix}`");
      }
    }
  }

  pub(crate) fn new(
    mut source: impl Read + Send + 'static,
    deadline: Duration,
  ) -> Self {
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
      let mut bytes = [0; 4096];

      while let Ok(read) = source.read(&mut bytes)
        && read > 0
        && io::stderr().write_all(&bytes[..read]).is_ok()
        && sender.send(bytes[..read].to_vec()).is_ok()
      {}
    });

    Self {
      buffer: Vec::new(),
      deadline,
      receiver,
    }
  }

  #[track_caller]
  pub(crate) fn reads(&mut self, expected: &str) {
    while self.buffer.len() < expected.len()
      && expected.as_bytes().starts_with(&self.buffer)
      && self.fill()
    {}

    let len = self.buffer.len().min(expected.len());

    let read = self.buffer.drain(..len).collect::<Vec<u8>>();

    assert_eq!(String::from_utf8(read).unwrap(), expected);
  }

  #[track_caller]
  pub(crate) fn rest(&mut self) -> String {
    while self.fill() {}

    String::from_utf8(mem::take(&mut self.buffer)).unwrap()
  }
}
