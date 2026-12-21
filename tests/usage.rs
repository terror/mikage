use super::*;

#[test]
fn usage() {
  let server = Server::new();

  server.cli("run").args(["usage 0.5"]).success();

  server
    .cli("run")
    .args(["--harness", "codex", "usage"])
    .success();

  assert_eq!(
    server.cli("usage").success(),
    "claude-code  foo  30  0.50 USD\ncodex  foo  30  -\n",
  );
}
