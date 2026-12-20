use super::*;

#[test]
fn mcp() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "mcp list_threads"]);

  assert_eq!(
    server.show(&thread, "[EndTurn]"),
    format!(
      "foo\n{}\n\n> mcp list_threads\n{}\n[EndTurn]\n",
      server.worktree(&thread).display(),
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
