use super::*;

#[test]
fn approve() {
  #[track_caller]
  fn case(server: &Server, option: &str, stop: StopReason) {
    let thread = server.open("foo");

    let run = server.send(thread, "ask");

    server.wait(run, &Turn::running("ask").asks("bar"));

    let approve =
      || server.cli("thread").arg("approve").arg(&thread).arg(option);

    approve().success();

    server.wait(run, &Turn::stopped("ask", stop));

    server.shows(thread, "foo", &format!("> ask\nask\n[{stop:?}]\n"));

    approve()
      .stderr(format!(
        "error: thread `{thread}` has no pending approval\n"
      ))
      .failure();
  }

  let server = Server::new();

  case(&server, "allow", StopReason::EndTurn);

  case(&server, "reject", StopReason::Refusal);
}
