use super::*;

#[test]
fn attach() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  server.thread(&["send", &thread, "link", "--attach", "bar.rs"]);

  server.assert_show(
    &thread,
    &format!("> link\n+ {attachment}\nfile://{attachment}\n[EndTurn]\n"),
  );
}

#[test]
fn cancel() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "wait"]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  running  foo\n")
  );

  server.show(&thread, "> wait\nwait\n[running]");

  server.thread(&["cancel", &thread]);

  server.assert_show(&thread, "> wait\nwait\n[Cancelled]\n");

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  stopped  foo\n")
  );
}

#[test]
fn commit() {
  let server = Server::new();

  let repository = &server.repository;

  let remote = repository.with_file_name("remote");

  Server::git(
    repository.parent().unwrap(),
    &["init", "-q", "--bare", "remote"],
  );

  for args in [
    &["config", "user.name", "foo"][..],
    &["config", "user.email", "foo@bar"],
    &["config", "commit.gpgsign", "false"],
    &["remote", "add", "origin", "https://github.com/foo/bar.git"],
    &["config", "remote.origin.pushurl", remote.to_str().unwrap()],
  ] {
    Server::git(repository, args);
  }

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  server.assert_show(&thread, "> baz\nbar\n[EndTurn]\n");

  let worktree = server.worktree(&thread);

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

  assert_eq!(
    server.thread(&["commit", &thread]),
    git(&["rev-parse", "HEAD"])
  );

  assert_eq!(git(&["log", "-1", "--format=%B"]), "Foo bar\n\n- baz\n\n");

  fs::write(worktree.join("bar"), "baz\n").unwrap();

  assert_eq!(
    server.thread(&["pr", &thread]),
    "https://github.com/foo/bar/pull/1\n",
  );
}

#[test]
fn concurrent() {
  let server = Server::new();

  let threads = (0..8)
    .map(|_| server.new_thread("foo"))
    .collect::<Vec<String>>();

  std::thread::scope(|scope| {
    for thread in &threads[1..] {
      scope.spawn(|| server.thread(&["send", thread, "baz"]));
    }

    scope.spawn(|| {
      server.thread(&["send", &threads[0], "baz"]);
      server.thread(&["send", &threads[0], "qux"]);
    });
  });

  for thread in &threads[1..] {
    server.assert_show(thread, "> baz\nbar\n[EndTurn]\n");
  }

  server.show(&threads[0], "> qux\nbar\n[EndTurn]");

  server.assert_show(
    &threads[0],
    "> baz\nbar\n[EndTurn]\n\n> qux\nbar\n[EndTurn]\n",
  );
}

#[test]
fn config() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  assert_eq!(server.thread(&["config", &thread]), "foo\tfoo\tfoo baz\n");

  server.thread(&["config", &thread, "foo", "baz"]);

  assert_eq!(server.thread(&["config", &thread]), "foo\tbaz\tfoo baz\n");
}

#[test]
fn triage() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["rename", &thread, "bar"]);

  server.thread(&["pin", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     bar\n")
  );

  let pinned = || {
    server.cli("thread").args(["list", "--json"]).json()[0]["pinned"].clone()
  };

  assert_eq!(pinned(), json!(true));

  server.thread(&["unpin", &thread]);

  assert_eq!(pinned(), json!(false));

  server.thread(&["snooze", &thread, "--until", "2100-01-01T00:00:00Z"]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  snoozed  bar\n")
  );

  server.thread(&["wake", &thread]);

  server.thread(&["archive", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  archived  bar\n")
  );

  server.thread(&["unarchive", &thread]);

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

  server.thread(&["delete", &thread]);

  assert_eq!(server.thread(&["list"]), "");

  server
    .cli("project")
    .args(["remove", server.repository.to_str().unwrap()])
    .success();

  server.cli("project").args(["list"]).stdout("").success();
}

#[test]
fn fork() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  let run = server.thread(&["send", &thread, "tool"]).trim().to_owned();

  server.show(&thread, "[EndTurn]");

  let fork = server
    .thread(&["fork", &thread, "--run", &run])
    .trim()
    .to_owned();

  server.thread(&["send", &fork, "baz"]);

  assert_eq!(
    server.show(&fork, "> baz\nbar\n[EndTurn]"),
    format!(
      "foo fork\n{}\n\n> tool\n[EndTurn]\n\n> baz\nbar\n[EndTurn]\n",
      server.worktree(&fork).display(),
    ),
  );

  assert_eq!(
    fs::read_to_string(server.worktree(&fork).join("foo")).unwrap(),
    "bar\n",
  );
}

#[test]
fn rewind() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  server.show(&thread, "[EndTurn]");

  let run = server.thread(&["send", &thread, "tool"]).trim().to_owned();

  server.show(&thread, "> tool\n[EndTurn]");

  let worktree = server.worktree(&thread);

  assert_eq!(fs::read_to_string(worktree.join("foo")).unwrap(), "bar\n");

  assert_eq!(
    server.thread(&["rewind", &thread, &run, "--files"]),
    "tool\n",
  );

  assert!(!worktree.join("foo").exists());

  server.assert_show(&thread, "> baz\nbar\n[EndTurn]\n");
}

#[test]
fn title() {
  let server = Server::new();

  let thread = server.new_thread("baz");

  server.thread(&["send", &thread, "baz"]);

  server.poll(|| {
    let list = server.thread(&["list"]);

    if list == format!("{thread}  idle     Foo bar\n") {
      Ok(())
    } else {
      Err(list)
    }
  });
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

  let server = Server::new();

  server
    .cli("cleanup")
    .stderr(
      "error: server error: no worktree cleanup rule is on: turn one on in \
       Settings → Worktrees\n",
    )
    .failure();

  let thread = server.new_thread("foo");

  let worktree = server.worktree(&thread);

  server.poll(|| {
    let list = server.thread(&["list", "--json"]);

    let state =
      serde_json::from_str::<Value>(&list).unwrap()[0]["worktree_state"].take();

    if state == json!({ "type": "ready" }) {
      Ok(())
    } else {
      Err(state.to_string())
    }
  });

  server.thread(&["archive", &thread]);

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
}

#[test]
fn lifecycle() {
  let server = Server::new();

  fs::create_dir(server.repository.join("bar")).unwrap();

  let thread = server
    .thread(&["new", "--repository", "bar", "foo"])
    .trim()
    .to_owned();

  let mut command = Command::new(env!("CARGO_BIN_EXE_mikage"));

  command
    .env("MIKAGE_ADDRESS", &server.address)
    .env("MIKAGE_DATA", &server.data)
    .args(["thread", "list"]);

  Cli::new(command)
    .stdout(format!("{thread}  idle     foo\n"))
    .success();

  server.thread(&["send", &thread, "baz"]);

  server.assert_show(&thread, "> baz\nbar\n[EndTurn]\n");

  server.thread(&["close", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  closed   foo\n")
  );

  server.thread(&["reopen", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     foo\n")
  );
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
