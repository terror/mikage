use super::*;

#[test]
fn errors() {
  #[track_caller]
  fn case(server: &Server, args: &[&str], expected: &str) {
    server.cli("run").args(args).stderr(expected).failure();
  }

  let server = Server::new();

  case(
    &server,
    &["--harness", "nope", "foo"],
    "error: server error: harness `nope` not found\n",
  );

  case(&server, &[" "], "error: server error: prompt is empty\n");

  assert_eq!(server.thread(&["list"]), "");
}

#[test]
fn interrupt() {
  let server = Server::new();

  let mut child = server.cli("run").args(["ask"]).spawn();

  let mut stdout = child.stdout.take().unwrap();

  let mut output = Vec::new();

  while !output.ends_with(b"choice (blank to decline): ") {
    let mut byte = [0];
    stdout.read_exact(&mut byte).unwrap();
    output.push(byte[0]);
  }

  assert!(
    Command::new("kill")
      .args(["-INT", &child.id().to_string()])
      .status()
      .unwrap()
      .success()
  );

  stdout.read_to_end(&mut output).unwrap();

  assert!(child.wait().unwrap().success());

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  assert_eq!(
    String::from_utf8(output).unwrap(),
    format!(
      "ask\nbar\n  1. Allow\n  2. Reject\nchoice (blank to decline): \nCancelled: {}\n",
      server.worktree(thread).display(),
    ),
  );
}

#[test]
fn run() {
  let server = Server::new();

  let output = server.cli("run").args(["baz"]).success();

  let list = server.thread(&["list"]);

  let thread = list.split_whitespace().next().unwrap();

  assert_eq!(
    output,
    format!("bar\nEndTurn: {}\n", server.worktree(thread).display()),
  );

  assert_eq!(list, format!("{thread}  idle     baz\n"));
}
