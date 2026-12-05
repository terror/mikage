use {
  executable_path::executable_path,
  indoc::indoc,
  mikage_client::Viewer,
  mikage_protocol::{PaneId, ServerMessage, Size},
  mikage_test::{TestServer, TestTailscale, within},
  regex::Regex,
  std::{
    net::SocketAddr,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Output, Stdio},
    time::Duration,
  },
  tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, BufReader, Lines},
    net::{TcpStream, UnixStream},
    process::{Child, ChildStderr, Command},
    time::sleep,
  },
};

mod serve;
