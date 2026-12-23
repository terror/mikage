use super::*;

#[test]
fn attach() {
  let server = Server::new();

  let thread = server.open("foo");

  let attachment = server.repository.join("bar.rs");

  fs::write(&attachment, "baz").unwrap();

  let attachment = attachment.to_str().unwrap();

  let dropped = server.repository.join("qux.rs");

  fs::write(&dropped, "quux").unwrap();

  let dropped = dropped.to_str().unwrap();

  server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .tap("attach")
      .attach(attachment)
      .drop_files("composer-card", dropped)
      .tap("composer")
      .text("link ")
      .shift("Enter")
      .text("qux")
      .key("Enter")
      .mark_at("sent", "stamp"),
  );

  let links = format!("file://{attachment} file://{dropped}");

  server.wait(server.last_run(thread), &Turn::completed(&links));

  server.shows(
    thread,
    "foo",
    &format!("> link \nqux\n+ {attachment}\n+ {dropped}\n{links}\n[EndTurn]\n"),
  );
}

#[test]
fn draft() {
  let server = Server::new();

  let thread = server.open("foo");

  let open = || {
    UiScript::new()
      .tap(format!("thread-{thread}"))
      .tap("composer")
  };

  let held = server.open("qux");

  let mut command = Command::new("tail");

  command
    .args(["-n", "+1", "-F"])
    .arg(server.data.join("drafts.json"));

  let saved = Cli::new(command).spawn();

  let app = server
    .launch(&open().text("bar").mark("typed").hold())
    .mark("typed");

  saved.line(r#"      "text": "bar""#).kill();

  server.release(app, held);

  assert_eq!(server.ui(&open()).texts("composer"), ["bar"]);
}

#[test]
fn menu() {
  let server = Server::new();

  let foo = server.open("foo");

  let tree = server.ui(
    &UiScript::new()
      .tap(format!("thread-{foo}"))
      .menu("find-in-thread")
      .text("bar"),
  );

  assert_eq!(tree.texts("find"), ["bar", "No matches"]);
}

#[test]
fn new_project() {
  let server = Server::new();

  server.open("foo");

  server.ui(
    &UiScript::new()
      .command("o")
      .tap("palette-0")
      .text("bar")
      .key("Enter"),
  );

  let root = |state: &State, name: &str| {
    state
      .projects()
      .values()
      .find(|project| project.name == name)
      .map(|project| project.root.clone())
  };

  let (created, repository) =
    server.until(|state| root(state, "bar").zip(root(state, "repository")));

  assert_eq!(created, repository.with_file_name("bar"));

  assert!(created.join(".git").is_dir());
}

#[test]
fn palette() {
  let server = Server::new();

  server.open("foo");

  let bar = server.open("foo bar");

  let tree = server.ui(
    &UiScript::new()
      .tap(format!("thread-{bar}"))
      .command("k")
      .text("foo")
      .key("Down")
      .key("Enter")
      .command("k")
      .text("copy other")
      .key("Enter"),
  );

  assert_eq!(tree.texts("crumb"), ["R", "repository", "/", "foo"]);

  assert_eq!(tree.texts("palette-group-Copy other"), ["Copy other"]);

  assert_eq!(tree.texts("palette-0"), ["Thread ID"]);

  assert_eq!(tree.texts("palette-1"), ["Branch"]);

  assert_eq!(tree.texts("palette-2"), ["Path"]);
}

#[test]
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
fn rewind() {
  let server = Server::new();

  let thread = server.open("foo");

  server.send(thread, "baz");

  let run = server.send(thread, "tool");

  server.wait(run, &Turn::completed(""));

  let held = server.open("qux");

  let app = server.launch(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .hover(format!("run-{run}/edit"))
      .tap(format!("run-{run}/edit"))
      .mark_at("asked", "rewind-files")
      .tap("rewind-files")
      .hold(),
  );

  server.until(|state| {
    state.runs().get(&run).filter(|run| run.rewound).map(|_| ())
  });

  let tree = server.release(app, held);

  assert_eq!(tree.texts("composer"), ["tool"]);

  assert_eq!(tree.transcript(), ["baz", "bar"]);

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  assert!(!server.worktree(thread).join("foo").exists());
}

#[test]
fn reconnect() {
  let mut server = Server::new();

  let thread = server.open("foo");

  let held = server.open("qux");

  let app = server
    .launch(
      &UiScript::new()
        .tap(format!("thread-{thread}"))
        .mark("connected")
        .hold(),
    )
    .mark("connected");

  server.restart();

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  let tree = server.release(app, held);

  assert_eq!(tree.label("connection"), Some("Connected"));

  assert_eq!(tree.transcript(), ["baz", "bar"]);
}

#[test]
fn send() {
  let server = Server::new();

  let thread = server.open("foo");

  server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .tap("composer")
      .text("baz")
      .key("Enter")
      .mark_at("sent", "stamp"),
  );

  server.wait(server.last_run(thread), &Turn::completed("bar"));

  server.shows(thread, "foo", "> baz\nbar\n[EndTurn]\n");
}

#[test]
fn terminal() {
  let server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  let held = server.open("qux");

  let output = Process::fifo(&server.worktree(thread).join("baz"));

  let app = server
    .launch(
      &UiScript::new()
        .tap(format!("thread-{thread}"))
        .command("j")
        .hover("terminal-1")
        .text("echo foo bar; echo baz > baz")
        .key("Enter")
        .mark("typed")
        .hold(),
    )
    .mark("typed");

  assert_eq!(output.finish(), "baz\n");

  let tree = server.release(app, held);

  assert!(
    tree.texts("terminal-1")[0]
      .lines()
      .any(|line| line == "foo bar"),
    "{:?}",
    tree.texts("terminal-1"),
  );
}

#[test]
fn transcript() {
  let server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  let tree = server.ui(
    &UiScript::new()
      .tap(format!("thread-{thread}"))
      .mark_at("replied", &format!("run-{run}/message-0")),
  );

  assert_eq!(tree.texts("crumb"), ["R", "repository", "/", "foo"]);

  assert_eq!(tree.texts("stamp").len(), 2);

  assert_eq!(tree.transcript(), ["baz", "bar"]);
}
