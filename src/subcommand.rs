use {self::server_arguments::ServerArguments, super::*};

mod automation;
mod cleanup;
mod config;
mod mcp_bridge;
mod project;
mod run;
mod serve;
mod server_arguments;
mod thread;
mod usage;

#[derive(Parser)]
pub(crate) enum Subcommand {
  #[command(about = "Manage automations", name = "automation")]
  Automation(automation::Automations),
  #[command(
    about = "Remove worktrees that the cleanup rules match and print what \
             happened, or list the old logs the next sweep removes"
  )]
  Cleanup(cleanup::Cleanup),
  #[command(about = "Read and change settings", name = "config")]
  Config(config::Config),
  #[command(
    about = "Proxy the mikage MCP server over standard I/O",
    name = Mcp::BRIDGE
  )]
  McpBridge(mcp_bridge::McpBridge),
  #[command(about = "Manage projects", name = "project")]
  Project(project::Projects),
  #[command(about = "Run a prompt in a new thread")]
  Run(run::Run),
  #[command(about = "Serve the control plane over WebSocket")]
  Serve(serve::Serve),
  #[command(about = "Manage threads", name = "thread")]
  Thread(thread::Threads),
  #[command(about = "Summarize harness-reported usage")]
  Usage(usage::Usage),
}

impl Subcommand {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    match self {
      Self::Automation(automations) => automations.run(data).await,
      Self::Cleanup(cleanup) => cleanup.run(data).await,
      Self::Config(config) => config.run(data).await,
      Self::McpBridge(bridge) => bridge.run().await,
      Self::Project(projects) => projects.run(data).await,
      Self::Run(run) => run.run(data).await,
      Self::Serve(serve) => serve.run(data).await,
      Self::Thread(threads) => threads.run(data).await,
      Self::Usage(usage) => usage.run(data).await,
    }
  }
}
