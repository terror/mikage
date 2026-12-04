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

  const IDENTIFIED: &[(&str, u8)] = &[
    ("client-session-changed foo", b'$'),
    ("continue", b'%'),
    ("extended-output", b'%'),
    ("layout-change", b'@'),
    ("output", b'%'),
    ("pane-mode-changed", b'%'),
    ("pause", b'%'),
    ("session-changed", b'$'),
    ("session-renamed", b'$'),
    ("session-window-changed", b'$'),
    ("session-window-changed $1", b'@'),
    ("subscription-changed foo", b'$'),
    ("unlinked-window-add", b'@'),
    ("unlinked-window-close", b'@'),
    ("unlinked-window-renamed", b'@'),
    ("window-add", b'@'),
    ("window-close", b'@'),
    ("window-pane-changed", b'@'),
    ("window-pane-changed @1", b'%'),
    ("window-renamed", b'@'),
  ];

  const NAMES: &[&str] = &[
    "begin",
    "client-detached",
    "client-session-changed",
    "config-error",
    "continue",
    "end",
    "error",
    "exit",
    "extended-output",
    "layout-change",
    "message",
    "output",
    "pane-mode-changed",
    "paste-buffer-changed",
    "paste-buffer-deleted",
    "pause",
    "session-changed",
    "session-renamed",
    "session-window-changed",
    "sessions-changed",
    "subscription-changed",
    "unlinked-window-add",
    "unlinked-window-close",
    "unlinked-window-renamed",
    "window-add",
    "window-close",
    "window-pane-changed",
    "window-renamed",
  ];

  const TEXT: &[&str] = &[
    "client-detached",
    "client-session-changed foo $1",
    "config-error",
    "exit",
    "layout-change @1 foo bar",
    "message",
    "paste-buffer-changed",
    "paste-buffer-deleted",
    "session-changed $1",
    "session-renamed $1",
    "subscription-changed foo $1 - - - :",
    "unlinked-window-renamed @1",
    "window-renamed @1",
  ];

  #[hegel::test(test_cases = 1000)]
  fn extended_output_round_trips(tc: TestCase) {
    let pane = tc.draw(generators::integers::<u32>());
    let age = tc.draw(generators::integers::<u64>());

    let reserved = tc.draw(generators::vecs(
      generators::text()
        .exclude_characters(" ")
        .min_size(1)
        .filter(|word| word != ":"),
    ));

    let data = tc.draw(generators::binary());

    let pane = PaneId(pane);

    let line = [
      [
        vec![format!("%extended-output {pane} {age}")],
        reserved,
        vec![String::from(": ")],
      ]
      .concat()
      .join(" ")
      .as_bytes(),
      &escape(&tc, &data),
    ]
    .concat();

    assert_eq!(
      Notification::parse(&line),
      Some(Notification::ExtendedOutput {
        age: Duration::from_millis(age),
        data,
        pane,
      }),
    );
  }

  #[hegel::test(test_cases = 1000)]
  fn invalid_text_is_rejected(tc: TestCase) {
    let prefix = tc.draw(generators::sampled_from(TEXT));
    let before = tc.draw(generators::text());

    let invalid = tc.draw(generators::sampled_from(
      [0xc0, 0xc1, 0xf5, 0xf8, 0xfc, 0xfe, 0xff].as_slice(),
    ));

    let after = tc.draw(generators::text());

    assert_eq!(
      Notification::parse(
        &[
          format!("%{prefix} {before}").as_bytes(),
          &[invalid],
          after.as_bytes(),
        ]
        .concat(),
      ),
      None,
    );
  }

  #[hegel::test(test_cases = 1000)]
  fn malformed_identifiers_are_rejected(tc: TestCase) {
    let (prefix, sigil) = tc.draw(generators::sampled_from(IDENTIFIED));
    let rest = tc.draw(generators::binary());

    let line = [
      format!("%{prefix} ").as_bytes(),
      &malformed_identifier(&tc, sigil),
      b" ",
      &rest,
    ]
    .concat();

    tc.note(&line.escape_ascii().to_string());

    assert_eq!(Notification::parse(&line), None);
  }

  #[hegel::test(test_cases = 1000)]
  fn output_round_trips(tc: TestCase) {
    let pane = tc.draw(generators::integers::<u32>());
    let data = tc.draw(generators::binary());

    let pane = PaneId(pane);

    let line =
      [format!("%output {pane} ").as_bytes(), &escape(&tc, &data)].concat();

    assert_eq!(
      Notification::parse(&line),
      Some(Notification::Output { data, pane }),
    );
  }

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

  #[hegel::test(test_cases = 1000)]
  fn subscriptions_round_trip(tc: TestCase) {
    let name = tc.draw(generators::text().exclude_characters(" ").min_size(1));

    let session = tc.draw(generators::integers::<u32>());
    let window = tc.draw(generators::optional(generators::integers::<u32>()));
    let index = tc.draw(generators::optional(generators::integers::<u32>()));
    let pane = tc.draw(generators::optional(generators::integers::<u32>()));
    let value = tc.draw(generators::text());

    let session = SessionId(session);
    let window = window.map(WindowId);
    let pane = pane.map(PaneId);

    let field =
      |field: Option<String>| field.unwrap_or_else(|| String::from("-"));

    let line = format!(
      "%subscription-changed {name} {session} {} {} {} : {value}",
      field(window.map(|window| window.to_string())),
      field(index.map(|index| index.to_string())),
      field(pane.map(|pane| pane.to_string())),
    );

    assert_eq!(
      Notification::parse(line.as_bytes()),
      Some(Notification::SubscriptionChanged {
        index,
        name,
        pane,
        session,
        value,
        window,
      }),
    );
  }

  #[hegel::test(test_cases = 1000)]
  fn trailing_text_is_preserved(tc: TestCase) {
    #[track_caller]
    fn case(prefix: &str, text: &str, expected: Notification) {
      assert_eq!(
        Notification::parse(format!("%{prefix} {text}").as_bytes()),
        Some(expected),
      );
    }

    let text = tc.draw(generators::text());

    case(
      "client-detached",
      &text,
      Notification::ClientDetached {
        client: text.clone(),
      },
    );

    case(
      "client-session-changed foo $1",
      &text,
      Notification::ClientSessionChanged {
        client: "foo".into(),
        name: text.clone(),
        session: SessionId(1),
      },
    );

    case(
      "config-error",
      &text,
      Notification::ConfigError {
        error: text.clone(),
      },
    );

    case(
      "exit",
      &text,
      Notification::Exit {
        reason: (!text.is_empty()).then(|| text.clone()),
      },
    );

    case(
      "layout-change @1 foo bar",
      &text,
      Notification::LayoutChange {
        flags: text.clone(),
        layout: "foo".into(),
        visible_layout: "bar".into(),
        window: WindowId(1),
      },
    );

    case(
      "message",
      &text,
      Notification::Message {
        message: text.clone(),
      },
    );

    case(
      "paste-buffer-changed",
      &text,
      Notification::PasteBufferChanged { name: text.clone() },
    );

    case(
      "paste-buffer-deleted",
      &text,
      Notification::PasteBufferDeleted { name: text.clone() },
    );

    case(
      "session-changed $1",
      &text,
      Notification::SessionChanged {
        name: text.clone(),
        session: SessionId(1),
      },
    );

    case(
      "session-renamed $1",
      &text,
      Notification::SessionRenamed {
        name: text.clone(),
        session: SessionId(1),
      },
    );

    case(
      "unlinked-window-renamed @1",
      &text,
      Notification::UnlinkedWindowRenamed {
        name: text.clone(),
        window: WindowId(1),
      },
    );

    case(
      "window-renamed @1",
      &text,
      Notification::WindowRenamed {
        name: text.clone(),
        window: WindowId(1),
      },
    );
  }

  #[hegel::test(test_cases = 1000)]
  fn unknown_notifications_are_preserved(tc: TestCase) {
    let near = tc.draw(generators::sampled_from(NAMES));
    let tail = tc.draw(generators::binary().min_size(1));

    let line = if tc.draw(generators::booleans()) {
      [b"%", near.as_bytes(), &tail].concat()
    } else {
      [b"%".as_slice(), &tail].concat()
    };

    let name = line[1..].split(|&byte| byte == b' ').next().unwrap();

    tc.assume(!NAMES.iter().any(|known| known.as_bytes() == name));

    assert_eq!(
      Notification::parse(&line),
      Some(Notification::Unknown { line: line.clone() }),
    );
  }
}
