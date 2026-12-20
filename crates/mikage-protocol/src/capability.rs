use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Capability {
  AudioPrompts,
  Configure,
  EmbeddedContext,
  ImagePrompts,
  ListSessions,
  LoadSession,
  McpHttp,
  McpSse,
  Steer,
}
