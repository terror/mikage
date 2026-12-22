use super::*;

#[test]
fn usage() {
  let server = Server::new();

  server.cli("run").args(["usage 0.5"]).read();

  server
    .cli("run")
    .args(["--harness", "codex", "usage"])
    .read();

  server
    .cli("usage")
    .stdout("claude-code  foo  30  0.50 USD\ncodex  foo  30  -\n")
    .success();
}
