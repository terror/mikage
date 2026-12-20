use super::*;

#[test]
fn orphans() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "hang"]);

  let pids = server.poll(|| {
    server.thread(&["show", &thread]).lines().find_map(|line| {
      line
        .strip_prefix("hang ")
        .map(|pids| pids.split(' ').map(str::to_owned).collect::<Vec<String>>())
    })
  });

  assert_eq!(pids.len(), 2);

  assert!(pids.iter().all(|pid| Server::running(pid)));

  server.restart();

  server.poll(|| (!pids.iter().any(|pid| Server::running(pid))).then_some(()));
}

#[test]
fn restart() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  server.restart();

  server.thread(&["send", &thread, "echo"]);

  server.thread(&["watch", &thread]);

  assert_eq!(
    server.thread(&["show", &thread]),
    formatdoc! {"
      foo
      {}

      > baz
      bar
      [EndTurn]

      > echo
      You are running inside mikage, which coordinates several coding agents \
      working on the same project. Use the mikage tools to delegate \
      self-contained work to other agents (delegate_task), check on threads \
      (list_threads, read_thread), message the thread that started you or \
      threads you started (send_message), cancel tasks you started \
      (cancel_task), and schedule prompts to run later or on a repeat \
      (create_automation, list_automations, update_automation). When a delegated task finishes, \
      its result arrives in this thread as a new message, so keep working or \
      end your turn instead of polling. This conversation continues from an earlier session that could \
      not be resumed. The conversation so far:

      User: baz

      Assistant: bar

      Continue from here. echo
      [EndTurn]
    ", server.worktree(&thread).display()},
  );
}

#[test]
fn restart_mid_approval() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  server.thread(&["send", &thread, "ask"]);

  server.show(&thread, "? bar: allow, reject");

  server.restart();

  assert_eq!(
    server.thread(&["show", &thread]),
    format!(
      "foo\n{}\n\n> ask\nask\n[failed: server restarted]\n",
      server.worktree(&thread).display(),
    ),
  );

  server.thread(&["send", &thread, "baz"]);

  server.show(&thread, "> baz\nbar\n[EndTurn]");
}

#[test]
fn watch() {
  let mut server = Server::new();

  let thread = server.thread(&["new", "foo"]).trim().to_owned();

  let run = server.thread(&["send", &thread, "wait"]).trim().to_owned();

  server.show(&thread, "> wait\nwait\n[running]");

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
      "sequence": 26,
      "type": "event",
    })],
  );
}
