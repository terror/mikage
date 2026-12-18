use super::*;

#[derive(Parser)]
pub(crate) struct McpBridge {}

impl McpBridge {
  pub(crate) async fn run(self) -> Result {
    mikage_mcp::bridge(
      &Self::var("MIKAGE_MCP_URL")?,
      &Self::var("MIKAGE_MCP_TOKEN")?,
      tokio::io::stdin(),
      tokio::io::stdout(),
    )
    .await?;

    Ok(())
  }

  fn var(name: &'static str) -> Result<String> {
    env::var(name).ok().context(error::McpEnvironment { name })
  }
}
