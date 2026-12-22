use super::*;

#[test]
fn mcp() {
  let server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "mcp list_threads");

  let threads = json!({
    "threads": [{
      "harness": "claude-code",
      "status": "working",
      "thread_id": thread,
      "title": "foo",
    }],
  });

  server.wait(run, &Turn::completed(&threads.to_string()));

  server.shows(
    thread,
    "foo",
    &format!("> mcp list_threads\n{threads}\n[EndTurn]\n"),
  );
}
