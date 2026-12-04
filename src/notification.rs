use super::*;

#[derive(Debug, PartialEq)]
pub enum Notification {
  ClientDetached {
    client: String,
  },
  ClientSessionChanged {
    client: String,
    name: String,
    session: SessionId,
  },
  ConfigError {
    error: String,
  },
  Continue {
    pane: PaneId,
  },
  Exit {
    reason: Option<String>,
  },
  ExtendedOutput {
    age: Duration,
    data: Vec<u8>,
    pane: PaneId,
  },
  LayoutChange {
    flags: String,
    layout: String,
    visible_layout: String,
    window: WindowId,
  },
  Message {
    message: String,
  },
  Output {
    data: Vec<u8>,
    pane: PaneId,
  },
  PaneModeChanged {
    pane: PaneId,
  },
  PasteBufferChanged {
    name: String,
  },
  PasteBufferDeleted {
    name: String,
  },
  Pause {
    pane: PaneId,
  },
  SessionChanged {
    name: String,
    session: SessionId,
  },
  SessionRenamed {
    name: String,
    session: SessionId,
  },
  SessionWindowChanged {
    session: SessionId,
    window: WindowId,
  },
  SessionsChanged,
  SubscriptionChanged {
    index: Option<u32>,
    name: String,
    pane: Option<PaneId>,
    session: SessionId,
    value: String,
    window: Option<WindowId>,
  },
  Unknown {
    line: Vec<u8>,
  },
  UnlinkedWindowAdd {
    window: WindowId,
  },
  UnlinkedWindowClose {
    window: WindowId,
  },
  UnlinkedWindowRenamed {
    name: String,
    window: WindowId,
  },
  WindowAdd {
    window: WindowId,
  },
  WindowClose {
    window: WindowId,
  },
  WindowPaneChanged {
    pane: PaneId,
    window: WindowId,
  },
  WindowRenamed {
    name: String,
    window: WindowId,
  },
}

impl Notification {
  pub(crate) fn parse(line: &[u8]) -> Option<Self> {
    let mut fields = Fields(line.strip_prefix(b"%")?);

    let notification = match fields.word()? {
      b"begin" | b"end" | b"error" => return None,
      b"client-detached" => Self::ClientDetached {
        client: fields.text()?,
      },
      b"client-session-changed" => {
        let client = fields.string()?;
        let session = fields.session()?;

        Self::ClientSessionChanged {
          client,
          name: fields.text()?,
          session,
        }
      }
      b"config-error" => Self::ConfigError {
        error: fields.text()?,
      },
      b"continue" => Self::Continue {
        pane: fields.pane()?,
      },
      b"exit" => {
        let reason = fields.text()?;

        Self::Exit {
          reason: (!reason.is_empty()).then_some(reason),
        }
      }
      b"extended-output" => {
        let pane = fields.pane()?;
        let age = Duration::from_millis(fields.integer()?);

        Self::ExtendedOutput {
          age,
          data: unescape(fields.value()?)?,
          pane,
        }
      }
      b"layout-change" => {
        let window = fields.window()?;
        let layout = fields.string()?;
        let visible_layout = fields.string()?;

        Self::LayoutChange {
          flags: fields.text()?,
          layout,
          visible_layout,
          window,
        }
      }
      b"message" => Self::Message {
        message: fields.text()?,
      },
      b"output" => {
        let pane = fields.pane()?;

        Self::Output {
          data: unescape(fields.0)?,
          pane,
        }
      }
      b"pane-mode-changed" => Self::PaneModeChanged {
        pane: fields.pane()?,
      },
      b"paste-buffer-changed" => Self::PasteBufferChanged {
        name: fields.text()?,
      },
      b"paste-buffer-deleted" => Self::PasteBufferDeleted {
        name: fields.text()?,
      },
      b"pause" => Self::Pause {
        pane: fields.pane()?,
      },
      b"session-changed" => {
        let session = fields.session()?;

        Self::SessionChanged {
          name: fields.text()?,
          session,
        }
      }
      b"session-renamed" => {
        let session = fields.session()?;

        Self::SessionRenamed {
          name: fields.text()?,
          session,
        }
      }
      b"session-window-changed" => {
        let session = fields.session()?;

        Self::SessionWindowChanged {
          session,
          window: fields.window()?,
        }
      }
      b"sessions-changed" => Self::SessionsChanged,
      b"subscription-changed" => {
        let name = fields.string()?;
        let session = fields.session()?;

        let window = if fields.dash() {
          None
        } else {
          Some(fields.window()?)
        };

        let index = if fields.dash() {
          None
        } else {
          Some(fields.integer()?)
        };

        let pane = if fields.dash() {
          None
        } else {
          Some(fields.pane()?)
        };

        Self::SubscriptionChanged {
          index,
          name,
          pane,
          session,
          value: str::from_utf8(fields.value()?).ok()?.into(),
          window,
        }
      }
      b"unlinked-window-add" => Self::UnlinkedWindowAdd {
        window: fields.window()?,
      },
      b"unlinked-window-close" => Self::UnlinkedWindowClose {
        window: fields.window()?,
      },
      b"unlinked-window-renamed" => {
        let window = fields.window()?;

        Self::UnlinkedWindowRenamed {
          name: fields.text()?,
          window,
        }
      }
      b"window-add" => Self::WindowAdd {
        window: fields.window()?,
      },
      b"window-close" => Self::WindowClose {
        window: fields.window()?,
      },
      b"window-pane-changed" => {
        let window = fields.window()?;

        Self::WindowPaneChanged {
          pane: fields.pane()?,
          window,
        }
      }
      b"window-renamed" => {
        let window = fields.window()?;

        Self::WindowRenamed {
          name: fields.text()?,
          window,
        }
      }
      _ => Self::Unknown { line: line.into() },
    };

    Some(notification)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parsing() {
    #[track_caller]
    fn case(line: &[u8], expected: Notification) {
      assert_eq!(Notification::parse(line), Some(expected));
    }

    case(
      b"%client-detached foo",
      Notification::ClientDetached {
        client: "foo".into(),
      },
    );

    case(
      b"%client-session-changed foo $1 bar baz",
      Notification::ClientSessionChanged {
        client: "foo".into(),
        name: "bar baz".into(),
        session: SessionId(1),
      },
    );

    case(
      b"%config-error foo bar",
      Notification::ConfigError {
        error: "foo bar".into(),
      },
    );

    case(b"%continue %1", Notification::Continue { pane: PaneId(1) });

    case(b"%exit", Notification::Exit { reason: None });

    case(
      b"%exit foo bar",
      Notification::Exit {
        reason: Some("foo bar".into()),
      },
    );

    case(
      b"%extended-output %1 20 foo : bar\\015\\012",
      Notification::ExtendedOutput {
        age: Duration::from_millis(20),
        data: b"bar\r\n".into(),
        pane: PaneId(1),
      },
    );

    case(
      b"%layout-change @1 foo bar *Z",
      Notification::LayoutChange {
        flags: "*Z".into(),
        layout: "foo".into(),
        visible_layout: "bar".into(),
        window: WindowId(1),
      },
    );

    case(
      b"%message foo bar",
      Notification::Message {
        message: "foo bar".into(),
      },
    );

    case(
      b"%output %1  foo\\134\xff ",
      Notification::Output {
        data: b" foo\\\xff ".into(),
        pane: PaneId(1),
      },
    );

    case(
      b"%pane-mode-changed %1",
      Notification::PaneModeChanged { pane: PaneId(1) },
    );

    case(
      b"%paste-buffer-changed foo",
      Notification::PasteBufferChanged { name: "foo".into() },
    );

    case(
      b"%paste-buffer-deleted foo",
      Notification::PasteBufferDeleted { name: "foo".into() },
    );

    case(b"%pause %1", Notification::Pause { pane: PaneId(1) });

    case(
      b"%session-changed $1 foo bar",
      Notification::SessionChanged {
        name: "foo bar".into(),
        session: SessionId(1),
      },
    );

    case(
      b"%session-renamed $1 foo bar",
      Notification::SessionRenamed {
        name: "foo bar".into(),
        session: SessionId(1),
      },
    );

    case(
      b"%session-window-changed $1 @2",
      Notification::SessionWindowChanged {
        session: SessionId(1),
        window: WindowId(2),
      },
    );

    case(b"%sessions-changed", Notification::SessionsChanged);

    case(
      b"%subscription-changed foo $1 @2 3 %4 : bar baz",
      Notification::SubscriptionChanged {
        index: Some(3),
        name: "foo".into(),
        pane: Some(PaneId(4)),
        session: SessionId(1),
        value: "bar baz".into(),
        window: Some(WindowId(2)),
      },
    );

    case(
      b"%subscription-changed foo $1 - - - : bar",
      Notification::SubscriptionChanged {
        index: None,
        name: "foo".into(),
        pane: None,
        session: SessionId(1),
        value: "bar".into(),
        window: None,
      },
    );

    case(
      b"%foo bar",
      Notification::Unknown {
        line: b"%foo bar".into(),
      },
    );

    case(
      b"%unlinked-window-add @1",
      Notification::UnlinkedWindowAdd {
        window: WindowId(1),
      },
    );

    case(
      b"%unlinked-window-close @1",
      Notification::UnlinkedWindowClose {
        window: WindowId(1),
      },
    );

    case(
      b"%unlinked-window-renamed @1 foo bar",
      Notification::UnlinkedWindowRenamed {
        name: "foo bar".into(),
        window: WindowId(1),
      },
    );

    case(
      b"%window-add @1",
      Notification::WindowAdd {
        window: WindowId(1),
      },
    );

    case(
      b"%window-close @1",
      Notification::WindowClose {
        window: WindowId(1),
      },
    );

    case(
      b"%window-pane-changed @1 %2",
      Notification::WindowPaneChanged {
        pane: PaneId(2),
        window: WindowId(1),
      },
    );

    case(
      b"%window-renamed @1 foo bar",
      Notification::WindowRenamed {
        name: "foo bar".into(),
        window: WindowId(1),
      },
    );
  }
}
