use {
  base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD},
  http::{Request, Response, StatusCode, header},
  http_body_util::{BodyExt, Full, combinators::BoxBody},
  hyper::body::{Bytes, Incoming},
  hyper_util::rt::{TokioIo, TokioTimer},
  mikage_protocol::{
    ErrorChain, Exposure, HEARTBEAT, HarnessName, ProjectId, SessionId,
    ThreadId,
  },
  rmcp::{
    ErrorData, RoleClient, RoleServer, ServerHandler, ServiceExt,
    model::{
      CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock,
      JsonObject, ListToolsResult, PaginatedRequestParams, ServerCapabilities,
      ServerConfig, ToolAnnotations,
    },
    schemars::JsonSchema,
    service::{RequestContext, RunningService},
    transport::{
      StreamableHttpClientTransport,
      streamable_http_client::StreamableHttpClientTransportConfig,
      streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService,
        session::never::NeverSessionManager,
      },
    },
  },
  serde::{Serialize, de::DeserializeOwned},
  serde_json::{Value, json},
  sha2::{Digest, Sha256},
  snafu::{ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, HashMap},
    convert::Infallible,
    future::Future,
    io,
    net::SocketAddr,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
  },
  tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpListener,
    task::JoinHandle,
  },
};

pub use self::{
  bridge::bridge, caller::Caller, credentials::Credentials, error::Error,
  handler::Handler, listener::Listener, registry::Registry, tool::Tool,
  typed_tool::TypedTool,
};

#[cfg(test)]
use self::testing::{Fake, caller};

mod bridge;
mod caller;
mod credentials;
mod error;
mod handler;
mod listener;
mod registry;
#[cfg(test)]
mod testing;
mod tool;
mod typed_tool;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;
