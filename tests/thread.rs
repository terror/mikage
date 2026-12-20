use super::*;

#[test]
fn cancel() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "wait"]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  running  foo\n")
  );

  server.thread(&["cancel", &thread]);

  assert_eq!(server.thread(&["watch", &thread]), "\n");

  assert_eq!(
    server.thread(&["show", &thread]),
    format!(
      "foo\n{}\n\n> wait\n[cancelled]\n",
      server.worktree(&thread).display()
    ),
  );
}

#[test]
fn lifecycle() {
  let server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  idle     foo\n")
  );

  server.thread(&["send", &thread, "baz"]);

  assert_eq!(server.thread(&["watch", &thread]), "bar\n");

  assert_eq!(
    server.thread(&["show", &thread]),
    format!(
      "foo\n{}\n\n> baz\nbar\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );

  server.thread(&["close", &thread]);

  assert_eq!(
    server.thread(&["list"]),
    format!("{thread}  closed   foo\n")
  );
}
