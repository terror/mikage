use {
  self::{
    backend::Backend,
    component::{
      activity::Activity, banner, button::Button, button_size::ButtonSize,
      button_variant::ButtonVariant, change::Change, composer, count::Count,
      elapsed::Elapsed, empty_state, header, inspector, send_state::SendState,
      sidebar, status::Status, step::Step, transcript, work_kind::WorkKind,
    },
    connection::Connection,
    error::Error,
    message::Message,
    selection::Selection,
    state::State,
    theme::{
      Theme, elevate::Elevate, motion, palette::Palette, radius, shadow, space,
      swatch::Swatch, syntax, typography,
    },
    timing::Timing,
    visibility::Visibility,
  },
  camino::{Utf8Path, Utf8PathBuf},
  mikage_client::{Client, Notification},
  mikage_protocol::{
    Approval, ApprovalId, ApprovalOption, ApprovalOptionKind, ApprovalResponse,
    ConfigOption, Event, FileChange, FileDiff, HarnessName, Item, Origin,
    PlanEntry, PlanStatus, ProjectId, Record, Run, RunId, RunState, SessionId,
    StopReason, Task, TaskId, TaskState, ThreadId, ToolCallStatus, ToolContent,
    ToolDetail, ToolKind, Transcript,
  },
  rune::{
    Align, Anim, App, AppSpec, Chrome, Color, Cx, Cycle, Easing, El, Family,
    FileDialogOptions, Icon, Key, KeyEvent, LineCap, Live, LoopSpec, PopupItem,
    PopupMenu, ScrollPos, ScrollSpec, Shadow, Shape, TextDecoration, TextEdit,
    TextStyle, Tx, Waker, auto_grow, canvas, col, el, hairline, icon, row,
    text, text_input,
  },
  rune_kit::{
    Kit, Markdown, MarkdownStyle, PaletteFocus, PaletteSeed,
    syntax::{Syntax, SyntaxTheme},
  },
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
    env,
    f32::consts::{FRAC_PI_2, PI},
    fmt::{self, Display, Formatter},
    fs::File,
    io, mem,
    net::{AddrParseError, SocketAddr},
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{self, Stdio},
    sync::{OnceLock, mpsc},
    time::{Duration, SystemTime, UNIX_EPOCH},
  },
  tokio::runtime::Handle,
};

mod backend;
mod component;
mod connection;
mod error;
mod logo;
mod message;
mod scene;
mod selection;
mod state;
mod theme;
mod timing;
mod view;
mod visibility;

type Attached = (Client, tokio::sync::mpsc::UnboundedReceiver<Notification>);

type Result<T = (), E = Error> = std::result::Result<T, E>;

const ADDRESS: &str = "127.0.0.1:7271";

const HARNESS: &str = "claude-code";

const ICON: &[u8] = include_bytes!("../assets/icon.png");

pub fn run() {
  if let Err(error) = rune::set_app_icon(ICON) {
    eprintln!("failed to set app icon: {error}");
  }

  App::new(AppSpec::<State> {
    min_size: Some((760.0, 520.0)),
    poll: Some(State::poll),
    scenes: &[
      ("approval", scene::approval),
      ("approval-held", scene::approval_held),
      ("demo", scene::demo),
      ("empty", scene::empty),
      ("failed", scene::failed),
      ("hero", scene::hero),
      ("inspector", scene::inspector),
      ("thinking", scene::thinking),
    ],
    setup: Some(State::setup),
    ..AppSpec::new("mikage", (1200.0, 800.0), State::new, view::view)
  })
  .on_key_capture(view::key)
  .chrome(Chrome {
    drag_regions: true,
    full_size_content: true,
    traffic_lights: Some((16.0, 17.0)),
  })
  .run();
}

fn unix_ms() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .ok()
    .and_then(|duration| i64::try_from(duration.as_millis()).ok())
    .unwrap_or_default()
}
