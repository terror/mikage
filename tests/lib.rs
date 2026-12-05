use {
  executable_path::executable_path,
  mikage_client::Viewer,
  mikage_protocol::{PaneId, ServerMessage, Size},
  mikage_test::{TestServer, within},
  regex::Regex,
  std::{
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Output, Stdio},
    time::Duration,
  },
  tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::UnixStream,
    process::{Child, Command},
    time::sleep,
  },
};

mod serve;
