use super::*;

#[test]
fn approve() {
  #[track_caller]
  fn case(server: &Server, option: &str, stop: &str) {
    let thread = server.thread(&["new", "foo"]).trim().to_owned();

    server.thread(&["send", &thread, "ask"]);

    server.show(&thread, "? bar: allow, reject");

    server.thread(&["approve", &thread, option]);

    assert_eq!(
      server.show(&thread, &format!("[{stop}]")),
      format!(
        "foo\n{}\n\n> ask\nask\n[{stop}]\n",
        server.worktree(&thread).display(),
      ),
    );

    assert_eq!(
      server.thread_failure(&["approve", &thread, option]),
      format!("error: thread `{thread}` has no pending approval\n"),
    );
  }

  let server = Server::new();

  case(&server, "allow", "EndTurn");

  case(&server, "reject", "Refusal");
}
