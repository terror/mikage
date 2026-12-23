use super::*;

pub(crate) static ARCHIVE: Icon = Icon {
  name: "mikage-archive",
  view: 24.0,
  body: r#"<rect x="2" y="3" width="20" height="5" rx="1" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 8V19C4 20.1 4.9 21 6 21H18C19.1 21 20 20.1 20 19V8M10 12H14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ARCHIVE_RESTORE: Icon = Icon {
  name: "mikage-archive-restore",
  view: 24.0,
  body: r#"<rect x="2" y="3" width="20" height="5" rx="1" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 8V19C4 20.1 4.9 21 6 21H8M20 8V19C20 20.1 19.1 21 18 21H16M9 15L12 12L15 15M12 12V21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ARROW_DOWN: Icon = Icon {
  name: "mikage-arrow-down",
  view: 16.0,
  body: r#"<path d="M8 3V12.5M3.5 8.5L8 13L12.5 8.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ARROW_LEFT: Icon = Icon {
  name: "mikage-arrow-left",
  view: 24.0,
  body: r#"<path d="M12 19L5 12L12 5M19 12H5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ARROW_RIGHT: Icon = Icon {
  name: "mikage-arrow-right",
  view: 24.0,
  body: r#"<path d="M12 5L19 12L12 19M5 12H19" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ARROW_UP: Icon = Icon {
  name: "mikage-arrow-up",
  view: 16.0,
  body: r#"<path d="M8 13V3.5M3.5 7.5L8 3L12.5 7.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static BRANCH: Icon = Icon {
  name: "mikage-branch",
  view: 16.0,
  body: r#"<circle cx="4.5" cy="3.5" r="1.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><circle cx="4.5" cy="12.5" r="1.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><circle cx="11.5" cy="4.5" r="1.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.5 5V11M11.5 6C11.5 9 4.5 8 4.5 11" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHART: Icon = Icon {
  name: "mikage-chart",
  view: 24.0,
  body: r#"<path d="M18 20V10M12 20V4M6 20V14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHECK: Icon = Icon {
  name: "mikage-check",
  view: 16.0,
  body: r#"<path d="M3 8.5L6.5 12L13 4.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHEVRON: Icon = Icon {
  name: "mikage-chevron",
  view: 16.0,
  body: r#"<path d="M6 3.5L10.5 8L6 12.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHEVRON_DOWN: Icon = Icon {
  name: "mikage-chevron-down",
  view: 24.0,
  body: r#"<path d="M6 9L12 15L18 9" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHEVRON_LEFT: Icon = Icon {
  name: "mikage-chevron-left",
  view: 16.0,
  body: r#"<path d="M10 3.5L5.5 8L10 12.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHEVRON_UP: Icon = Icon {
  name: "mikage-chevron-up",
  view: 24.0,
  body: r#"<path d="M6 15L12 9L18 15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHEVRONS_DOWN_UP: Icon = Icon {
  name: "mikage-chevrons-down-up",
  view: 24.0,
  body: r#"<path d="M7 20L12 15L17 20M7 4L12 9L17 4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CHEVRONS_UP_DOWN: Icon = Icon {
  name: "mikage-chevrons-up-down",
  view: 24.0,
  body: r#"<path d="M7 15L12 20L17 15M7 9L12 4L17 9" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CIRCLE_DASHED: Icon = Icon {
  name: "mikage-circle-dashed",
  view: 24.0,
  body: r#"<circle cx="12" cy="12" r="10" fill="none" stroke="currentColor" stroke-width="2" stroke-dasharray="4 3.854" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CLOCK: Icon = Icon {
  name: "mikage-clock",
  view: 16.0,
  body: r#"<circle cx="8" cy="8" r="6.25" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M8 4.5V8L10.5 9.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static COLUMNS: Icon = Icon {
  name: "mikage-columns",
  view: 24.0,
  body: r#"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 3V21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static COMMIT: Icon = Icon {
  name: "mikage-commit",
  view: 16.0,
  body: r#"<circle cx="8" cy="8" r="2.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M1.5 8H5.5M10.5 8H14.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static COMPOSE: Icon = Icon {
  name: "mikage-compose",
  view: 16.0,
  body: r#"<path d="M13 9V12.5C13 13.05 12.55 13.5 12 13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V4C2.5 3.45 2.95 3 3.5 3H7" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M11.5 2L14 4.5L8.5 10H6V7.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static COPY: Icon = Icon {
  name: "mikage-copy",
  view: 16.0,
  body: r#"<rect x="5.5" y="5.5" width="8.5" height="8.5" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M3 10.5C2.45 10.5 2 10.05 2 9.5V3C2 2.45 2.45 2 3 2H9.5C10.05 2 10.5 2.45 10.5 3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CROSS: Icon = Icon {
  name: "mikage-cross",
  view: 16.0,
  body: r#"<path d="M4 4L12 12M12 4L4 12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ERASER: Icon = Icon {
  name: "mikage-eraser",
  view: 24.0,
  body: r#"<path d="M21 21H8a2 2 0 0 1-1.42-.587l-3.994-3.999a2 2 0 0 1 0-2.828l10-10a2 2 0 0 1 2.829 0l5.999 6a2 2 0 0 1 0 2.828L12.834 21M5.082 11.09l8.828 8.828" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static EYE: Icon = Icon {
  name: "mikage-eye",
  view: 16.0,
  body: r#"<path d="M1.5 8C3 5 5.3 3.5 8 3.5C10.7 3.5 13 5 14.5 8C13 11 10.7 12.5 8 12.5C5.3 12.5 3 11 1.5 8Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><circle cx="8" cy="8" r="2" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static DETAILS: Icon = Icon {
  name: "mikage-details",
  view: 16.0,
  body: r#"<rect x="2.5" y="2.5" width="11" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M5.5 6H10.5M5.5 8.5H10.5M5.5 11H8.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};

pub(crate) static FILE: Icon = Icon {
  name: "mikage-file",
  view: 16.0,
  body: r#"<path d="M4 2.5H9.5L12.5 5.5V13C12.5 13.28 12.28 13.5 12 13.5H4C3.72 13.5 3.5 13.28 3.5 13V3C3.5 2.72 3.72 2.5 4 2.5Z M9.5 2.5V5.5H12.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FILE_DIFF: Icon = Icon {
  name: "mikage-file-diff",
  view: 16.0,
  body: r#"<path d="M4 2.5H9.5L12.5 5.5V13C12.5 13.28 12.28 13.5 12 13.5H4C3.72 13.5 3.5 13.28 3.5 13V3C3.5 2.72 3.72 2.5 4 2.5Z M9.5 2.5V5.5H12.5 M6.5 7.5H9.5M8 6V9M6.5 11H9.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FILE_MINUS: Icon = Icon {
  name: "mikage-file-minus",
  view: 16.0,
  body: r#"<path d="M4 2.5H9.5L12.5 5.5V13C12.5 13.28 12.28 13.5 12 13.5H4C3.72 13.5 3.5 13.28 3.5 13V3C3.5 2.72 3.72 2.5 4 2.5Z M9.5 2.5V5.5H12.5 M6 9.5H10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FILE_PLUS: Icon = Icon {
  name: "mikage-file-plus",
  view: 16.0,
  body: r#"<path d="M4 2.5H9.5L12.5 5.5V13C12.5 13.28 12.28 13.5 12 13.5H4C3.72 13.5 3.5 13.28 3.5 13V3C3.5 2.72 3.72 2.5 4 2.5Z M9.5 2.5V5.5H12.5 M6 9.5H10M8 7.5V11.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FILTER: Icon = Icon {
  name: "mikage-filter",
  view: 24.0,
  body: r#"<path d="M3 6H21M7 12H17M10 18H14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FLASK_OFF: Icon = Icon {
  name: "mikage-flask-off",
  view: 24.0,
  body: r#"<path d="M10 2v2.343" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M14 2v6.343" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="m2 2 20 20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M20 20a2 2 0 0 1-2 2H6a2 2 0 0 1-1.755-2.96l5.227-9.563" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M6.453 15H15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M8.5 2h7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FOLDER: Icon = Icon {
  name: "mikage-folder",
  view: 16.0,
  body: r#"<path d="M2 4.5C2 3.95 2.45 3.5 3 3.5H6.5L8 5H13C13.55 5 14 5.45 14 6V12C14 12.55 13.55 13 13 13H3C2.45 13 2 12.55 2 12Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FOLDER_DASHED: Icon = Icon {
  name: "mikage-folder-dashed",
  view: 24.0,
  body: r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" fill="none" stroke="currentColor" stroke-width="2" stroke-dasharray="2.5 3" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FOLDER_TREE: Icon = Icon {
  name: "mikage-folder-tree",
  view: 24.0,
  body: r#"<path d="M20 10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 3h-2a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M20 21a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-2.9a1 1 0 0 1-.88-.55l-.42-.85a1 1 0 0 0-.92-.6H13a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M3 5a2 2 0 0 0 2 2h3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M3 3v13a2 2 0 0 0 2 2h3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static FORK: Icon = Icon {
  name: "mikage-fork",
  view: 24.0,
  body: r#"<circle cx="12" cy="18" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="6" cy="6" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="18" cy="6" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9M12 12v3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static GLOBE: Icon = Icon {
  name: "mikage-globe",
  view: 16.0,
  body: r#"<circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M2 8H14M8 2C6 4 6 12 8 14M8 2C10 4 10 12 8 14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static HASH: Icon = Icon {
  name: "mikage-hash",
  view: 24.0,
  body: r#"<path d="M4 9H20M4 15H20M10 3L8 21M16 3L14 21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static INBOX: Icon = Icon {
  name: "mikage-inbox",
  view: 16.0,
  body: r#"<path d="M14.5 8.5H11L10 10.5H6L5 8.5H1.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M3.7 3.3L1.5 8.5V12.5C1.5 13.05 1.95 13.5 2.5 13.5H13.5C14.05 13.5 14.5 13.05 14.5 12.5V8.5L12.3 3.3C12.13 2.9 11.75 2.5 11.2 2.5H4.8C4.25 2.5 3.87 2.9 3.7 3.3Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static INFO: Icon = Icon {
  name: "mikage-info",
  view: 24.0,
  body: r#"<circle cx="12" cy="12" r="10" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 16V12M12 8H12.01" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static KEYBOARD: Icon = Icon {
  name: "mikage-keyboard",
  view: 24.0,
  body: r#"<rect x="2" y="4" width="20" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M6 8H6.01M10 8H10.01M14 8H14.01M18 8H18.01M8 12H8.01M12 12H12.01M16 12H16.01M7 16H17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static LINK: Icon = Icon {
  name: "mikage-link",
  view: 24.0,
  body: r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static LOCK: Icon = Icon {
  name: "mikage-lock",
  view: 24.0,
  body: r#"<rect x="4" y="11" width="16" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M8 11V7a4 4 0 0 1 8 0v4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MAXIMIZE: Icon = Icon {
  name: "mikage-maximize",
  view: 24.0,
  body: r#"<path d="M15 3h6v6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="m21 3-7 7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="m3 21 7-7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M9 21H3v-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MESSAGE: Icon = Icon {
  name: "mikage-message",
  view: 24.0,
  body: r#"<path d="M7.9 20A9 9 0 1 0 4 16.1L2 22Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MINIMIZE: Icon = Icon {
  name: "mikage-minimize",
  view: 24.0,
  body: r#"<path d="m14 10 7-7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M20 10h-6V4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="m3 21 7-7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 14h6v6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MONITOR: Icon = Icon {
  name: "mikage-monitor",
  view: 24.0,
  body: r#"<rect x="2" y="3" width="20" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M8 21H16M12 17V21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MOON: Icon = Icon {
  name: "mikage-moon",
  view: 24.0,
  body: r#"<path d="M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MORE: Icon = Icon {
  name: "mikage-more",
  view: 16.0,
  body: r#"<circle cx="3.5" cy="8" r="1.25" fill="currentColor"/><circle cx="8" cy="8" r="1.25" fill="currentColor"/><circle cx="12.5" cy="8" r="1.25" fill="currentColor"/>"#,
};

pub(crate) static PALETTE: Icon = Icon {
  name: "mikage-palette",
  view: 24.0,
  body: r#"<path d="M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="13.5" cy="6.5" r="1" fill="currentColor"/><circle cx="17.5" cy="10.5" r="1" fill="currentColor"/><circle cx="6.5" cy="12.5" r="1" fill="currentColor"/><circle cx="8.5" cy="7.5" r="1" fill="currentColor"/>"#,
};

pub(crate) static PANEL: Icon = Icon {
  name: "mikage-panel",
  view: 16.0,
  body: r#"<rect x="2" y="2.5" width="12" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M10 2.5V13.5" fill="none" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub(crate) static PANEL_BOTTOM: Icon = Icon {
  name: "mikage-panel-bottom",
  view: 16.0,
  body: r#"<rect x="2" y="2.5" width="12" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M2 10H14" fill="none" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub(crate) static PAPERCLIP: Icon = Icon {
  name: "mikage-paperclip",
  view: 24.0,
  body: r#"<path d="M16 6L7.586 14.586A2 2 0 0 0 10.415 17.415L18.829 8.829A4 4 0 1 0 13.172 3.172L4.793 11.723A6 6 0 1 0 13.278 20.208L21.657 11.657" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PAUSE: Icon = Icon {
  name: "mikage-pause",
  view: 16.0,
  body: r#"<rect x="4" y="3" width="2.5" height="10" rx="0.75" fill="none" stroke="currentColor" stroke-width="1.4"/><rect x="9.5" y="3" width="2.5" height="10" rx="0.75" fill="none" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub(crate) static PENCIL: Icon = Icon {
  name: "mikage-pencil",
  view: 16.0,
  body: r#"<path d="M10.5 2.5L13.5 5.5L5.5 13.5H2.5V10.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PILCROW: Icon = Icon {
  name: "mikage-pilcrow",
  view: 24.0,
  body: r#"<path d="M13 4v16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M17 4v16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M19 4H9.5a4.5 4.5 0 0 0 0 9H13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PIN: Icon = Icon {
  name: "mikage-pin",
  view: 24.0,
  body: r#"<path d="M12 17v5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PIN_OFF: Icon = Icon {
  name: "mikage-pin-off",
  view: 24.0,
  body: r#"<path d="M12 17v5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M15 9.34V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H7.89" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="m2 2 20 20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M9 9v1.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h11" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PLAY: Icon = Icon {
  name: "mikage-play",
  view: 16.0,
  body: r#"<path d="M5 3.2V12.8L12.5 8Z" fill="currentColor" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>"#,
};

pub(crate) static PLUS: Icon = Icon {
  name: "mikage-plus",
  view: 24.0,
  body: r#"<path d="M5 12H19M12 5V19" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PULL_REQUEST: Icon = Icon {
  name: "mikage-pull-request",
  view: 24.0,
  body: r#"<circle cx="18" cy="18" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="6" cy="6" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M13 6H16A2 2 0 0 1 18 8V15M6 9V21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static REFRESH: Icon = Icon {
  name: "mikage-refresh",
  view: 24.0,
  body: r#"<path d="M3 12A9 9 0 0 1 12 3A9.75 9.75 0 0 1 18.74 5.74L21 8M21 3V8H16M21 12A9 9 0 0 1 12 21A9.75 9.75 0 0 1 5.26 18.26L3 16M8 16H3V21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static REPLY: Icon = Icon {
  name: "mikage-reply",
  view: 24.0,
  body: r#"<path d="M20 18v-2a4 4 0 0 0-4-4H4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="m9 17-5-5 5-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ROWS: Icon = Icon {
  name: "mikage-rows",
  view: 24.0,
  body: r#"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M21 9H3M21 15H3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SEARCH: Icon = Icon {
  name: "mikage-search",
  view: 16.0,
  body: r#"<circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M10.5 10.5L14 14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SETTINGS: Icon = Icon {
  name: "mikage-settings",
  view: 24.0,
  body: r#"<path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SHIELD_CHECK: Icon = Icon {
  name: "mikage-shield-check",
  view: 24.0,
  body: r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M9 12l2 2 4-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SHIELD_OFF: Icon = Icon {
  name: "mikage-shield-off",
  view: 24.0,
  body: r#"<path d="M2 2l20 20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 5a1 1 0 0 0-1 1v7c0 5 3.5 7.5 7.67 8.94a1 1 0 0 0 .67.01c2.35-.82 4.48-1.97 5.9-3.71" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M9.31 3.65a12.25 12.25 0 0 0 1.93-1.37 1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1v7a9.78 9.78 0 0 1-.08 1.26" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SIDEBAR: Icon = Icon {
  name: "mikage-sidebar",
  view: 16.0,
  body: r#"<path d="M3.5 2.5H12.5C13.05 2.5 13.5 2.95 13.5 3.5V12.5C13.5 13.05 13.05 13.5 12.5 13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V3.5C2.5 2.95 2.95 2.5 3.5 2.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M6.5 2.5V13.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SLIDERS: Icon = Icon {
  name: "mikage-sliders",
  view: 24.0,
  body: r#"<path d="M14 17H5M19 7H10" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="17" cy="17" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="7" cy="7" r="3" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SPLIT_SIDE: Icon = Icon {
  name: "mikage-split-side",
  view: 24.0,
  body: r#"<path d="M8 19H5C3.9 19 3 18.1 3 17V7C3 5.9 3.9 5 5 5H8M16 5H19C20.1 5 21 5.9 21 7V17C21 18.1 20.1 19 19 19H16M12 4V20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SPLIT_STACKED: Icon = Icon {
  name: "mikage-split-stacked",
  view: 24.0,
  body: r#"<path d="M5 8V5C5 3.9 5.9 3 7 3H17C18.1 3 19 3.9 19 5V8M19 16V19C19 20.1 18.1 21 17 21H7C5.9 21 5 20.1 5 19V16M4 12H20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static STAR: Icon = Icon {
  name: "mikage-star",
  view: 24.0,
  body: r#"<path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static STAR_FILLED: Icon = Icon {
  name: "mikage-star-filled",
  view: 24.0,
  body: r#"<path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SUN: Icon = Icon {
  name: "mikage-sun",
  view: 24.0,
  body: r#"<circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 2V4M12 20V22M4.93 4.93L6.34 6.34M17.66 17.66L19.07 19.07M2 12H4M20 12H22M6.34 17.66L4.93 19.07M19.07 4.93L17.66 6.34" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static TERMINAL: Icon = Icon {
  name: "mikage-terminal",
  view: 16.0,
  body: r#"<path d="M3 4.5L6.5 8L3 11.5M8.5 12H13" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static TERMINAL_SQUARE: Icon = Icon {
  name: "mikage-terminal-square",
  view: 24.0,
  body: r#"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M7 11L9 9L7 7M11 13H15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static TRASH: Icon = Icon {
  name: "mikage-trash",
  view: 24.0,
  body: r#"<path d="M3 6H21M19 6V20C19 21 18 22 17 22H7C6 22 5 21 5 20V6M8 6V4C8 3 9 2 10 2H14C15 2 16 3 16 4V6M10 11V17M14 11V17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static UNDO: Icon = Icon {
  name: "mikage-undo",
  view: 24.0,
  body: r#"<path d="M9 14 4 9l5-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static VOLUME: Icon = Icon {
  name: "mikage-volume",
  view: 16.0,
  body: r#"<path d="M2.5 6.2H4.8L8 3.5V12.5L4.8 9.8H2.5Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="M10.4 6C11.3 7.1 11.3 8.9 10.4 10M12.3 4.2C14.2 6.3 14.2 9.7 12.3 11.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};

pub(crate) static VOLUME_OFF: Icon = Icon {
  name: "mikage-volume-off",
  view: 16.0,
  body: r#"<path d="M2.5 6.2H4.8L8 3.5V12.5L4.8 9.8H2.5Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/><path d="M10.8 6.2L14.2 9.8M14.2 6.2L10.8 9.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>"#,
};

pub(crate) static WRAP: Icon = Icon {
  name: "mikage-wrap",
  view: 24.0,
  body: r#"<path d="M16 16L13 19L16 22M3 12H17.5A3.5 3.5 0 0 1 17.5 19H13M3 19H9M3 5H21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static WRENCH: Icon = Icon {
  name: "mikage-wrench",
  view: 24.0,
  body: r#"<path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ZOOM_IN: Icon = Icon {
  name: "mikage-zoom-in",
  view: 24.0,
  body: r#"<circle cx="11" cy="11" r="8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M21 21L16.65 16.65M11 8V14M8 11H14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static ZOOM_OUT: Icon = Icon {
  name: "mikage-zoom-out",
  view: 24.0,
  body: r#"<circle cx="11" cy="11" r="8" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M21 21L16.65 16.65M8 11H14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
