use super::*;

#[test]
fn automation() {
  let server = Server::new();

  let automation = |args: &[&str]| server.cli("automation").args(args);

  let id = automation(&["add", "--every", "60", "--title", "foo", "bar"])
    .success()
    .trim()
    .to_owned();

  let listed = scrub(automation(&["list", "--json"]).json(), &["next"]);

  assert_eq!(
    listed,
    json!([{
      "id": id,
      "next": null,
      "paused": false,
      "runs": [],
      "skipped": null,
      "spec": {
        "config": {},
        "destination": {"type": "new-thread"},
        "harness": "claude-code",
        "project": listed[0]["spec"]["project"],
        "prompt": "bar",
        "schedule": {"type": "interval", "minutes": 60},
        "title": "foo",
      },
    }]),
  );

  automation(&["edit", &id, "--cron", "0 9 * * 1-5", "--title", "baz"])
    .success();

  assert_eq!(
    automation(&["list", "--json"]).json()[0]["spec"],
    json!({
      "config": {},
      "destination": {"type": "new-thread"},
      "harness": "claude-code",
      "project": listed[0]["spec"]["project"],
      "prompt": "bar",
      "schedule": {"type": "cron", "expression": "0 9 * * 1-5"},
      "title": "baz",
    }),
  );

  let thread = automation(&["run", &id]).success().trim().to_owned();

  assert_eq!(
    server.show(&thread, "[EndTurn]"),
    format!(
      "baz\n{}\n\n> bar\nbar\n[EndTurn]\n",
      server.worktree(&thread).display(),
    ),
  );

  automation(&["pause", &id]).success();

  automation(&["list"])
    .stdout(format!(
      "{id}  paused  -                         cron 0 9 * * 1-5  baz\n"
    ))
    .success();

  automation(&["pause", &id])
    .stderr(format!(
      "error: server error: automation `{id}` is already paused\n"
    ))
    .failure();

  automation(&["resume", &id]).success();

  assert_eq!(automation(&["list", "--json"]).json()[0]["paused"], false);

  automation(&["remove", &id]).success();

  automation(&["list"]).stdout("").success();
}
