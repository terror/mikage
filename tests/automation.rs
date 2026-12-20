use super::*;

#[test]
fn automation() {
  let server = Server::new();

  let automation = |args: &[&str]| {
    server.mikage(
      &["automation", "--server", &server.address]
        .into_iter()
        .chain(args.iter().copied())
        .collect::<Vec<&str>>(),
    )
  };

  let id = automation(&["add", "--every", "60", "--title", "foo", "bar"])
    .trim()
    .to_owned();

  let mut listed =
    serde_json::from_str::<Value>(&automation(&["list", "--json"])).unwrap();

  assert!(listed[0]["next"].is_i64());

  listed[0]["next"] = Value::Null;

  assert_eq!(
    listed,
    json!([{
      "id": id,
      "next": null,
      "paused": false,
      "runs": [],
      "skipped": null,
      "spec": {
        "destination": {"type": "new-thread"},
        "harness": "claude-code",
        "project": listed[0]["spec"]["project"],
        "prompt": "bar",
        "schedule": {"type": "interval", "minutes": 60},
        "title": "foo",
      },
    }]),
  );

  let thread = automation(&["run", &id]).trim().to_owned();

  assert_eq!(
    server.show(&thread, "[EndTurn]"),
    format!(
      "foo\n{}\n\n> bar\nbar\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );

  automation(&["pause", &id]);

  assert_eq!(
    automation(&["list"]),
    format!("{id}  paused  -                         every 60 minutes  foo\n"),
  );

  assert_eq!(
    server.failure(&["automation", "--server", &server.address, "pause", &id]),
    format!("error: server error: automation `{id}` is already paused\n"),
  );

  automation(&["resume", &id]);

  assert_eq!(
    serde_json::from_str::<Value>(&automation(&["list", "--json"])).unwrap()[0]
      ["paused"],
    false,
  );

  automation(&["remove", &id]);

  assert_eq!(automation(&["list"]), "");
}
