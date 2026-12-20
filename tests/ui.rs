use super::*;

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
    ]),
    2.2,
  );

  assert_eq!(tree.texts("crumb"), ["R", "repository", "/", "foo"]);
}

#[test]
#[ignore = "drives the desktop app; run with `just e2e`"]
fn reconnect() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let (child, tree) = server.launch(
    &json!([{"t": 0.5, "type": "tap", "key": format!("thread-{thread}")}]),
    6.0,
  );

  std::thread::sleep(Duration::from_secs(1));

  server.restart();

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  let tree = Server::tree(child, &tree);

  assert_eq!(tree.texts("connection"), ["Connected"]);

  assert_eq!(tree.texts("transcript"), ["baz", "bar"]);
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

  server.show(&thread, "EndTurn");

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

  let stamps = tree.texts("stamp");

  assert_eq!(stamps.len(), 2);

  assert_eq!(
    tree
      .texts("transcript")
      .into_iter()
      .filter(|text| !stamps.contains(text))
      .collect::<Vec<String>>(),
    ["baz", "bar"],
  );
}
