use super::*;

#[test]
fn restart() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  server.restart();

  server.thread(&["send", &thread, "qux"]);

  server.thread(&["watch", &thread]);

  assert_eq!(
    server.thread(&["show", &thread]),
    format!(
      "foo\n{}\n\n> baz\nbar\n[EndTurn]\n\n> qux\nbar\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );
}
