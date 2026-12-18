use {
  super::*,
  mikage_protocol::Exposure,
  mikage_provider::{DriverKind, Instructions},
  mikage_provider_acp::Acp,
  std::collections::BTreeMap,
  tempfile::TempDir,
};

pub struct Fixture {
  _dir: TempDir,
  pub data: Utf8PathBuf,
  pub orchestrator: Orchestrator,
  pub repository: Utf8PathBuf,
}

impl Default for Fixture {
  fn default() -> Self {
    let dir = TempDir::new().unwrap();

    let root =
      Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

    let repository = root.join("repository");

    std::fs::create_dir(&repository).unwrap();

    for args in [
      &["init", "-q"][..],
      &[
        "-c",
        "user.name=foo",
        "-c",
        "user.email=foo@bar",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "foo",
      ],
    ] {
      assert!(
        std::process::Command::new("git")
          .arg("-C")
          .arg(&repository)
          .args(args)
          .status()
          .unwrap()
          .success()
      );
    }

    let script = r#"
      echo foo >&2
      read line
      echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
      read line
      echo '{"jsonrpc":"2.0","id":1,"result":{"sessionId":"foo"}}'
      read line
      echo '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"hello"}}}}'
      echo '{"jsonrpc":"2.0","id":"bar","method":"session/request_permission","params":{"sessionId":"foo","toolCall":{"toolCallId":"baz","title":"qux"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
      read line
      case "$line" in
        *'"optionId":"allow"'*) reason=end_turn ;;
        *) reason=refusal ;;
      esac
      echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"$reason\"}}"
      cat
    "#;

    let cancel = r#"
      read line
      echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
      read line
      echo '{"jsonrpc":"2.0","id":1,"result":{"sessionId":"foo"}}'
      read line
      read line
      case "$line" in
        *'"session/cancel"'*) reason=cancelled ;;
        *) reason=refusal ;;
      esac
      echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"$reason\"}}"
      cat
    "#;

    let expire = r#"
      read line
      echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
      read line
      echo '{"jsonrpc":"2.0","id":1,"result":{"sessionId":"foo"}}'
      read line
      echo '{"jsonrpc":"2.0","id":"bar","method":"session/request_permission","params":{"sessionId":"foo","toolCall":{"toolCallId":"baz","title":"qux"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
      echo '{"jsonrpc":"2.0","id":2,"result":{"stopReason":"end_turn"}}'
      cat
    "#;

    let config = r#"
      option() {
        printf '[{"id":"foo","name":"bar","type":"select","currentValue":"%s","options":[{"value":"foo","name":"Foo"},{"value":"baz","name":"Baz"}]}]' "$1"
      }
      read line
      echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
      read line
      echo "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"foo\",\"configOptions\":$(option foo)}}"
      read line
      echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"configOptions\":$(option baz)}}"
      cat
    "#;

    let echo = r#"
      read line
      echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
      read line
      echo '{"jsonrpc":"2.0","id":1,"result":{"sessionId":"foo"}}'
      while read line; do
        case "$line" in
          *'"session/prompt"'*)
            id=$(printf '%s' "$line" | sed 's/^{"jsonrpc":"2.0","id":\([0-9]*\).*/\1/')
            echo '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"bar"}}}}'
            echo "{\"jsonrpc\":\"2.0\",\"id\":$id,\"result\":{\"stopReason\":\"end_turn\"}}"
            ;;
        esac
      done
    "#;

    let auth = r#"
      read line
      echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
      read line
      echo '{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"Authentication required"}}'
      cat
    "#;

    let data = root.join("data");

    let orchestrator = Orchestrator::open(
      &data,
      Acp,
      vec![
        Harness {
          args: vec!["-c".into(), script.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "foo".parse().unwrap(),
          program: "sh".into(),
        },
        Harness {
          args: vec!["-c".into(), cancel.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "bar".parse().unwrap(),
          program: "sh".into(),
        },
        Harness {
          args: vec!["-c".into(), config.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "config".parse().unwrap(),
          program: "sh".into(),
        },
        Harness {
          args: vec!["-c".into(), expire.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "expire".parse().unwrap(),
          program: "sh".into(),
        },
        Harness {
          args: vec!["-c".into(), echo.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "echo".parse().unwrap(),
          program: "sh".into(),
        },
        Harness {
          args: vec!["-c".into(), auth.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "auth".parse().unwrap(),
          program: "sh".into(),
        },
      ],
    )
    .unwrap();

    Self {
      _dir: dir,
      orchestrator,
      data,
      repository,
    }
  }
}
