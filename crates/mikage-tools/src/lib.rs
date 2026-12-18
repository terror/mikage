use {
  mikage_mcp::{BoxFuture, Caller, Registry, Tool},
  mikage_protocol::{Item, RunState, State, ThreadState},
  rmcp::{
    model::{CallToolResult, ContentBlock, JsonObject, ToolAnnotations},
    schemars::{self, JsonSchema},
  },
  serde::{Deserialize, Serialize},
  std::sync::Arc,
  tokio::sync::watch,
};

pub use self::list_threads::ListThreads;

mod list_threads;

pub fn registry(state: watch::Receiver<State>) -> Registry {
  Registry::default().register(Arc::new(ListThreads(state)))
}
