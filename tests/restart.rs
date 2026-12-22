use super::*;

#[test]
fn full_disk() {
  let mut server = Server::new();

  let thread = server.new_thread("foo");

  server.cap(4096);

  let title = "a".repeat(1 << 16);

  let error = (0..64)
    .find_map(|_| {
      let output = server
        .cli("thread")
        .args(["rename", &thread, &title])
        .output();
      (!output.status.success())
        .then(|| String::from_utf8(output.stderr).unwrap())
    })
    .unwrap();

  assert_eq!(
    error,
    "error: server error: failed to access the database: I/O error: File too large (os error 27)\n",
  );

  assert_eq!(
    server.exit(),
    (
      Some(1),
      "error: the database can no longer be written: free some disk space or check the disk, then start mikage again".into(),
    ),
  );
}

#[test]
fn orphans() {
  let mut server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "hang"]);

  let pids = server.poll(|| {
    let show = server.thread(&["show", &thread]);

    show
      .lines()
      .find_map(|line| {
        line.strip_prefix("hang ").map(|pids| {
          pids.split(' ').map(str::to_owned).collect::<Vec<String>>()
        })
      })
      .ok_or(show)
  });

  assert_eq!(pids.len(), 2);

  assert!(pids.iter().all(|pid| Server::running(pid)));

  server.restart();

  server.poll(|| {
    (!pids.iter().any(|pid| Server::running(pid)))
      .then_some(())
      .ok_or(pids.join(" "))
  });
}

#[test]
fn restart() {
  let mut server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "baz"]);

  server.thread(&["watch", &thread]);

  server.restart();

  server.thread(&["send", &thread, "echo"]);

  server.thread(&["watch", &thread]);

  server.assert_show(
    &thread,
    indoc! {"
      > baz
      bar
      [EndTurn]

      > echo
      You are running inside mikage, which coordinates several coding agents \
      working on the same project. Use the mikage tools to delegate \
      self-contained work to other agents (delegate_task), check on threads \
      (list_threads, read_thread), message the thread that started you or \
      threads you started (send_message), cancel tasks you started \
      (cancel_task), archive, settle, snooze, wake or delete threads \
      (triage_thread), list projects or remove one (list_projects, \
      remove_project), fork a thread from one of its responses (fork_thread), \
      commit this thread's changes or open a pull request \
      for them (commit_changes, create_pull_request), schedule prompts to \
      run later or on a repeat \
      (create_automation, list_automations, update_automation), and read or \
      change mikage's settings, including adding, turning on and configuring \
      harnesses (list_settings, configure_settings). When a delegated task finishes, \
      its result arrives in this thread as a new message, so keep working or \
      end your turn instead of polling. This conversation continues from an earlier session that could \
      not be resumed. The conversation so far:

      User: baz

      Assistant: bar

      Continue from here. echo
      [EndTurn]
    "},
  );
}

#[test]
fn restart_mid_approval() {
  let mut server = Server::new();

  let thread = server.new_thread("foo");

  server.thread(&["send", &thread, "ask"]);

  server.show(&thread, "? bar: allow, reject");

  server.restart();

  server.assert_show(&thread, "> ask\nask\n[failed: server restarted]\n");

  server.thread(&["send", &thread, "baz"]);

  server.show(&thread, "> baz\nbar\n[EndTurn]");
}

#[test]
fn watch() {
  let mut server = Server::new();

  let thread = server.new_thread("foo");

  let run = server.thread(&["send", &thread, "wait"]).trim().to_owned();

  server.show(&thread, "> wait\nwait\n[running]");

  let mut watch = server
    .cli("thread")
    .args(["watch", "--json", &thread])
    .spawn();

  let mut lines = BufReader::new(watch.stdout.take().unwrap()).lines();

  lines.next().unwrap().unwrap();

  server.restart();

  let events = lines
    .map(|line| {
      scrub(
        serde_json::from_str(&line.unwrap()).unwrap(),
        &["at", "sequence"],
      )
    })
    .filter(|event| event["event"]["type"] != "harness-probed")
    .collect::<Vec<Value>>();

  assert!(watch.wait().unwrap().success());

  assert_eq!(
    events,
    [json!({
      "at": null,
      "event": {
        "id": run,
        "message": "server restarted",
        "type": "run-failed",
      },
      "sequence": null,
      "type": "event",
    })],
  );
}
