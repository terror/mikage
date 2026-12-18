use super::*;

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

pub(crate) static COMPOSE: Icon = Icon {
  name: "mikage-compose",
  view: 16.0,
  body: r#"<path d="M13 9V12.5C13 13.05 12.55 13.5 12 13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V4C2.5 3.45 2.95 3 3.5 3H7" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M11.5 2L14 4.5L8.5 10H6V7.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static CROSS: Icon = Icon {
  name: "mikage-cross",
  view: 16.0,
  body: r#"<path d="M4 4L12 12M12 4L4 12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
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

pub(crate) static FOLDER: Icon = Icon {
  name: "mikage-folder",
  view: 16.0,
  body: r#"<path d="M2 4.5C2 3.95 2.45 3.5 3 3.5H6.5L8 5H13C13.55 5 14 5.45 14 6V12C14 12.55 13.55 13 13 13H3C2.45 13 2 12.55 2 12Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static GLOBE: Icon = Icon {
  name: "mikage-globe",
  view: 16.0,
  body: r#"<circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M2 8H14M8 2C6 4 6 12 8 14M8 2C10 4 10 12 8 14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static MORE: Icon = Icon {
  name: "mikage-more",
  view: 16.0,
  body: r#"<circle cx="3.5" cy="8" r="1.25" fill="currentColor"/><circle cx="8" cy="8" r="1.25" fill="currentColor"/><circle cx="12.5" cy="8" r="1.25" fill="currentColor"/>"#,
};

pub(crate) static PANEL: Icon = Icon {
  name: "mikage-panel",
  view: 16.0,
  body: r#"<rect x="2" y="2.5" width="12" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.4"/><path d="M10 2.5V13.5" fill="none" stroke="currentColor" stroke-width="1.4"/>"#,
};

pub(crate) static PENCIL: Icon = Icon {
  name: "mikage-pencil",
  view: 16.0,
  body: r#"<path d="M10.5 2.5L13.5 5.5L5.5 13.5H2.5V10.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static PLUS: Icon = Icon {
  name: "mikage-plus",
  view: 16.0,
  body: r#"<path d="M8 3V13M3 8H13" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SEARCH: Icon = Icon {
  name: "mikage-search",
  view: 16.0,
  body: r#"<circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M10.5 10.5L14 14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SIDEBAR: Icon = Icon {
  name: "mikage-sidebar",
  view: 16.0,
  body: r#"<path d="M3.5 2.5H12.5C13.05 2.5 13.5 2.95 13.5 3.5V12.5C13.5 13.05 13.05 13.5 12.5 13.5H3.5C2.95 13.5 2.5 13.05 2.5 12.5V3.5C2.5 2.95 2.95 2.5 3.5 2.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M6.5 2.5V13.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static SQUARE: Icon = Icon {
  name: "mikage-square",
  view: 16.0,
  body: r#"<path d="M5 4.5H11C11.28 4.5 11.5 4.72 11.5 5V11C11.5 11.28 11.28 11.5 11 11.5H5C4.72 11.5 4.5 11.28 4.5 11V5C4.5 4.72 4.72 4.5 5 4.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) static TERMINAL: Icon = Icon {
  name: "mikage-terminal",
  view: 16.0,
  body: r#"<path d="M3 4.5L6.5 8L3 11.5M8.5 12H13" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
