use super::*;

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn attach() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  let dropped = server.repository.join("qux.rs");

  fs::write(&dropped, "quux").unwrap();

  let dropped = dropped.to_str().unwrap();

  server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .wait(5)
      .tap("attach")
      .attach(attachment)
      .drop_files("composer-card", dropped)
      .tap("composer")
      .text("link ")
      .shift("Enter")
      .text("qux")
      .key("Enter")
      .mark_at("sent", "stamp")
      .wait(5),
  );

  server.assert_show(
    &thread,
    &format!(
      "> link \nqux\n+ {attachment}\n+ {dropped}\nfile://{attachment} file://{dropped}\n[EndTurn]\n"
    ),
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn draft() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  let open = || {
    UiScript::new()
      .tap(format!("thread-{thread}"))
      .tap("composer")
  };

  server.ui(&open().text("bar"));

  assert_eq!(server.ui(&open()).texts("composer"), ["bar"]);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn palette() {
  let server = Server::new();

  server.new_thread("foo");

  let bar = server.new_thread("foo bar");

  let tree = server.ui(
    &UiScript::new()
      .tap(format!("thread-{bar}"))
      .command("k")
      .text("foo")
      .key("Down")
      .key("Enter")
      .command("k")
      .text("copy other")
      .pause(200)
      .key("Enter"),
  );

  assert_eq!(tree.texts("crumb"), ["R", "repository", "/", "foo"]);

  assert_eq!(tree.texts("palette-group-Copy other"), ["Copy other"]);

  assert_eq!(tree.texts("palette-0"), ["Thread ID"]);

  assert_eq!(tree.texts("palette-1"), ["Branch"]);

  assert_eq!(tree.texts("palette-2"), ["Path"]);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn settings() {
  let server = Server::new();

  let tree = server.ui(
    &UiScript::new()
      .drag("sidebar-resize", 64)
      .command("b")
      .command(",")
      .tap("settings-appearance")
      .tap("appearance-light"),
  );

  assert_eq!(
    tree.texts("settings-header"),
    ["Settings", "/", "Appearance"],
  );

  assert_eq!(
    (
      &server.settings()["appearance"],
      &server.settings()["sidebar"],
      &server.settings()["sidebar-width"],
    ),
    (&json!("light"), &json!("hidden"), &json!(320.0)),
  );

  assert_eq!(server.ui(&UiScript::new()).label("settings"), None);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn rename_and_pin() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.ui(
    &UiScript::new()
      .double_click(format!("thread-{thread}"))
      .text("bar")
      .key("Enter")
      .secondary_click(format!("thread-{thread}"))
      .pick("pin"),
  );

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     bar\n")
  );

  assert_eq!(
    server.cli("thread").args(["list", "--json"]).json()[0]["pinned"],
    json!(true),
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn rewind() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  let run = server.thread(&["send", &thread, "tool"]).trim().to_owned();

  server.show(&thread, "> tool\n[EndTurn]");

  let tree = server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .hover(format!("run-{run}/edit"))
      .tap(format!("run-{run}/edit"))
      .pause(100)
      .tap("rewind-files"),
  );

  assert_eq!(tree.texts("composer"), ["tool"]);

  assert_eq!(tree.transcript(), ["baz", "bar"]);

  let file = server.worktree(&thread).join("foo");

  server.poll(|| {
    if file.exists() {
      Err(format!("`{}` still exists", file.display()))
    } else {
      Ok(())
    }
  });
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn reconnect() {
  let mut server = Server::new();

  let thread = server.new_thread("foo");

  let other = server.new_thread("qux");

  let (mut child, tree) = server.launch(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .wait(5)
      .mark("connected")
      .mark_at("settled", "settled")
      .wait(20),
  );

  Server::mark(&mut child, "connected");

  server.restart();

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  server.thread(&["close", &other]);

  let tree = Server::tree(child, &tree);

  assert_eq!(tree.label("connection"), Some("Connected"));

  assert_eq!(tree.transcript(), ["baz", "bar"]);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn send() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .tap("composer")
      .text("baz")
      .key("Enter"),
  );

  server.assert_show(&thread, "> baz\nbar\n[EndTurn]\n");
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn settle() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  server.show(&thread, "[EndTurn]");

  server.ui(
    &UiScript::new()
      .hover(format!("thread-{thread}"))
      .pause(100)
      .tap(format!("settle-{thread}")),
  );

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  closed   foo\n")
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn terminal() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  let tree = server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .command("j")
      .hover("terminal-1")
      .wait(5)
      .text("echo foo bar")
      .pause(300)
      .key("Enter")
      .pause(600),
  );

  assert!(
    tree.texts("terminal-1")[0]
      .lines()
      .any(|line| line == "foo bar"),
    "{:?}",
    tree.texts("terminal-1"),
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn transcript() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  let tree = server.ui(&UiScript::new().tap(format!("thread-{thread}")));

  assert_eq!(tree.texts("crumb"), ["R", "repository", "/", "foo"]);

  assert_eq!(tree.texts("stamp").len(), 2);

  assert_eq!(tree.transcript(), ["baz", "bar"]);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn worktrees() {
  let server = Server::new();

  let tree = server.ui(
    &UiScript::new()
      .tap("settings")
      .tap("settings-worktrees")
      .tap("worktree.delete-unchanged")
      .tap("cleanup-now")
      .hover("cleanup-summary")
      .wait(5),
  );

  assert_eq!(tree.texts("cleanup-summary"), ["0 removed, 0 kept"]);
}
