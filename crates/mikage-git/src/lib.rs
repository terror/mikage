use {
  camino::{Utf8Path, Utf8PathBuf},
  snafu::{ResultExt, Snafu, ensure},
  std::{backtrace::Backtrace, io, string::FromUtf8Error},
  tokio::process::Command,
};

pub use self::{error::Error, repository::Repository, worktree::Worktree};

mod error;
mod repository;
mod worktree;

type Result<T = (), E = Error> = std::result::Result<T, E>;
