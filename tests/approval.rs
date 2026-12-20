use super::*;

#[test]
fn approve() {
  #[track_caller]
  fn case(server: &Server, option: &str, stop: &str) {
    let thread = server.new_thread("foo");

    server.thread(&["send", &thread, "ask"]);

    server.show(&thread, "? bar: allow, reject");

    server.thread(&["approve", &thread, option]);

    server.assert_show(&thread, &format!("> ask\nask\n[{stop}]\n"));

    server
      .cli("thread")
      .args(["approve", &thread, option])
      .stderr(format!(
        "error: thread `{thread}` has no pending approval\n"
      ))
      .failure();
  }

  let server = Server::new();

  case(&server, "allow", "EndTurn");

  case(&server, "reject", "Refusal");
}
