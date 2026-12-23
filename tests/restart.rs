use super::*;

#[test]
fn full_disk() {
  let mut server = Server::new();

  let thread = server.open("foo");

  server.cap(4096);

  let title = "a".repeat(1 << 16);

  let error = (0..64)
    .find_map(|_| {
      let output = server
        .cli("thread")
        .arg("rename")
        .arg(&thread)
        .arg(&title)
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

  let held = server.repository.with_file_name("held");

  let holders = Process::fifo(&held);

  let thread = server.open("foo");

  server.send(thread, &format!("hang {}", held.display()));

  let holders = holders.line("hang");

  server.restart();

  holders.success();
}

#[test]
fn restart() {
  let mut server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));

  server.restart();

  let run = server.send(thread, "echo");

  let instructions = mikage_tools::instructions(Exposure::Direct);

  let echo = formatdoc! {"
    {instructions} This conversation continues from an earlier session that could \
    not be resumed. The conversation so far:

    User: baz

    Assistant: bar

    Continue from here. echo"
  };

  server.wait(run, &Turn::completed(&echo));

  server.shows(
    thread,
    "foo",
    &format!("> baz\nbar\n[EndTurn]\n\n> echo\n{echo}\n[EndTurn]\n"),
  );

  let run = server
    .cli("thread")
    .arg("send")
    .arg(&thread)
    .args(["echo", "--fresh"])
    .read()
    .trim()
    .parse::<RunId>()
    .unwrap();

  server.wait(run, &Turn::completed(&format!("{instructions} echo")));
}

#[test]
fn restart_mid_approval() {
  let mut server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "ask");

  server.wait(run, &Turn::running("ask").asks("bar"));

  server.restart();

  server.wait(run, &Turn::failed("ask", "server restarted"));

  server.shows(thread, "foo", "> ask\nask\n[failed: server restarted]\n");

  let run = server.send(thread, "baz");

  server.wait(run, &Turn::completed("bar"));
}

#[test]
fn tools() {
  let mut server = Server::new();

  let thread = server.open("foo");

  let wait = server.send(thread, "wait");

  server.wait(wait, &Turn::running("wait"));

  let mcp = server.send(thread, "mcp list_threads");

  server.restart();

  let threads = json!({
    "threads": [{
      "harness": "claude-code",
      "last_message": "wait",
      "status": "working",
      "thread_id": thread,
      "title": "foo",
    }],
  });

  server.wait(mcp, &Turn::completed(&threads.to_string()));

  server.shows(
    thread, "foo",
    &format!(
      "> wait\nwait\n[failed: server restarted]\n\n> mcp list_threads\n{threads}\n[EndTurn]\n",
    ),
  );
}

#[test]
fn watch() {
  let mut server = Server::new();

  let thread = server.open("foo");

  let run = server.send(thread, "wait");

  server.wait(run, &Turn::running("wait"));

  let watch = server
    .cli("thread")
    .args(["watch", "--json"])
    .arg(&thread)
    .spawn()
    .line("{");

  server.restart();

  let events = watch
    .finish()
    .lines()
    .map(|line| scrub(serde_json::from_str(line).unwrap(), &["at", "sequence"]))
    .filter(|event| event["event"]["type"] != "harness-probed")
    .collect::<Vec<Value>>();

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
