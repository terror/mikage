use super::*;

#[test]
fn approvals() {
  let server = Server::new();

  let approval = "\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): ";

  let run = server
    .cli("run")
    .args(["ask foo"])
    .spawn()
    .reads(&format!("ask{approval}foo"))
    .write("1\n1\n");

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  run
    .reads(&format!(
      "{approval}\nEndTurn: {}\n",
      server.worktree(thread).display(),
    ))
    .success();
}

#[test]
fn errors() {
  #[track_caller]
  fn case(server: &Server, args: &[&str], stdout: &str, stderr: &str) {
    server
      .cli("run")
      .args(args)
      .stdout(stdout)
      .stderr(stderr)
      .failure();
  }

  let server = Server::new();

  case(
    &server,
    &["--harness", "nope", "foo"],
    "",
    "error: server error: harness `nope` not found\n",
  );

  case(
    &server,
    &[" "],
    "",
    "error: server error: prompt is empty\n",
  );

  server
    .cli("config")
    .args(["set", "harness.codex.program", "/foo"])
    .success();

  case(
    &server,
    &["--harness", "codex", "foo"],
    "",
    "error: run failed: failed to open session with `codex`: failed to spawn agent `/foo`: No such file or directory (os error 2)\n",
  );

  assert_eq!(server.thread(&["list"]), "");

  case(
    &server,
    &["crash"],
    "bar\n",
    "error: run failed: session ended\n",
  );

  case(
    &server,
    &["fail"],
    "",
    "error: run failed: agent returned error for `session/prompt`: foo\n",
  );
}

#[test]
fn interrupt() {
  let server = Server::new();

  let run = server
    .cli("run")
    .args(["ask"])
    .spawn()
    .reads("ask\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): ");

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  run
    .interrupt()
    .reads(&format!(
      "\nCancelled: {}\n",
      server.worktree(thread).display(),
    ))
    .success();
}

#[test]
fn run() {
  let server = Server::new();

  server
    .cli("config")
    .args(["set", "text.titles", "false"])
    .success();

  let output = server.cli("run").args(["baz"]).read();

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  assert_eq!(
    output,
    format!("bar\nEndTurn: {}\n", server.worktree(thread).display()),
  );

  assert_eq!(list, format!("{thread}  idle     baz\n"));
}
