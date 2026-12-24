use super::*;

#[test]
fn approvals() {
  let server = Server::new();

  let approval = "\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): ";

  let run = server
    .cli("run")
    .arg("ask foo")
    .spawn()
    .reads(&format!("ask{approval}foo"))
    .write("1\n1\n");

  let thread = server.only_thread();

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

  server.lists("");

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
    .arg("ask")
    .spawn()
    .reads("ask\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): ");

  let thread = server.only_thread();

  run
    .signal("INT")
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

  let output = server.cli("run").arg("baz").read();

  let thread = server.only_thread();

  assert_eq!(
    output,
    format!("bar\nEndTurn: {}\n", server.worktree(thread).display()),
  );

  server.lists(&format!("{thread}  idle     baz\n"));
}

#[test]
fn settled() {
  let server = Server::new();

  let run = server
    .cli("run")
    .arg("ask")
    .spawn()
    .reads("ask\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): ")
    .signal("STOP");

  let thread = server.only_thread();

  server
    .cli("thread")
    .arg("approve")
    .arg(&thread)
    .arg("allow")
    .success();

  server.wait(server.last_run(thread), &Turn::completed("ask"));

  run
    .write("1\n")
    .signal("INT")
    .signal("CONT")
    .reads(&format!(
      "\nEndTurn: {}\n",
      server.worktree(thread).display(),
    ))
    .success();
}
