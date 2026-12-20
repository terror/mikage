use super::*;

#[test]
fn attach() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  server.thread(&["send", &thread, "link", "--attach", attachment]);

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

  server.show(&thread, "wait\n[running]");

  server.thread(&["cancel", &thread]);

  server.assert_show(&thread, "> wait\nwait\n[Cancelled]\n");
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

  server.thread(&["delete", &thread]);

  assert_eq!(server.thread(&["list"]), "");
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
fn lifecycle() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     foo\n")
  );

  server.thread(&["send", &thread, "baz"]);

  server.assert_show(&thread, "> baz\nbar\n[EndTurn]\n");

  server.thread(&["close", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  closed   foo\n")
  );
}
