use super::*;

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
