use {
  super::*,
  portable_pty::{CommandBuilder, PtySize},
  std::{io::Read, thread},
};

type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub(crate) struct Pty {
  child: Box<dyn portable_pty::Child + Send + Sync>,
  exited: bool,
  master: Box<dyn portable_pty::MasterPty + Send>,
  receiver: mpsc::Receiver<Vec<u8>>,
  writer: Box<dyn io::Write + Send>,
}

impl Pty {
  const BUFFER: usize = 16 * 1024;

  pub(crate) fn busy(&self) -> bool {
    self
      .master
      .process_group_leader()
      .zip(self.child.process_id())
      .is_some_and(|(leader, child)| u32::try_from(leader).ok() != Some(child))
  }

  pub(crate) fn exited(&self) -> bool {
    self.exited
  }

  pub(crate) fn read(&mut self) -> Vec<u8> {
    let mut output = Vec::new();

    loop {
      match self.receiver.try_recv() {
        Ok(chunk) => output.extend(chunk),
        Err(mpsc::TryRecvError::Disconnected) => {
          self.exited = true;
          break;
        }
        Err(mpsc::TryRecvError::Empty) => break,
      }
    }

    output
  }

  pub(crate) fn resize(&self, rows: u16, cols: u16) {
    self.master.resize(Self::size(rows, cols)).ok();
  }

  fn size(rows: u16, cols: u16) -> PtySize {
    PtySize {
      cols,
      pixel_height: 0,
      pixel_width: 0,
      rows,
    }
  }

  pub(crate) fn spawn(
    cwd: &Utf8Path,
    rows: u16,
    cols: u16,
    waker: Option<Waker>,
  ) -> Result<Self> {
    let pair = portable_pty::native_pty_system()
      .openpty(Self::size(rows, cols))
      .map_err(BoxError::from)
      .context(error::PtyOpen)?;

    let mut command = CommandBuilder::new_default_prog();

    command.cwd(cwd);

    command.env("TERM", "xterm-256color");

    command.env("COLORTERM", "truecolor");

    let child = pair
      .slave
      .spawn_command(command)
      .map_err(BoxError::from)
      .context(error::PtySpawn { cwd })?;

    drop(pair.slave);

    let mut reader = pair
      .master
      .try_clone_reader()
      .map_err(BoxError::from)
      .context(error::PtyOpen)?;

    let writer = pair
      .master
      .take_writer()
      .map_err(BoxError::from)
      .context(error::PtyOpen)?;

    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
      let mut buffer = vec![0; Self::BUFFER];

      while let Ok(read) = reader.read(&mut buffer) {
        if read == 0 || sender.send(buffer[..read].to_vec()).is_err() {
          break;
        }

        if let Some(waker) = &waker {
          waker();
        }
      }

      drop(sender);

      if let Some(waker) = &waker {
        waker();
      }
    });

    Ok(Self {
      child,
      exited: false,
      master: pair.master,
      receiver,
      writer,
    })
  }

  pub(crate) fn write(&mut self, bytes: &[u8]) {
    if self.writer.write_all(bytes).is_ok() {
      self.writer.flush().ok();
    }
  }
}

impl Drop for Pty {
  fn drop(&mut self) {
    self.child.kill().ok();
  }
}
