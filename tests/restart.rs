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

#[test]
fn watch() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let run = server.thread(&["send", &thread, "hold"]).trim().to_owned();

  server.until(&thread, "> hold\nbar\n[running]\n");

  let mut watch = server.spawn(&["watch", "--json", &thread]);

  let mut lines = BufReader::new(watch.stdout.take().unwrap()).lines();

  lines.next().unwrap().unwrap();

  server.restart();

  let events = lines
    .map(|line| {
      let mut event = serde_json::from_str::<Value>(&line.unwrap()).unwrap();
      event.as_object_mut().unwrap().remove("at").unwrap();
      event
    })
    .collect::<Vec<Value>>();

  assert!(watch.wait().unwrap().success());

  assert_eq!(
    events,
    [json!({
      "event": {
        "id": run,
        "message": "server restarted",
        "type": "run-failed",
      },
      "sequence": 11,
      "type": "event",
    })],
  );
}
