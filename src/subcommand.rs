use super::*;

mod automation;
mod config;
mod mcp_bridge;
mod run;
mod serve;
mod thread;

#[derive(Parser)]
pub(crate) enum Subcommand {
  #[command(about = "Manage automations", name = "automation")]
  Automation(automation::Automations),
  #[command(about = "Read and change settings", name = "config")]
  Config(config::Config),
  #[command(about = "Proxy the mikage MCP server over standard I/O")]
  McpBridge(mcp_bridge::McpBridge),
  #[command(about = "Run a prompt in a new thread")]
  Run(run::Run),
  #[command(about = "Serve the control plane over WebSocket")]
  Serve(serve::Serve),
  #[command(about = "Manage threads", name = "thread")]
  Thread(thread::Threads),
}

impl Subcommand {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    match self {
      Self::Automation(automations) => automations.run(data).await,
      Self::Config(config) => config.run(data).await,
      Self::McpBridge(bridge) => bridge.run().await,
      Self::Run(run) => run.run(data).await,
      Self::Serve(serve) => serve.run(data).await,
      Self::Thread(threads) => threads.run(data).await,
    }
  }
}

fn json(value: &impl Serialize) {
  println!("{}", serde_json::to_string(value).unwrap());
}
