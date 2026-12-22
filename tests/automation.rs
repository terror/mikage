use super::*;

#[test]
fn automation() {
  let server = Server::new();

  let automation = |args: &[&str]| server.cli("automation").args(args);

  let id = automation(&["add", "--every", "60", "--title", "foo", "bar"])
    .read()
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
        "harness": "claude-code",
        "project": listed[0]["spec"]["project"],
        "prompt": "bar",
        "schedule": {"type": "interval", "minutes": 60},
        "title": "foo",
      },
      "thread": null,
    }]),
  );

  automation(&["edit", &id, "--cron", "0 9 * * 1-5", "--title", "baz"])
    .success();

  assert_eq!(
    automation(&["list", "--json"]).json()[0]["spec"],
    json!({
      "config": {},
      "harness": "claude-code",
      "project": listed[0]["spec"]["project"],
      "prompt": "bar",
      "schedule": {"type": "cron", "expression": "0 9 * * 1-5"},
      "title": "baz",
    }),
  );

  let thread = automation(&["run", &id])
    .read()
    .trim()
    .parse::<ThreadId>()
    .unwrap();

  server.wait(server.last_run(thread), &Turn::completed("bar"));

  server.shows(thread, "baz", "> bar\nbar\n[EndTurn]\n");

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

  automation(&["list"]).success();

  let scratch = automation(&["add", "--no-project", "--every", "60", "bar"])
    .read()
    .trim()
    .to_owned();

  let project =
    automation(&["list", "--json"]).json()[0]["spec"]["project"].clone();

  assert_ne!(project, listed[0]["spec"]["project"]);

  let thread = automation(&["run", &scratch])
    .read()
    .trim()
    .parse::<ThreadId>()
    .unwrap();

  server.wait(server.last_run(thread), &Turn::completed("bar"));

  server.shows(thread, "bar", "> bar\nbar\n[EndTurn]\n");

  assert_eq!(
    server
      .cli("thread")
      .args(["list", "--json"])
      .json()
      .as_array()
      .unwrap()
      .iter()
      .find(|listed| listed["id"] == json!(thread))
      .unwrap()["project"],
    project,
  );
}
