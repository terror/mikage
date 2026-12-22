use {
  super::*,
  portable_pty::{CommandBuilder, PtySize},
  std::{
    io::{Read, Write},
    thread,
  },
};

pub(crate) struct Pty {
  child: Box<dyn portable_pty::Child + Send + Sync>,
  exited: bool,
  master: Box<dyn portable_pty::MasterPty + Send>,
  receiver: mpsc::Receiver<Vec<u8>>,
  sender: mpsc::Sender<Vec<u8>>,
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

  pub(crate) fn resize(&self, grid: Grid) {
    self.master.resize(Self::size(grid)).ok();
  }

  fn size(grid: Grid) -> PtySize {
    PtySize {
      cols: grid.cols,
      pixel_height: 0,
      pixel_width: 0,
      rows: grid.rows,
    }
  }

  pub(crate) fn spawn(
    cwd: &Utf8Path,
    grid: Grid,
    waker: Option<Waker>,
  ) -> Result<Self> {
    ensure!(cwd.is_dir(), error::PtyDirectory { cwd });

    let pair = portable_pty::native_pty_system()
      .openpty(Self::size(grid))
      .boxed_error()
      .context(error::PtyOpen)?;

    let mut command = CommandBuilder::new_default_prog();

    command.cwd(cwd);

    command.env("TERM", "xterm-256color");

    command.env("COLORTERM", "truecolor");

    let child = pair
      .slave
      .spawn_command(command)
      .boxed_error()
      .context(error::PtySpawn { cwd })?;

    drop(pair.slave);

    let mut reader = pair
      .master
      .try_clone_reader()
      .boxed_error()
      .context(error::PtyReader)?;

    let mut writer = pair
      .master
      .take_writer()
      .boxed_error()
      .context(error::PtyWriter)?;

    let (input, inputs) = mpsc::channel::<Vec<u8>>();

    thread::spawn(move || {
      while let Ok(bytes) = inputs.recv() {
        if writer
          .write_all(&bytes)
          .and_then(|()| writer.flush())
          .is_err()
        {
          break;
        }
      }
    });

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
      sender: input,
    })
  }

  pub(crate) fn write(&self, bytes: &[u8]) {
    self.sender.send(bytes.to_vec()).ok();
  }
}

impl Drop for Pty {
  fn drop(&mut self) {
    self.child.kill().ok();
  }
}
