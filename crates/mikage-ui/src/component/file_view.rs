use super::*;

fn failed(theme: &Theme, path: &str, error: &str) -> El {
  let path = path.to_owned();

  col()
    .key("file-error")
    .w_full()
    .grow(1.0)
    .gap(space::SPACE_3)
    .px(space::SPACE_6)
    .center()
    .child(
      text(error.to_owned())
        .font(typography::CAPTION)
        .color(theme.palette.danger)
        .align(Align::Center)
        .wrap_anywhere()
        .max_w(320.0),
    )
    .child(
      Button::new("file-retry", "Try again")
        .variant(ButtonVariant::Quiet)
        .size(ButtonSize::Sm)
        .build(theme)
        .on_press(move |s: &mut State| s.open_file(path.clone(), None)),
    )
}

pub(crate) fn file_view(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  now: i64,
) -> El {
  let Some(file) = s.viewed() else {
    return el();
  };

  let body = match &file.body {
    FileBody::Binary => note(
      theme,
      "file-binary",
      "No preview for this file",
      Some(
        "This file is not UTF-8 text. Open it in another app to view its \
         contents.",
      ),
    ),
    FileBody::Failed(error) => failed(theme, &file.path, error),
    FileBody::Loading => note(theme, "file-loading", "Loading file…", None),
    FileBody::Text { .. } if file.lines() == 0 => {
      note(theme, "file-empty", "This file is empty.", None)
    }
    FileBody::Text { .. } if file.previewed() => preview(s, theme, file, now),
    FileBody::Text { .. } => lines(s, theme, thread),
  };

  let truncated =
    matches!(file.body, FileBody::Text { truncated: true }).then(|| {
      let shown = u64::try_from(file.text().map_or(0, str::len)).unwrap_or(0);

      row()
        .key("file-truncated")
        .w_full()
        .px(space::SPACE_3)
        .pb(space::SPACE_1_5)
        .child(
          text(format!(
            "Showing the first {} of {}.",
            Bytes(shown),
            Bytes(file.size)
          ))
          .font(typography::CAPTION)
          .color(theme.palette.ink_tertiary),
        )
    });

  col()
    .key("file-view")
    .w_full()
    .grow(1.0)
    .shrink()
    .min_h(0.0)
    .child(toolbar(s, theme, file, now))
    .children(truncated)
    .child(body)
}

fn lines(s: &State, theme: &Theme, thread: ThreadId) -> El {
  let p = theme.palette;

  let theme = *theme;

  let busy = s.review(thread).busy();

  DiffView::new(|s: &State| &s.file.state, |s: &mut State| &mut s.file.state)
    .key(Surface::File.key())
    .header_height(0.0)
    .sticky_headers(false)
    .focusable(true)
    .annotation(move |s: &State, note: &Annotation| {
      note
        .id
        .parse::<ReviewCommentId>()
        .map_or_else(|_| el(), |id| comment::note(s, &theme, thread, id))
    })
    .comment_filter(move |_, _| !busy)
    .on_comment(|s: &mut State, lines, tx| s.comment_on(lines, tx))
    .on_select(|s: &mut State, lines, tx| {
      if !tx.key_on_focused() {
        s.select_lines(lines, tx);
      }
    })
    .look(
      inspector::look(&theme)
        .added(p.bg_page, p.bg_page, Color::TRANSPARENT)
        .added_bar(Color::TRANSPARENT)
        .added_number(p.ink_tertiary),
    )
    .syntax_theme(*theme.syntax)
    .build(s, theme.kit)
}

fn note(theme: &Theme, key: &str, title: &str, detail: Option<&str>) -> El {
  let p = theme.palette;

  let (font, ink) = if detail.is_some() {
    (typography::UI_STRONG, p.ink)
  } else {
    (typography::CAPTION, p.ink_tertiary)
  };

  col()
    .key(key.to_owned())
    .w_full()
    .grow(1.0)
    .gap(space::SPACE_1_5)
    .px(space::SPACE_6)
    .center()
    .child(text(title.to_owned()).font(font).color(ink))
    .children(detail.map(|detail| {
      text(detail.to_owned())
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .align(Align::Center)
        .wrap()
        .max_w(320.0)
    }))
}

fn preview(s: &State, theme: &Theme, file: &FilePanel, now: i64) -> El {
  col()
    .key("file-preview")
    .w_full()
    .grow(1.0)
    .shrink()
    .min_h(0.0)
    .scroll(ScrollSpec::default())
    .child(
      el()
        .w_full()
        .px(space::SPACE_5)
        .pt(space::SPACE_2)
        .pb(space::SPACE_6)
        .child(transcript::answer(
          s,
          theme,
          format!("file-{}", file.path),
          file.text().unwrap_or_default(),
          false,
          now,
        )),
    )
}

fn toolbar(s: &State, theme: &Theme, file: &FilePanel, now: i64) -> El {
  let p = theme.palette;

  let path = file.path.clone();

  let open = s.editor().map_or_else(
    || "Reveal in Finder".into(),
    |editor| format!("Open in {}", editor.name()),
  );

  let text = matches!(file.body, FileBody::Text { .. });

  let rendered = file.rendered;

  let wrap = s.preferences.wrap;

  row()
    .key("file-toolbar")
    .w_full()
    .h(inspector::BAR)
    .pl(space::SPACE_3)
    .pr(space::SPACE_2)
    .gap(space::SPACE_1)
    .center_y()
    .child(
      row()
        .key("file-path")
        .min_w(0.0)
        .shrink()
        .label(path.clone())
        .on_secondary_press({
          let path = path.clone();
          move |s: &mut State, press, tx| {
            inspector::options(s, &path, press, tx);
          }
        })
        .child(
          self::text(path.clone())
            .font(typography::CAPTION)
            .color(p.ink)
            .truncate_middle()
            .shrink()
            .min_w(0.0),
        ),
    )
    .child(transcript::copy(
      theme,
      "file-copy".into(),
      &path,
      s.copied("file-copy", now),
      "Copy path",
    ))
    .child(el().grow(1.0))
    .children(text.then(|| {
      self::text(format!(
        "{} · {}",
        Count::new(file.lines(), "line", "lines"),
        Bytes(file.size)
      ))
      .key("file-meta")
      .font(inspector::STAT)
      .color(p.ink_tertiary)
      .mr(space::SPACE_1)
    }))
    .children((text && file.markdown()).then(|| {
      inspector::tool(
        theme,
        "file-render",
        &glyph::EYE,
        if rendered {
          "Show markdown source"
        } else {
          "Show rendered markdown"
        },
        rendered,
      )
      .on_press(|s: &mut State| s.file.rendered = !s.file.rendered)
    }))
    .children(file.lined().then(|| {
      inspector::tool(
        theme,
        "file-wrap",
        &glyph::WRAP,
        if wrap {
          "Disable word wrap"
        } else {
          "Enable word wrap"
        },
        wrap,
      )
      .on_press(|s: &mut State| s.toggle_wrap())
    }))
    .child(
      inspector::tool(theme, "file-open", &glyph::PENCIL, &open, false)
        .on_press(|s: &mut State, tx: &mut Tx| {
          if let Some(target) = s.reading() {
            s.open(&target, tx);
          }
        }),
    )
}
