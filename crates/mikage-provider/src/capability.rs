#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Capability {
  AudioPrompts,
  EmbeddedContext,
  ImagePrompts,
  ListSessions,
  LoadSession,
  McpHttp,
  McpSse,
}
