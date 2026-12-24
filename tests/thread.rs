use super::*;

#[test]
fn attach() {
  let server = Server::new();

  let thread = server.open("foo");

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  fs::write(server.repository.join("baz"), "").unwrap();

  server
    .cli("thread")
    .arg("send")
    .arg(&thread)
    .args(["link", "--attach", "baz"])
    .stderr("error: server error: 'baz' is empty or could not be read.\n")
    .failure();

  let run = server
    .cli("thread")
    .arg("send")
    .arg(&thread)
    .args(["link", "--attach", "bar.rs"])
    .read()
    .trim()
    .parse::<RunId>()
    .unwrap();

  server.wait(run, &Turn::completed(&format!("file://{attachment}")));

  server.shows(
    thread,
    "foo",
    &format!("> link\n+ {attachment}\nfile://{attachment}\n[EndTurn]\n"),
  );
}

#[test]
fn cancel() {
  let server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "wait");

  server.wait(run, &Turn::running("wait"));

  server.lists(&format!("{thread}  running  foo\n"));

  server.cli("thread").arg("cancel").arg(&thread).success();

  server.wait(run, &Turn::stopped("wait", StopReason::Cancelled));

  server
    .cli("thread")
    .arg("watch")
    .arg(&thread)
    .stdout("\n")
    .success();

  server.shows(thread, "foo", "> wait\nwait\n[Cancelled]\n");

  server.lists(&format!("{thread}  stopped  foo\n"));
}

#[test]
fn checkout() {
  let server = Server::new();

  let repository = &server.repository;

  for args in [
    &["config", "user.name", "foo"][..],
    &["config", "user.email", "foo@bar"],
    &["config", "commit.gpgsign", "false"],
    &["branch", "-M", "main"],
  ] {
    Server::git(repository, args);
  }

  let thread = server
    .cli("thread")
    .args(["new", "--checkout", "foo"])
    .read()
    .trim()
    .parse::<ThreadId>()
    .unwrap();

  let run = server.send(thread, "tool");

  server.wait(run, &Turn::completed(""));

  assert_eq!(fs::read_to_string(repository.join("foo")).unwrap(), "bar\n");

  assert!(!server.worktree(thread).exists());

  let commit = || server.cli("thread").arg("commit").arg(&thread);

  let path = fs::canonicalize(repository).unwrap();

  commit()
    .stderr(format!(
      "error: `main` is the default branch of `{}`: commit to it from the app \
       or with `mikage thread commit --branch main`\n",
      path.display(),
    ))
    .failure();

  let commit = commit().args(["--branch", "main"]).read();

  assert_eq!(
    fs::read_to_string(repository.join(".git/refs/heads/main")).unwrap(),
    commit,
  );
}

#[test]
fn commit() {
  let server = Server::new();

  let repository = &server.repository;

  let remote = repository.with_file_name("remote");

  Server::git(
    repository.parent().unwrap(),
    &["init", "-q", "--bare", "--initial-branch=main", "remote"],
  );

  for args in [
    &["config", "user.name", "foo"][..],
    &["config", "user.email", "foo@bar"],
    &["config", "commit.gpgsign", "false"],
    &["remote", "add", "origin", "https://github.com/foo/bar.git"],
    &["config", "remote.origin.pushurl", remote.to_str().unwrap()],
    &["config", "protocol.https.allow", "never"],
  ] {
    Server::git(repository, args);
  }

  let thread = server.open("foo");

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  let worktree = server.worktree(thread);

  let git = |args: &[&str]| {
    let output = Command::new("git")
      .arg("-C")
      .arg(&worktree)
      .args(args)
      .output()
      .unwrap();
    String::from_utf8(output.stdout).unwrap()
  };

  fs::write(worktree.join("foo"), "bar\n").unwrap();

  let commit = server.cli("thread").arg("commit").arg(&thread).read();

  assert_eq!(commit, git(&["rev-parse", "HEAD"]));

  assert_eq!(git(&["log", "-1", "--format=%B"]), "Foo bar\n\n- baz\n\n");

  fs::write(worktree.join("bar"), "baz\n").unwrap();

  server
    .cli("thread")
    .arg("pr")
    .arg(&thread)
    .stdout("https://github.com/foo/bar/pull/1\n")
    .success();
}

#[test]
fn concurrent() {
  let server = Server::new();

  let [first, threads @ ..] =
    std::array::from_fn::<ThreadId, 8, _>(|_| server.open("foo"));

  let sends = threads.map(|thread| {
    server
      .cli("thread")
      .arg("send")
      .arg(&thread)
      .arg("baz")
      .spawn()
  });

  let runs = ["baz", "foo"].map(|prompt| server.send(first, prompt));

  for (thread, send) in threads.into_iter().zip(sends) {
    let run = send.finish().trim().parse::<RunId>().unwrap();

    server.wait(run, &Turn::completed("bar"));

    server.shows(thread, "foo", "> baz\nbar\n[EndTurn]\n");
  }

  for run in runs {
    server.wait(run, &Turn::completed("bar"));
  }

  server.shows(
    first,
    "foo",
    "> baz\nbar\n[EndTurn]\n\n> foo\nbar\n[EndTurn]\n",
  );
}

#[test]
fn limit() {
  let mut server = Server::new();

  let thread = server.open("foo");

  let reset = "2100-01-01T00:00:00Z";

  let limited = server.send(thread, &format!("limit {reset}"));

  server.wait(limited, &Turn::limited("foo", reset));

  server.lists(&format!("{thread}  limited  foo\n"));

  let resume = |server: &Server, arguments: &[&str]| {
    server
      .cli("thread")
      .arg("resume")
      .args(arguments)
      .arg(&thread)
      .success();
  };

  resume(&server, &["--at-reset"]);

  server.restart();

  server.shows(
    thread,
    "foo",
    &format!("> limit {reset}\n[limited: foo, resumes {reset}]\n"),
  );

  resume(&server, &["--cancel"]);

  server.shows(
    thread,
    "foo",
    &format!("> limit {reset}\n[limited: foo, resets {reset}]\n"),
  );

  resume(&server, &[]);

  let resumed = server.until(|state| {
    state
      .last_run(thread)
      .map(|(run, _)| run)
      .filter(|run| *run != limited)
  });

  server.wait(resumed, &Turn::completed("bar"));
}

#[test]
fn triage() {
  let server = Server::new();

  let thread = server.open("foo");

  let command = |name: &str| server.cli("thread").arg(name).arg(&thread);

  command("rename").arg("bar").success();

  command("pin").success();

  server.lists(&format!("{thread}  idle     bar\n"));

  let pinned = || {
    server.cli("thread").args(["list", "--json"]).json()[0]["pinned"].clone()
  };

  assert_eq!(pinned(), json!(true));

  command("unpin").success();

  assert_eq!(pinned(), json!(false));

  command("snooze")
    .args(["--until", "2100-01-01T00:00:00Z"])
    .success();

  server.lists(&format!("{thread}  snoozed  bar\n"));

  command("wake").success();

  command("archive").success();

  server.lists(&format!("{thread}  archived  bar\n"));

  command("unarchive").success();

  let project = server.cli("project").args(["list", "--json"]).json()[0]["id"]
    .as_str()
    .unwrap()
    .to_owned();

  server
    .cli("project")
    .args(["remove", &project])
    .stderr(format!(
      "error: server error: project `{project}` has threads or automations: \
       remove it with force to delete them\n"
    ))
    .failure();

  command("delete").success();

  server.lists("");

  server
    .cli("project")
    .args(["remove", server.repository.to_str().unwrap()])
    .success();

  server.cli("project").arg("list").success();
}

#[test]
fn fork() {
  let server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "tool");

  server.wait(run, &Turn::completed(""));

  let fork = server
    .cli("thread")
    .arg("fork")
    .arg(&thread)
    .arg("--run")
    .arg(&run)
    .read()
    .trim()
    .parse::<ThreadId>()
    .unwrap();

  let run = server.send(fork, "baz");

  server.wait(run, &Turn::completed("bar"));

  server.shows(
    fork,
    "foo fork",
    "> tool\n[EndTurn]\n\n> baz\nbar\n[EndTurn]\n",
  );

  assert_eq!(
    fs::read_to_string(server.worktree(fork).join("foo")).unwrap(),
    "bar\n",
  );
}

#[test]
fn rewind() {
  let server = Server::new();

  let thread = server.open("foo");

  server.send(thread, "baz");

  let run = server.send(thread, "tool");

  server.wait(run, &Turn::completed(""));

  let worktree = server.worktree(thread);

  assert_eq!(fs::read_to_string(worktree.join("foo")).unwrap(), "bar\n");

  server
    .cli("thread")
    .arg("rewind")
    .arg(&thread)
    .arg(&run)
    .arg("--files")
    .stdout("tool\n")
    .success();

  assert!(!worktree.join("foo").exists());

  server.shows(thread, "foo", "> baz\nbar\n[EndTurn]\n");
}

#[test]
fn title() {
  let server = Server::new();

  let thread = server.open("baz");

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  server.until(|state| {
    state
      .threads()
      .get(&thread)
      .filter(|thread| thread.title == "Foo bar")
      .map(|_| ())
  });

  server.lists(&format!("{thread}  idle     Foo bar\n"));
}

#[test]
fn cleanup() {
  fn size(path: &Path) -> u64 {
    let metadata = fs::symlink_metadata(path).unwrap();

    if !metadata.is_dir() {
      return metadata.len();
    }

    fs::read_dir(path)
      .unwrap()
      .map(|entry| size(&entry.unwrap().path()))
      .sum()
  }

  let mut server = Server::new();

  server
    .cli("cleanup")
    .stderr(
      "error: server error: no worktree cleanup rule is on: turn one on in \
       Settings → Worktrees\n",
    )
    .failure();

  let thread = server.open("foo");

  let worktree = server.worktree(thread);

  server.until(|state| {
    state
      .threads()
      .get(&thread)
      .filter(|thread| thread.worktree_state == WorktreeState::Ready)
      .map(|_| ())
  });

  server.cli("thread").arg("archive").arg(&thread).success();

  server
    .cli("config")
    .args(["set", "worktree.delete-unchanged", "true"])
    .success();

  server
    .cli("cleanup")
    .stdout(format!(
      "1 removed, 0 kept\n{} recovered\n",
      mikage_protocol::Bytes(size(&worktree)),
    ))
    .success();

  assert!(!worktree.exists());

  let log = server
    .data
    .join("logs")
    .join(format!("{}.log", SessionId::generate()));

  fs::write(&log, "foo").unwrap();

  File::options()
    .write(true)
    .open(&log)
    .unwrap()
    .set_modified(SystemTime::UNIX_EPOCH)
    .unwrap();

  server
    .cli("cleanup")
    .arg("--logs")
    .stdout(format!("{}\t3 B\n1 removable, 3 B\n", log.display()))
    .success();

  assert!(log.exists());

  server.restart();

  assert!(!log.exists());
}

#[test]
fn lifecycle() {
  let server = Server::new();

  fs::create_dir(server.repository.join("bar")).unwrap();

  let thread = server
    .cli("thread")
    .args(["new", "--repository", "bar", "foo"])
    .read()
    .trim()
    .parse::<ThreadId>()
    .unwrap();

  let mut command = Command::new(env!("CARGO_BIN_EXE_mikage"));

  command
    .env("MIKAGE_ADDRESS", &server.address)
    .env("MIKAGE_DATA", &server.data)
    .args(["thread", "list"]);

  Cli::new(command)
    .stdout(format!("{thread}  idle     foo\n"))
    .success();

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  server.shows(thread, "foo", "> baz\nbar\n[EndTurn]\n");

  let config = || server.cli("thread").arg("config").arg(&thread);

  config().stdout("foo\tfoo\tfoo baz\n").success();

  config().args(["foo", "baz"]).success();

  config().stdout("foo\tbaz\tfoo baz\n").success();

  server.cli("thread").arg("close").arg(&thread).success();

  server.lists(&format!("{thread}  closed   foo\n"));

  server.cli("thread").arg("reopen").arg(&thread).success();

  server.lists(&format!("{thread}  idle     foo\n"));
}

#[tokio::test(flavor = "multi_thread")]
async fn settle_kills_harness() {
  let dir = TempDir::new().unwrap();

  let held = dir.path().join("foo");

  let holders = Process::fifo(&held);

  let fixture = Fixture::open(
    Acp::default(),
    vec![Harness {
      program: Server::example("fake-agent"),
      ..Fixture::harness("foo", &[])
    }],
    Timing {
      stop: Duration::ZERO,
      ..Timing::default()
    },
  );

  let thread = fixture.start().await;

  let run = thread.send(&format!("hang {}", held.display())).await;

  let holders = holders.line("hang");

  thread.close().await;

  holders.success();

  run.fails("session ended").await;
}

#[test]
fn token() {
  let dir = TempDir::new().unwrap();

  let data = dir.path().join("foo");

  let mut command = Command::new(env!("CARGO_BIN_EXE_mikage"));

  command.arg("--data").arg(&data).args(["thread", "list"]);

  Cli::new(command)
    .stderr(format!(
      "error: failed to read server token `{}/token`: is `mikage serve` \
       running?\n       └─ No such file or directory (os error 2)\n",
      data.display(),
    ))
    .failure();

  assert!(!data.exists());
}

#[test]
fn watch() {
  let server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "wait");

  server.wait(run, &Turn::running("wait"));

  server.send(thread, "limit");

  server.send(thread, "foo");

  let watch = server
    .cli("thread")
    .arg("watch")
    .arg(&thread)
    .spawn()
    .reads("wait");

  server.cli("thread").arg("cancel").arg(&thread).success();

  assert_eq!(watch.finish(), "\n");
}
