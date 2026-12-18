use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Capabilities(pub(crate) BTreeSet<Capability>);

impl Capabilities {
  pub fn contains(&self, capability: Capability) -> bool {
    self.0.contains(&capability)
  }
}

impl From<&v1::AgentCapabilities> for Capabilities {
  fn from(capabilities: &v1::AgentCapabilities) -> Self {
    let prompt = &capabilities.prompt_capabilities;

    let mcp = &capabilities.mcp_capabilities;

    Self(
      [
        (Capability::AudioPrompts, prompt.audio),
        (Capability::EmbeddedContext, prompt.embedded_context),
        (Capability::ImagePrompts, prompt.image),
        (
          Capability::ListSessions,
          capabilities.session_capabilities.list.is_some(),
        ),
        (Capability::LoadSession, capabilities.load_session),
        (Capability::McpHttp, mcp.http),
        (Capability::McpSse, mcp.sse),
      ]
      .into_iter()
      .filter_map(|(capability, supported)| supported.then_some(capability))
      .collect(),
    )
  }
}
