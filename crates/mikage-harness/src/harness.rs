use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Harness {
  pub args: Vec<String>,
  pub name: HarnessName,
  pub program: String,
}

impl Harness {
  pub fn builtin(name: &HarnessName) -> Option<Self> {
    Self::builtins()
      .into_iter()
      .find(|harness| harness.name == *name)
  }

  pub fn builtins() -> Vec<Self> {
    vec![
      Self::npx("claude-code", "@agentclientprotocol/claude-agent-acp"),
      Self::npx("codex", "@agentclientprotocol/codex-acp"),
    ]
  }

  pub async fn connect(&self, stderr: impl Into<Stdio>) -> Result<Connection> {
    let agent = Agent::spawn(&self.program, &self.args, stderr)?;

    let response = agent
      .client
      .request(v1::InitializeRequest::new(ProtocolVersion::V1).client_info(
        v1::Implementation::new("mikage", env!("CARGO_PKG_VERSION")),
      ))
      .await?;

    ensure! {
      response.protocol_version == ProtocolVersion::V1,
      error::UnsupportedProtocolVersion {
        actual: response.protocol_version,
      },
    }

    Ok(Connection {
      agent,
      capabilities: Capabilities::from(&response.agent_capabilities),
    })
  }

  fn npx(name: &str, package: &str) -> Self {
    Self {
      args: vec!["-y".into(), package.into()],
      name: name.parse().unwrap(),
      program: "npx".into(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn fake(result: &str) -> Harness {
    Harness {
      args: vec![
        "-c".into(),
        format!(
          r#"read line && echo '{{"jsonrpc":"2.0","id":0,"result":{result}}}' && cat"#
        ),
      ],
      name: "foo".parse().unwrap(),
      program: "sh".into(),
    }
  }

  #[test]
  fn builtin() {
    assert_eq!(
      Harness::builtin(&"codex".parse().unwrap()).unwrap(),
      Harness {
        args: vec!["-y".into(), "@agentclientprotocol/codex-acp".into()],
        name: "codex".parse().unwrap(),
        program: "npx".into(),
      },
    );
  }

  #[tokio::test]
  async fn connect() {
    let connection = fake(
      r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"promptCapabilities":{"image":true}}}"#,
    )
    .connect(Stdio::null())
    .await
    .unwrap();

    assert_eq!(
      connection.capabilities,
      Capabilities([Capability::ImagePrompts, Capability::LoadSession].into()),
    );
  }

  #[tokio::test]
  async fn unsupported_protocol_version() {
    assert_eq!(
      fake(r#"{"protocolVersion":0}"#)
        .connect(Stdio::null())
        .await
        .err()
        .unwrap()
        .to_string(),
      "unsupported protocol version `0`",
    );
  }
}
