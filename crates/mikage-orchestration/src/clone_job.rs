use {
  super::*,
  tokio::{io::AsyncReadExt, process::Command},
};

pub(crate) struct CloneJob<'a> {
  pub(crate) root: &'a Utf8Path,
  pub(crate) transports: &'a [Transport],
  pub(crate) url: &'a CloneUrl,
}

impl CloneJob<'_> {
  const STEP: u8 = 5;

  fn command(&self) -> Command {
    let mut command = Command::new("git");

    command
      .args(["clone", "--progress", "--no-recurse-submodules", "--"])
      .arg(self.url.to_string())
      .arg(self.root)
      .env(
        "GIT_ALLOW_PROTOCOL",
        self
          .transports
          .iter()
          .map(|transport| <&str>::from(*transport))
          .collect::<Vec<&str>>()
          .join(":"),
      )
      .env("GIT_TERMINAL_PROMPT", "0")
      .envs(Repository::UNATTENDED);

    command
  }

  fn progress(line: &str) -> Option<(CloneStage, Option<u8>)> {
    let line = line.trim();

    let (label, rest) = line
      .strip_prefix("remote: ")
      .unwrap_or(line)
      .split_once(':')?;

    let stage = match label {
      "Checking out files" | "Updating files" => CloneStage::CheckingOut,
      "Compressing objects" | "Counting objects" | "Enumerating objects" => {
        CloneStage::Counting
      }
      "Receiving objects" => CloneStage::Receiving,
      "Resolving deltas" => CloneStage::Resolving,
      _ => return None,
    };

    let percent = rest
      .split_once('%')
      .and_then(|(percent, _)| percent.trim().parse::<u8>().ok())
      .map(|percent| percent - percent % Self::STEP);

    Some((stage, percent))
  }

  pub(crate) async fn run(
    &self,
    cancelled: impl Future<Output = ()>,
    mut report: impl FnMut(CloneStage, Option<u8>),
  ) -> Result<CloneOutcome> {
    const COMMAND: &str = "git clone";

    let mut process = Process::spawn(&mut self.command(), Stdio::piped())
      .context(error::CommandInvoke { command: COMMAND })?;

    let (_, _stdout) = process.pipes();

    let mut stderr = process.stderr();

    let mut messages = Vec::new();

    let status = {
      let read = async {
        let mut reported = None;

        let mut line = Vec::new();

        let mut chunk = [0; 4096];

        loop {
          let count = stderr.read(&mut chunk).await.unwrap_or_default();

          for byte in &chunk[..count] {
            if !matches!(byte, b'\r' | b'\n') {
              line.push(*byte);
              continue;
            }

            let Ok(text) = str::from_utf8(&line) else {
              line.clear();
              continue;
            };

            match Self::progress(text) {
              Some(progress) if reported != Some(progress) => {
                report(progress.0, progress.1);
                reported = Some(progress);
              }
              Some(_) => {}
              None
                if text.trim().is_empty()
                  || text.starts_with("Cloning into ") => {}
              None => messages.push(text.trim().to_owned()),
            }

            line.clear();
          }

          if count == 0 {
            break;
          }
        }
      };

      let finished = async { tokio::join!(read, process.wait()).1 };

      tokio::select! {
        biased;
        () = cancelled => None,
        status = finished => Some(status),
      }
    };

    let Some(status) = status else {
      process
        .kill()
        .await
        .context(error::CommandInvoke { command: COMMAND })?;

      return Ok(CloneOutcome::Cancelled);
    };

    let status = status.context(error::CommandInvoke { command: COMMAND })?;

    if status.success() {
      return Ok(CloneOutcome::Cloned);
    }

    Ok(CloneOutcome::Failed {
      message: if messages.is_empty() {
        format!("`{COMMAND}` failed: {status}")
      } else {
        messages.join("\n")
      },
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn cancel() {
    let dir = tempfile::tempdir().unwrap();

    let root = Utf8Path::from_path(dir.path()).unwrap().join("foo");

    let outcome = CloneJob {
      root: &root,
      transports: &[Transport::File],
      url: &"file:///bar".parse().unwrap(),
    }
    .run(async {}, |_, _| {})
    .await
    .unwrap();

    assert_eq!(outcome, CloneOutcome::Cancelled);

    assert!(!root.exists());
  }

  #[test]
  fn command() {
    let command = CloneJob {
      root: "/foo".into(),
      transports: Transport::REMOTE,
      url: &"https://bar/baz".parse().unwrap(),
    }
    .command();

    let command = command.as_std();

    assert_eq!(
      command.get_args().collect::<Vec<&std::ffi::OsStr>>(),
      [
        "clone",
        "--progress",
        "--no-recurse-submodules",
        "--",
        "https://bar/baz",
        "/foo",
      ],
    );

    assert_eq!(
      command
        .get_envs()
        .map(|(key, value)| (
          key.to_str().unwrap(),
          value.unwrap().to_str().unwrap()
        ))
        .collect::<Vec<(&str, &str)>>(),
      [
        ("GCM_INTERACTIVE", "never"),
        ("GIT_ALLOW_PROTOCOL", "git:https:ssh"),
        ("GIT_ASKPASS", ""),
        ("GIT_TERMINAL_PROMPT", "0"),
        ("SSH_ASKPASS", "false"),
        ("SSH_ASKPASS_REQUIRE", "force"),
      ],
    );
  }

  #[test]
  fn progress() {
    #[track_caller]
    fn case(line: &str, expected: Option<(CloneStage, Option<u8>)>) {
      assert_eq!(CloneJob::progress(line), expected);
    }

    case("Cloning into 'foo'...", None);
    case("fatal: repository 'foo' not found", None);
    case(
      "remote: Enumerating objects: 12, done.",
      Some((CloneStage::Counting, None)),
    );
    case(
      "remote: Compressing objects:  48% (5/12)",
      Some((CloneStage::Counting, Some(45))),
    );
    case(
      "Receiving objects:   7% (1/12), 1.00 MiB | 2.00 MiB/s",
      Some((CloneStage::Receiving, Some(5))),
    );
    case(
      "Resolving deltas: 100% (3/3), done.",
      Some((CloneStage::Resolving, Some(100))),
    );
    case(
      "Updating files:  50% (1/2)",
      Some((CloneStage::CheckingOut, Some(50))),
    );
  }
}
