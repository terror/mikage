use super::*;

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn attach() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  server.ui(
    &json!([
      {"t": 0.5, "type": "tap", "key": format!("thread-{thread}"), "wait_s": 5},
      {"t": 0.8, "type": "tap", "key": "attach"},
      {"t": 1.0, "type": "file-dialog", "paths": [attachment]},
      {"t": 1.2, "type": "tap", "key": "composer"},
      {"t": 1.4, "type": "type", "text": "link "},
      {"t": 1.6, "type": "key", "name": "Enter", "shift": true},
      {"t": 1.8, "type": "type", "text": "qux"},
      {"t": 2.0, "type": "key", "name": "Enter"},
      {"t": 2.1, "type": "mark", "name": "sent", "key": "stamp", "wait_s": 5},
    ]),
    2.2,
  );

  server.thread(&["watch", &thread]);

  assert_eq!(
    server.thread(&["show", &thread]),
    format!(
      "foo\n{}\n\n> link \nqux\n+ {attachment}\nfile://{attachment}\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn draft() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let select =
    json!({"t": 0.5, "type": "tap", "key": format!("thread-{thread}")});

  let focus = json!({"t": 0.8, "type": "tap", "key": "composer"});

  server.ui(
    &json!([select, focus, {"t": 1.0, "type": "type", "text": "bar"}]),
    1.6,
  );

  assert_eq!(
    server.ui(&json!([select, focus]), 1.0).texts("composer"),
    ["bar"],
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn palette() {
  let server = Server::new();

  server.thread(&["new", "foo"]);

  let bar = server.thread(&["new", "foo bar"]).trim().to_owned();

  let tree = server.ui(
    &json!([
      {"t": 0.5, "type": "tap", "key": format!("thread-{bar}")},
      {"t": 0.8, "type": "key", "name": "k", "cmd": true},
      {"t": 1.0, "type": "type", "text": "foo"},
      {"t": 1.4, "type": "key", "name": "Down"},
      {"t": 1.6, "type": "key", "name": "Enter"},
      {"t": 1.9, "type": "key", "name": "k", "cmd": true},
      {"t": 2.1, "type": "type", "text": "copy other"},
      {"t": 2.9, "type": "key", "name": "Enter"},
    ]),
    3.4,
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
    &json!([
      {"t": 0.4, "type": "drag", "key": "sidebar-resize", "dx": 64, "dur": 0.3},
      {"t": 0.9, "type": "tap", "key": "settings"},
      {"t": 1.2, "type": "tap", "key": "settings-appearance"},
      {"t": 1.5, "type": "tap", "key": "appearance-light"},
      {"t": 1.7, "type": "key", "name": "b", "cmd": true},
    ]),
    2.1,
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

  assert_eq!(server.ui(&json!([]), 0.5).label("settings"), None);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn rename_and_pin() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.ui(
    &json!([
      {"t": 0.5, "type": "double-click", "key": format!("thread-{thread}")},
      {"t": 0.9, "type": "type", "text": "bar"},
      {"t": 1.2, "type": "key", "name": "Enter"},
      {"t": 1.5, "type": "secondary-click", "key": format!("thread-{thread}")},
      {"t": 1.8, "type": "menu-pick", "id": "pin"},
    ]),
    2.2,
  );

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     bar\n")
  );

  assert_eq!(
    serde_json::from_str::<Value>(&server.thread(&["list", "--json"])).unwrap()
      [0]["pinned"],
    json!(true),
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn rewind() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "baz"]);

  let run = server.thread(&["send", &thread, "tool"]).trim().to_owned();

  server.show(&thread, "> tool\n[EndTurn]");

  let tree = server.ui(
    &json!([
      {"t": 0.5, "type": "tap", "key": format!("thread-{thread}")},
      {"t": 0.9, "type": "move", "key": format!("run-{run}/edit")},
      {"t": 1.1, "type": "tap", "key": format!("run-{run}/edit")},
      {"t": 1.5, "type": "tap", "key": "rewind-files"},
    ]),
    2.2,
  );

  assert_eq!(tree.texts("composer"), ["tool"]);

  assert_eq!(tree.transcript(), ["baz", "bar"]);

  assert!(!server.worktree(&thread).join("foo").exists());
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn reconnect() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let other = server.thread(&["new", "qux"]).trim().to_owned();

  let (mut child, tree) = server.launch(
    &json!([
      {"t": 0.5, "type": "tap", "key": format!("thread-{thread}"), "wait_s": 5},
      {"t": 0.6, "type": "mark", "name": "connected"},
      {"t": 0.7, "type": "mark", "name": "settled", "key": "settled", "wait_s": 20},
    ]),
    0.8,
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

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.ui(
    &json!([
      {"t": 0.5, "type": "tap", "key": format!("thread-{thread}")},
      {"t": 0.8, "type": "tap", "key": "composer"},
      {"t": 1.0, "type": "type", "text": "baz"},
      {"t": 1.3, "type": "key", "name": "Enter"},
    ]),
    2.0,
  );

  server.thread(&["watch", &thread]);

  assert_eq!(
    server.thread(&["show", &thread]),
    format!(
      "foo\n{}\n\n> baz\nbar\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn settle() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "baz"]);

  server.show(&thread, "[EndTurn]");

  server.ui(
    &json!([
      {"t": 0.5, "type": "move", "key": format!("thread-{thread}")},
      {"t": 0.9, "type": "tap", "key": format!("settle-{thread}")},
    ]),
    1.5,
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

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let tree = server.ui(
    &json!([
      {"t": 0.5, "type": "tap", "key": format!("thread-{thread}")},
      {"t": 0.8, "type": "key", "name": "j", "cmd": true},
      {"t": 1.0, "type": "move", "key": "terminal-1", "wait_s": 5.0},
      {"t": 1.2, "type": "type", "text": "echo foo bar"},
      {"t": 2.2, "type": "key", "name": "Enter"},
    ]),
    3.5,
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

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  let tree = server.ui(
    &json!([{"t": 0.5, "type": "tap", "key": format!("thread-{thread}")}]),
    1.2,
  );

  assert_eq!(tree.texts("crumb"), ["R", "repository", "/", "foo"]);

  assert_eq!(tree.texts("stamp").len(), 2);

  assert_eq!(tree.transcript(), ["baz", "bar"]);
}
