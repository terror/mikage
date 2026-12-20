use super::*;

#[test]
fn attach() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  server.thread(&["send", &thread, "link", "--attach", attachment]);

  assert_eq!(
    server.show(&thread, "[EndTurn]"),
    format!(
      "foo\n{}\n\n> link\n+ {attachment}\nfile://{attachment}\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );
}

#[test]
fn cancel() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "wait"]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  running  foo\n")
  );

  server.show(&thread, "wait\n[running]");

  server.thread(&["cancel", &thread]);

  assert_eq!(
    server.show(&thread, "[Cancelled]"),
    format!(
      "foo\n{}\n\n> wait\nwait\n[Cancelled]\n",
      server.worktree(&thread).display()
    ),
  );
}

#[test]
fn concurrent() {
  let server = Server::new();

  let threads = (0..8)
    .map(|_| server.thread(&["new", "foo"]).trim().to_owned())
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
    assert_eq!(
      server.show(thread, "[EndTurn]"),
      format!(
        "foo\n{}\n\n> baz\nbar\n[EndTurn]\n",
        server.worktree(thread).display(),
      ),
    );
  }

  assert_eq!(
    server.show(&threads[0], "> qux\nbar\n[EndTurn]"),
    format!(
      "foo\n{}\n\n> baz\nbar\n[EndTurn]\n\n> qux\nbar\n[EndTurn]\n",
      server.worktree(&threads[0]).display(),
    ),
  );
}

#[test]
fn config() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  assert_eq!(server.thread(&["config", &thread]), "foo\tfoo\tfoo baz\n");

  server.thread(&["config", &thread, "foo", "baz"]);

  assert_eq!(server.thread(&["config", &thread]), "foo\tbaz\tfoo baz\n");
}

#[test]
fn rename_and_pin() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["rename", &thread, "bar"]);

  server.thread(&["pin", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     bar\n")
  );

  let pinned = || {
    serde_json::from_str::<Value>(&server.thread(&["list", "--json"])).unwrap()
      [0]["pinned"]
      .clone()
  };

  assert_eq!(pinned(), json!(true));

  server.thread(&["unpin", &thread]);

  assert_eq!(pinned(), json!(false));
}

#[test]
fn rewind() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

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

  assert_eq!(
    server.thread(&["show", &thread]),
    format!("foo\n{}\n\n> baz\nbar\n[EndTurn]\n", worktree.display()),
  );
}

#[test]
fn lifecycle() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     foo\n")
  );

  server.thread(&["send", &thread, "baz"]);

  assert_eq!(
    server.show(&thread, "[EndTurn]"),
    format!(
      "foo\n{}\n\n> baz\nbar\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );

  server.thread(&["close", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  closed   foo\n")
  );
}
