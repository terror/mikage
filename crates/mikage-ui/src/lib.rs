use {
  self::{
    action::Action,
    action_spec::ActionSpec,
    add_kind::AddKind,
    add_project::AddProject,
    add_provider::AddProvider,
    add_step::AddStep,
    alert::Alert,
    appearance::Appearance,
    area::Area,
    author::Author,
    automation_draft::AutomationDraft,
    automation_filter::AutomationFilter,
    automation_instructions::AutomationInstructions,
    automation_setup::AutomationSetup,
    batch::Batch,
    binding::Binding,
    boot::Boot,
    branch_choice::BranchChoice,
    branch_intent::BranchIntent,
    branch_picker::BranchPicker,
    branches::Branches,
    breakdown::Breakdown,
    bucket::Bucket,
    builtin::Builtin,
    builtin_spec::BuiltinSpec,
    bulk::Bulk,
    canned::Canned,
    card::Card,
    cell::Cell,
    choices::Choices,
    chord::Chord,
    command_palette::CommandPalette,
    comment_box::CommentBox,
    commit_dialog::CommitDialog,
    completion::Completion,
    component::{
      activity::Activity, approval, automations, banner, block::Block,
      button::Button, button_size::ButtonSize, button_variant::ButtonVariant,
      call::Call, change::Change, clock, comment, composer, count::Count,
      detail::Detail, details, elapsed::Elapsed, empty_state, finder, header,
      inbox, inspector, jobs::Jobs, layout::Layout, list::List, loading,
      palette, palette_row::PaletteRow, part::Part, permission::Permission,
      receipt::Receipt, send_state::SendState, side_chat, sidebar,
      stamp::Stamp, status::Status, step::Step, tally::Tally, terminals,
      transcript, usage, work_kind::WorkKind,
    },
    confirm::Confirm,
    confirm_spec::ConfirmSpec,
    connection::Connection,
    consent::Consent,
    demo::{Demo, beat::Beat, stage::Stage, wake::Wake},
    destination::Destination,
    dialog::Dialog,
    dialog_form::DialogForm,
    diff_panel::DiffPanel,
    divider::Divider,
    draft::Draft,
    draft_key::DraftKey,
    drawer::Drawer,
    drawers::Drawers,
    editor::Editor,
    editor_spec::EditorSpec,
    entry::Entry,
    example::Example,
    file_body::FileBody,
    file_kind::FileKind,
    file_panel::FilePanel,
    find::Find,
    folders::Folders,
    follow_up::FollowUp,
    form::Form,
    form_phase::FormPhase,
    frame::Frame,
    git_action::GitAction,
    grid::Grid,
    group::Group,
    grouping::Grouping,
    harness_usage::HarnessUsage,
    highlight::Highlight,
    history::History,
    hit::Hit,
    hold::Hold,
    host::Host,
    hyperlink::Hyperlink,
    ink::Ink,
    install::Install,
    instance::Instance,
    jump::Jump,
    keymap::Keymap,
    lane::Lane,
    launch::Launch,
    layer::Layer,
    limit::Limit,
    linked::Linked,
    listing::Listing,
    location::Location,
    mcp_form::McpForm,
    mcp_kind::McpKind,
    mention::Mention,
    message::Message,
    metric::Metric,
    minimap::Minimap,
    modal::Modal,
    mode::Mode,
    model_usage::ModelUsage,
    models::Models,
    new_thread::NewThread,
    notification_mode::NotificationMode,
    outbox::Outbox,
    outcome::Outcome,
    overlays::Overlays,
    page::Page,
    pane::Pane,
    passage::Passage,
    passages::Passages,
    peek::Peek,
    period::Period,
    picker::Picker,
    place::Place,
    point::Point,
    popover::Popover,
    position::Position,
    poster::Poster,
    preferences::Preferences,
    project_source::ProjectSource,
    prompt::Prompt,
    provider_action::ProviderAction,
    provider_settings::ProviderSettings,
    pty::Pty,
    quote::Quote,
    quoted_line::QuotedLine,
    rail::Rail,
    readiness::Readiness,
    reason::Reason,
    rebind::Rebind,
    refusal::Refusal,
    region::Region,
    rehearsal::Rehearsal,
    releases::Releases,
    remote::Remote,
    rename::Rename,
    report::Report,
    request::Request,
    reserved::Reserved,
    review::Review,
    review_comment::ReviewComment,
    review_prompt::ReviewPrompt,
    rival::Rival,
    row::Row,
    run_activity::RunActivity,
    said::Said,
    scope::Scope,
    searched::Searched,
    selection::Selection,
    send_key::SendKey,
    settled::Settled,
    shelf::Shelf,
    signals::Signals,
    site::Site,
    slot::Slot,
    snippet::Snippet,
    snooze_choice::SnoozeChoice,
    snooze_form::SnoozeForm,
    sound::Sound,
    source::Source,
    spent::Spent,
    split::Split,
    spot::Spot,
    state::State,
    stroke::Stroke,
    submission::Submission,
    surface::Surface,
    target::Target,
    terminal::Terminal,
    terminal_link::TerminalLink,
    text_size::TextSize,
    theme::{
      Theme,
      ansi::Ansi,
      elevate::Elevate,
      flex::Flex,
      gallery::{self, Gallery},
      look::Look,
      motion,
      palette::Palette,
      radius,
      seed::Seed,
      shadow,
      skin::Skin,
      space,
      swatch::Swatch,
      tone::Tone,
      typography,
    },
    thumbnails::Thumbnails,
    timed::Timed,
    triage_log::TriageLog,
    undo::Undo,
    update_check::UpdateCheck,
    updater::Updater,
    updates::Updates,
    usage_view::UsageView,
    variable::Variable,
    variable_spec::VariableSpec,
    version::Version,
    viewer::Viewer,
    visibility::Visibility,
    vt::Vt,
    wall_clock::WallClock,
    window_focus::WindowFocus,
  },
  camino::{Utf8Path, Utf8PathBuf},
  chrono::Utc,
  mikage_prompts::Template,
  mikage_protocol::{
    Access, AgentEvent, Approval, ApprovalId, ApprovalOption,
    ApprovalOptionKind, ApprovalResponse, ApprovalState, Attachment, AuthKind,
    AuthMethod, Automation, AutomationId, AutomationSpec, AutomationState,
    BranchName, BranchNameError, Bytes, Capabilities, Capacity, Category,
    CheckState, Checks, CleanupEntry, CleanupId, CleanupOutcome, CloneId,
    CloneStage, CloneState, CloneUrl, CloneUrlError, Command, CommitPhase,
    CommitState, CompactionState, ConfigOption, ConfigValue, ContextWindow,
    Cost, DiffOptions, DiffScope, Event, FileChange, FileContents, FileDiff,
    HarnessInfo, HarnessName, Item, Job, JobKind, Keep, Link, LinkedPrompt,
    Machine, McpName, McpServerInfo, McpTransport, Notification, Origin,
    Placement, PlanEntry, PlanStatus, Probe, ProbeStatus, Progress, Project,
    ProjectId, PromptText, Publish, PullRequest, PullRequestState,
    PullRequestStatus, Quota, QuotaMeter, QuotaPool, QuotaState, Record,
    Reduction, Response, ResponseKind, ResumeWhen, Retry, RetryState,
    ReviewCommentId, ReviewDecision, Run, RunId, RunState, Schedule, SendMode,
    SessionId, SettingKey, SettingValue, SetupStage, Skew, SlashCommand,
    StageKind, StageStatus, StateError, StopReason, Support, SyncKind, Tail,
    Task, TaskId, TaskOutcome, Thread, ThreadId, ThreadState, Timestamp,
    Tokens, ToolCallStatus, ToolContent, ToolDetail, ToolKind, Transcript,
    Transport, Update, Upstream, Usage, UsageLimit, UsageTotal, WorktreeStage,
    WorktreeState,
  },
  rune::{
    Align, Anim, App, AppSpec, Chrome, ClipboardContent, Color, Cursor, Cx,
    Cycle, Drag, Easing, Edge, El, Family, FileDialogFilesResult,
    FileDialogOptions, FileDialogResult, FillRule, GrowthSpec, Icon, Image,
    ImageCache, ImageError, ImageId, Key, KeyEvent, KeyPlatform, LineCap,
    LinkPaint, Live, LocalTime, LoopSpec, MediaInfo, Mods, Phase, Player,
    PlayerState, PointerEvent, PointerPress, PopupAnchor, PopupItem, PopupMenu,
    ScrollPos, ScrollSpec, SecretInput, SelectionChange, Shadow, Shape,
    Shortcut, Side, Span, SurfaceFit, TextDecoration, TextEdit, TextHighlight,
    TextStyle, ThumbnailRequest, Titlebar, Transition, Tx, TxHandler, WakeKey,
    Waker, WheelEvent, auto_grow, canvas, col, el, encode_png_rgba8, hairline,
    icon, probe_media, rich, row, secret_input, taskbar::AppBadge, text,
    text_input,
  },
  rune_kit::{
    ControlSize, FileNode, FileTree, FindBar, FindBarAppearance, Kit, Markdown,
    MarkdownStyle, PaletteFocus, PaletteSeed, Slider, Tree, TreeItem,
    TreeModel, TreeStyle,
    diff::{
      self, Annotation, DiffLook, DiffMode, DiffState, DiffView, FileStatus,
      FoldRow, Line, LineKind, LineRange, LineRef,
    },
    headless::{TooltipEffect, TooltipEvent, TooltipState},
    markdown::{self, Case, CodeFrame, MissingImage, Rendered},
    search::Fold,
    syntax::{Syntax, SyntaxTheme},
  },
  serde::{Deserialize, Deserializer, Serialize, Serializer},
  serde_json::{Value, json},
  std::{
    cell::{OnceCell, RefCell},
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    f32::consts::{FRAC_PI_2, TAU},
    fmt::{self, Display, Formatter},
    iter::{self, Peekable},
    mem,
    num::{NonZero, NonZeroU32},
    ops::Range,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, LazyLock, Mutex, OnceLock, mpsc},
    thread::{self, ScopedJoinHandle},
    time::Duration,
    vec,
  },
};

#[cfg(not(target_arch = "wasm32"))]
use {
  self::{
    attachments::Attachments,
    backend::Backend,
    config_file::ConfigFile,
    drafts::Drafts,
    error::Error,
    github::Github,
    manifest::Manifest,
    menu::Menu,
    menu_bar::MenuBar,
    menu_row::MenuRow,
    pasted::Pasted,
    pasted_text::PastedText,
    public_key::PublicKey,
    saved::Saved,
    shrunk::Shrunk,
    socket::Socket,
    theme::{hex_color::HexColor, theme_file::ThemeFile},
    utf8_path_ext::Utf8PathExt,
  },
  mikage_client::{Client, Feed, Subscription},
  mikage_protocol::{AttachmentError, AttachmentId, Hello},
  rune::{
    AppHandle, ClipboardImage, ImageLimits, MenuItem, QuitReason, QuitResponse,
    RasterFormat, encode_jpeg_rgb8, handoff::Handoff, probe_raster_with_format,
    raster_rgba_contain,
  },
  rune_update::{
    config::UpdaterConfig,
    engine::UpdateEngine,
    feed::{FeedOutcome, StaticJsonFeed},
    model::{InstallKind, TargetArch, TargetOs, TargetPlatform},
    store::MemoryUpdateStore,
    transport::{
      self, HttpRequest, HttpResponse, TransportError, UreqTransport,
    },
    trust::{MacTeamPolicy, SignatureMode, TrustPolicy},
  },
  serde::de::DeserializeOwned,
  serde_json::Map,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    env,
    ffi::{OsStr, OsString},
    fs::{File, Permissions, TryLockError},
    io::{self, Write},
    net::SocketAddr,
    os::unix::{
      ffi::OsStringExt,
      fs::{OpenOptionsExt, PermissionsExt},
      process::CommandExt,
    },
    process::{self, ExitCode, Stdio},
    str::FromStr,
  },
  tokio::runtime::Handle,
};

#[cfg(test)]
use self::{recorder::Recorder, recording::Recording, test_app::TestApp};

#[cfg(target_os = "macos")]
use rune_update::{
  hooks::DefaultHooks,
  macos::{
    MacPlatform, MacUpdateConfig, bundle::check_replaceable,
    bundle_root_from_exe, receipt::default_updates_dir,
  },
  policy::{self, StartInputs},
  store::FileUpdateStore,
};

#[cfg(any(target_os = "macos", test))]
use {
  self::upgrade::Upgrade,
  rune_update::{
    machine::View,
    platform::Platform,
    service::{Answer, MakePlatform, Ticket, UpdaterService},
    store::UpdateStore,
  },
};

macro_rules! all {
  ($($(Self::$variant:ident $(($inner:path))?),+ $(,)?);+) => {{
    let _: fn(Self) = |value| match value {
      $($(Self::$variant $(($inner))? => {})+)+
    };

    ($([$(Self::$variant $(($inner))?),+]),+)
  }};
}

mod action;
mod action_spec;
mod add_kind;
mod add_project;
mod add_provider;
mod add_step;
mod alert;
mod appearance;
mod area;
#[cfg(not(target_arch = "wasm32"))]
mod attachments;
mod author;
mod automation_draft;
mod automation_filter;
mod automation_instructions;
mod automation_setup;
#[cfg(not(target_arch = "wasm32"))]
mod backend;
mod batch;
mod binding;
mod boot;
mod branch_choice;
mod branch_intent;
mod branch_picker;
mod branches;
mod breakdown;
mod bucket;
mod builtin;
mod builtin_spec;
mod bulk;
mod canned;
mod card;
mod cell;
mod choices;
mod chord;
mod command_palette;
mod comment_box;
mod commit_dialog;
mod completion;
mod component;
#[cfg(not(target_arch = "wasm32"))]
mod config_file;
mod confirm;
mod confirm_spec;
mod connection;
mod consent;
mod demo;
mod destination;
mod dialog;
mod dialog_form;
mod diff_panel;
mod divider;
mod draft;
mod draft_key;
#[cfg(not(target_arch = "wasm32"))]
mod drafts;
mod drawer;
mod drawers;
mod editor;
mod editor_spec;
mod entry;
#[cfg(not(target_arch = "wasm32"))]
mod error;
mod example;
mod file_body;
mod file_kind;
mod file_panel;
mod find;
mod folders;
mod follow_up;
mod form;
mod form_phase;
mod frame;
mod git_action;
#[cfg(not(target_arch = "wasm32"))]
mod github;
mod grid;
mod group;
mod grouping;
mod harness_usage;
mod highlight;
mod history;
mod hit;
mod hold;
mod host;
mod hyperlink;
mod ink;
mod install;
mod instance;
mod jump;
mod keymap;
mod keys;
mod lane;
mod launch;
mod layer;
mod limit;
mod linked;
mod listing;
mod location;
mod logo;
#[cfg(not(target_arch = "wasm32"))]
mod manifest;
mod mcp_form;
mod mcp_kind;
mod mention;
#[cfg(not(target_arch = "wasm32"))]
mod menu;
#[cfg(not(target_arch = "wasm32"))]
mod menu_bar;
#[cfg(not(target_arch = "wasm32"))]
mod menu_row;
mod message;
mod metric;
mod minimap;
mod modal;
mod mode;
mod model_usage;
mod models;
mod new_thread;
mod notification_mode;
mod observer;
mod outbox;
mod outcome;
mod overlays;
mod page;
mod pane;
mod passage;
mod passages;
#[cfg(not(target_arch = "wasm32"))]
mod pasted;
#[cfg(not(target_arch = "wasm32"))]
mod pasted_text;
mod peek;
mod period;
mod picker;
mod place;
mod point;
mod popover;
mod position;
mod poster;
mod preferences;
mod project_source;
mod prompt;
mod provider_action;
mod provider_settings;
mod pty;
#[cfg(not(target_arch = "wasm32"))]
mod public_key;
mod quote;
mod quoted_line;
mod rail;
mod readiness;
mod reason;
mod rebind;
#[cfg(test)]
mod recorder;
#[cfg(test)]
mod recording;
mod refusal;
mod region;
mod rehearsal;
mod releases;
mod remote;
mod rename;
mod report;
mod request;
mod reserved;
mod review;
mod review_comment;
mod review_prompt;
mod rival;
mod row;
mod run_activity;
mod said;
#[cfg(not(target_arch = "wasm32"))]
mod saved;
mod scene;
mod scope;
mod searched;
mod selection;
mod send_key;
mod settled;
mod shelf;
#[cfg(not(target_arch = "wasm32"))]
mod shrunk;
mod signals;
mod site;
mod slot;
mod snippet;
mod snooze_choice;
mod snooze_form;
#[cfg(not(target_arch = "wasm32"))]
mod socket;
mod sound;
mod source;
mod spent;
mod split;
mod spot;
mod state;
mod stroke;
mod submission;
mod surface;
mod target;
mod terminal;
mod terminal_link;
#[cfg(test)]
mod test_app;
mod text_size;
mod theme;
mod thumbnails;
mod timed;
mod triage_log;
mod undo;
mod update_check;
mod updater;
mod updates;
#[cfg(any(target_os = "macos", test))]
mod upgrade;
mod usage_view;
#[cfg(not(target_arch = "wasm32"))]
mod utf8_path_ext;
mod variable;
mod variable_spec;
mod version;
mod view;
mod viewer;
mod visibility;
mod vt;
mod wall_clock;
mod window_focus;

#[cfg(not(target_arch = "wasm32"))]
type Attached = (Client, tokio::sync::mpsc::UnboundedReceiver<Notification>);

#[cfg(not(target_arch = "wasm32"))]
type Result<T = (), E = Error> = std::result::Result<T, E>;

pub use observer::observe;

const ICON: &[u8] = include_bytes!("../assets/icon.png");

#[cfg(not(target_arch = "wasm32"))]
pub fn handoff() {
  rune_update::apply::run_if_asked(|| None);

  Handoff::new().init();
}

pub fn run() {
  let app = App::new(AppSpec::<State> {
    min_size: Some((760.0, 520.0)),
    poll: Some(State::poll),
    scenes: &scene::SCENES,
    setup: Some(State::setup),
    ..AppSpec::new(State::NAME, (1200.0, 800.0), State::new, view::view)
  })
  .on_key_capture(keys::key)
  .on_modifiers(State::hold)
  .on_open_url(State::open_link)
  .settle_ready(Duration::from_secs(5), |s: &State| s.thumbnails.settled())
  .on_ready(|_| {
    if let Err(error) = rune::set_app_icon(ICON) {
      eprintln!("failed to set app icon: {error}");
    }
  })
  .chrome(Chrome {
    drag_regions: true,
    full_size_content: true,
    traffic_lights: Some((20.0, 19.0)),
  });

  #[cfg(target_os = "macos")]
  let app = app.titlebar(TextSize::default().titlebar());

  #[cfg(not(target_arch = "wasm32"))]
  let app = {
    let bar = MenuBar::of(&State::new());

    let app = bar.items().into_iter().fold(app, App::menu_item);

    let handle = app.handle();

    app.handle().update(move |s: &mut State, _: &mut Tx| {
      s.menu = Some((handle, bar));
    });

    app
      .on_quit(State::quit)
      .on_quit_request_with_reason(State::request_quit)
  };

  let handle = app.handle();

  rune_notify::on_click(move |click| {
    if let Some(thread) = click
      .get("thread")
      .and_then(|thread| thread.parse::<ThreadId>().ok())
    {
      handle.update(move |s: &mut State, _: &mut Tx| {
        s.open_notified(thread);
      });
    }
  });

  app.run();
}

fn unix_ms() -> i64 {
  rune::time::SystemTime::now()
    .duration_since(rune::time::UNIX_EPOCH)
    .ok()
    .and_then(|duration| i64::try_from(duration.as_millis()).ok())
    .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn verify(manifest: &Path) -> ExitCode {
  let result = std::fs::read(manifest)
    .context(error::ManifestRead { path: manifest })
    .and_then(|manifest| Manifest(manifest).verify(PublicKey::TRUSTED[0]));

  match result {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("error: {error}");
      ExitCode::FAILURE
    }
  }
}
