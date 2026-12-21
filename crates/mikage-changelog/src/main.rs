use {
  self::{
    arguments::Arguments, commit::Commit, entry::Entry, error::Error,
    kind::Kind, link::Link, section::Section,
  },
  clap::Parser,
  snafu::{ResultExt, Snafu, ensure},
  std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    fs, io,
    process::{Command, ExitCode, ExitStatus, Stdio},
    str::FromStr,
    string::FromUtf8Error,
  },
};

mod arguments;
mod commit;
mod entry;
mod error;
mod kind;
mod link;
mod section;

const CHANGELOG: &str = "CHANGELOG.md";

const REPOSITORY: &str = "terror/mikage";

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn command(program: &str, arguments: &[&str]) -> Result<String> {
  let invocation = || format!("{program} {}", arguments.join(" "));

  let output = Command::new(program)
    .args(arguments)
    .stderr(Stdio::inherit())
    .output()
    .context(error::Spawn {
      command: invocation(),
    })?;

  ensure!(
    output.status.success(),
    error::Status {
      command: invocation(),
      status: output.status,
    }
  );

  let stdout = String::from_utf8(output.stdout).context(error::Utf8 {
    command: invocation(),
  })?;

  Ok(stdout.trim_end().into())
}

fn main() -> ExitCode {
  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    let mut source = std::error::Error::source(&error);

    while let Some(error) = source {
      eprintln!("       └─ {error}");
      source = error.source();
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}
