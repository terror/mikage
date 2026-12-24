use {super::*, tokio::process::Command};

pub(crate) struct CloneJob<'a> {
  pub(crate) root: &'a Utf8Path,
  pub(crate) transports: &'a [Transport],
  pub(crate) url: &'a CloneUrl,
}

impl CloneJob<'_> {
  const OUTPUT: usize = 20;

  const STEP: u8 = 5;

  fn command(&self) -> Command {
    let mut command = Command::new(&*GIT);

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
      .envs([Repository::LOCALE])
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
    report: impl FnMut(CloneStage, Option<u8>) + Send,
  ) -> Result<CloneOutcome> {
    self.watch(self.command(), cancelled, report).await
  }

  async fn watch(
    &self,
    mut command: Command,
    cancelled: impl Future<Output = ()>,
    mut report: impl FnMut(CloneStage, Option<u8>) + Send,
  ) -> Result<CloneOutcome> {
    const COMMAND: &str = "git clone";

    let created = !self.root.exists();

    let process = Process::spawn(&mut command, Stdio::piped())
      .context(error::CommandInvoke { command: COMMAND })?;

    let mut messages = Vec::new();

    let mut reported = None;

    let status = Watched(process)
      .run(cancelled, |lines| {
        for line in lines {
          match Self::progress(&line) {
            Some(progress) if reported != Some(progress) => {
              report(progress.0, progress.1);
              reported = Some(progress);
            }
            Some(_) => {}
            None
              if line.trim().is_empty()
                || line.starts_with("Cloning into ") => {}
            None => messages.push(line.trim().to_owned()),
          }
        }

        messages.drain(..messages.len().saturating_sub(Self::OUTPUT));
      })
      .await
      .context(error::CommandInvoke { command: COMMAND })?;

    let outcome = match status {
      None => CloneOutcome::Cancelled,
      Some(status) if status.success() => return Ok(CloneOutcome::Cloned),
      Some(status) => CloneOutcome::Failed {
        message: if messages.is_empty() {
          format!("`{COMMAND}` failed: {status}")
        } else {
          messages.join("\n")
        },
      },
    };

    if created {
      match tokio::fs::remove_dir_all(self.root).await {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        removed => removed.context(error::CloneClear { path: self.root })?,
      }
    }

    Ok(outcome)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn cancel() {
    let dir = tempfile::tempdir().unwrap();

    let root = Utf8Path::from_path(dir.path()).unwrap().join("foo");

    let mut command = Command::new("sh");

    command.args([
      "-c",
      "mkdir $0 && touch $0/bar && echo 'Receiving objects: 1%' >&2 && exec \
       sleep 60",
      root.as_str(),
    ]);

    let written = tokio::sync::Notify::new();

    let outcome = CloneJob {
      root: &root,
      transports: &[],
      url: &"foo".parse().unwrap(),
    }
    .watch(command, written.notified(), |_, _| written.notify_one())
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
        ("LC_ALL", "C"),
        ("SSH_ASKPASS", "false"),
        ("SSH_ASKPASS_REQUIRE", "force"),
      ],
    );
  }

  #[tokio::test]
  async fn failure() {
    let dir = tempfile::tempdir().unwrap();

    let mut command = Command::new("sh");

    command.args(["-c", "seq 30 >&2; exit 1"]);

    let outcome = CloneJob {
      root: Utf8Path::from_path(dir.path()).unwrap(),
      transports: &[],
      url: &"foo".parse().unwrap(),
    }
    .watch(command, std::future::pending(), |_, _| {})
    .await
    .unwrap();

    assert_eq!(
      outcome,
      CloneOutcome::Failed {
        message: (11..=30)
          .map(|line| line.to_string())
          .collect::<Vec<String>>()
          .join("\n"),
      },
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
