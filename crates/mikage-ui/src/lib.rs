use {
  self::{
    action::Action,
    alert::Alert,
    backend::Backend,
    completion::Completion,
    component::{
      activity::Activity, banner, button::Button, button_size::ButtonSize,
      button_variant::ButtonVariant, change::Change, composer, count::Count,
      details, elapsed::Elapsed, empty_state, header, inspector, now, palette,
      send_state::SendState, sidebar, status::Status, step::Step, transcript,
      work_kind::WorkKind,
    },
    connection::Connection,
    editor::Editor,
    entry::Entry,
    error::Error,
    highlight::Highlight,
    lane::Lane,
    message::Message,
    selection::Selection,
    state::State,
    theme::{
      Theme, elevate::Elevate, motion, palette::Palette, radius, shadow, space,
      swatch::Swatch, syntax, typography,
    },
    timing::Timing,
    visibility::Visibility,
    window_focus::WindowFocus,
  },
  camino::{Utf8Path, Utf8PathBuf},
  mikage_client::{Client, Notification},
  mikage_protocol::{
    Approval, ApprovalId, ApprovalOption, ApprovalOptionKind, ApprovalResponse,
    ConfigOption, ConfigValue, Event, FileChange, FileDiff, HarnessName, Item,
    Origin, PlanEntry, PlanStatus, Probe, ProbeStatus, ProjectId, Record, Run,
    RunId, RunState, SessionId, SessionState, SlashCommand, StopReason, Task,
    TaskId, TaskState, Thread, ThreadId, ThreadState, ToolCallStatus,
    ToolContent, ToolDetail, ToolKind, Transcript, WorktreeState,
  },
  rune::{
    Align, Anim, App, AppSpec, Chrome, Color, Cx, Cycle, Easing, El, Family,
    FileDialogOptions, FillRule, Icon, Key, KeyEvent, LineCap, Live, LoopSpec,
    PopupItem, PopupMenu, ScrollPos, ScrollSpec, Shadow, Shape, Side,
    TextDecoration, TextEdit, TextStyle, Tx, Waker, auto_grow, canvas, col, el,
    hairline, icon, row, taskbar::AppBadge, text, text_input,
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

mod action;
mod alert;
mod backend;
mod completion;
mod component;
mod connection;
mod editor;
mod entry;
mod error;
mod highlight;
mod lane;
mod logo;
mod message;
mod scene;
mod selection;
mod state;
mod theme;
mod timing;
mod view;
mod visibility;
mod window_focus;

type Attached = (Client, tokio::sync::mpsc::UnboundedReceiver<Notification>);

type Result<T = (), E = Error> = std::result::Result<T, E>;

const ADDRESS: &str = "127.0.0.1:7271";

const HARNESS: &str = "claude-code";

const ICON: &[u8] = include_bytes!("../assets/icon.png");

pub fn run() {
  if let Err(error) = rune::set_app_icon(ICON) {
    eprintln!("failed to set app icon: {error}");
  }

  let app = App::new(AppSpec::<State> {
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
      ("now", scene::now),
      ("palette", scene::palette),
      ("picker", scene::picker),
      ("question", scene::question),
      ("slash", scene::slash),
      ("thinking", scene::thinking),
    ],
    setup: Some(State::setup),
    ..AppSpec::new("mikage", (1200.0, 800.0), State::new, view::view)
  })
  .on_key_capture(view::key)
  .chrome(Chrome {
    drag_regions: true,
    full_size_content: true,
    traffic_lights: Some((20.0, 19.0)),
  });

  let handle = app.handle();

  rune_notify::on_click(move |click| {
    if let Some(thread) = click
      .get("thread")
      .and_then(|thread| thread.parse::<ThreadId>().ok())
    {
      handle.update(move |s: &mut State, _: &mut Tx| {
        s.select(Selection::Thread(thread));
      });
    }
  });

  app.run();
}

fn unix_ms() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .ok()
    .and_then(|duration| i64::try_from(duration.as_millis()).ok())
    .unwrap_or_default()
}
