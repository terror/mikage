use super::*;

#[test]
fn approvals() {
  let server = Server::new();

  let mut child = server.cli("run").args(["ask foo"]).spawn();

  let mut stdout = child.stdout.take().unwrap();

  let mut output = read_until(&mut stdout, "foo");

  child.stdin.take().unwrap().write_all(b"1\n1\n").unwrap();

  stdout.read_to_string(&mut output).unwrap();

  assert!(child.wait().unwrap().success());

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  let approval = "\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): ";

  assert_eq!(
    output,
    format!(
      "ask{approval}foo{approval}\nEndTurn: {}\n",
      server.worktree(thread).display(),
    ),
  );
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

  let mut child = server.cli("run").args(["ask"]).spawn();

  let mut stdout = child.stdout.take().unwrap();

  let mut output = read_until(&mut stdout, "choice (blank to decline): ");

  assert!(
    Command::new("kill")
      .args(["-INT", &child.id().to_string()])
      .status()
      .unwrap()
      .success()
  );

  stdout.read_to_string(&mut output).unwrap();

  assert!(child.wait().unwrap().success());

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  assert_eq!(
    output,
    format!(
      "ask\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): \nCancelled: {}\n",
      server.worktree(thread).display(),
    ),
  );
}

fn read_until(stdout: &mut impl Read, end: &str) -> String {
  let mut output = Vec::new();

  while !output.ends_with(end.as_bytes()) {
    let mut byte = [0];
    stdout.read_exact(&mut byte).unwrap();
    output.push(byte[0]);
  }

  String::from_utf8(output).unwrap()
}

#[test]
fn run() {
  let server = Server::new();

  server
    .cli("config")
    .args(["set", "text.titles", "false"])
    .success();

  let output = server.cli("run").args(["baz"]).success();

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  assert_eq!(
    output,
    format!("bar\nEndTurn: {}\n", server.worktree(thread).display()),
  );

  assert_eq!(list, format!("{thread}  idle     baz\n"));
}
