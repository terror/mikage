use super::*;

#[test]
fn mcp() {
  let server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "mcp list_threads"]);

  server.assert_show(
    &thread,
    &format!(
      "> mcp list_threads\n{}\n[EndTurn]\n",
      json!({
        "threads": [{
          "harness": "claude-code",
          "status": "working",
          "thread_id": thread,
          "title": "foo",
        }],
      }),
    ),
  );
}
