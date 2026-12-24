use super::*;

pub(crate) const BOX: &str = "review-box";

pub(crate) const FIELD: &str = "review-comment";

fn card(theme: &Theme) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .radius(radius::MD)
    .fill(p.surface_float)
    .box_shadow(shadow::ring(p.line_strong))
}

pub(crate) fn docked(s: &State, theme: &Theme, thread: ThreadId) -> Option<El> {
  let writing = s.review(thread).writing.as_ref()?;

  let held = match s.surface()? {
    Surface::Diff => s.diff.holds(writing.id) && !s.diff.loading(thread),
    Surface::File => s.file.holds(writing.id),
  };

  if held {
    return None;
  }

  Some(
    col()
      .w_full()
      .pt(space::SPACE_1)
      .child(
        row()
          .w_full()
          .h(28.0)
          .px(space::SPACE_3)
          .gap(space::SPACE_2)
          .center_y()
          .children(place(theme, &writing.quote)),
      )
      .child(editor(theme, writing)),
  )
}

fn editor(theme: &Theme, writing: &CommentBox) -> El {
  let p = theme.palette;

  let field = text_input(&writing.text, typography::UI)
    .key(FIELD)
    .label("Comment")
    .placeholder("Add a comment…", p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .wrap_anywhere()
    .return_inserts_newline(true)
    .on_edit_opt(|s: &mut State| {
      let thread = s.thread()?;
      Some(&mut s.review_mut(thread).writing.as_mut()?.text)
    })
    .on_submit(|s: &mut State, tx: &mut Tx| s.save_comment(tx));

  let cancel = Button::new("review-box/cancel", "Cancel")
    .size(ButtonSize::Sm)
    .variant(ButtonVariant::Quiet)
    .build(theme)
    .on_press(|s: &mut State, tx: &mut Tx| s.cancel_comment(tx));

  let save = Button::new("review-box/save", "Comment")
    .size(ButtonSize::Sm)
    .variant(ButtonVariant::Primary)
    .build(theme);

  let save = if writing.is_blank() {
    save.opacity(0.4)
  } else {
    save.on_press(|s: &mut State, tx: &mut Tx| s.save_comment(tx))
  };

  margin().child(
    card(theme)
      .key(BOX)
      .focus_within_ring(0.5, -0.5, p.focus)
      .child(
        col()
          .w_full()
          .px(space::SPACE_3)
          .pt(space::SPACE_2_5)
          .pb(space::SPACE_1)
          .child(auto_grow(field, 2, 9))
          .cursor(Cursor::Text)
          .on_press(|_: &mut State, tx: &mut Tx| tx.focus(FIELD, false)),
      )
      .child(
        row()
          .w_full()
          .pl(space::SPACE_3)
          .pr(space::SPACE_2)
          .pb(space::SPACE_2)
          .gap(space::SPACE_1)
          .center_y()
          .child(
            text("⌘↩ to add")
              .font(typography::CAPTION)
              .color(p.ink_tertiary)
              .truncate_fade()
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .child(cancel)
          .child(save),
      ),
  )
}

fn margin() -> El {
  col().w_full().px(space::SPACE_3).py(space::SPACE_2)
}

pub(crate) fn note(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  id: ReviewCommentId,
) -> El {
  let review = s.review(thread);

  if let Some(writing) =
    review.writing.as_ref().filter(|writing| writing.id == id)
  {
    return editor(theme, writing);
  }

  review
    .comment(id)
    .map_or_else(el, |comment| saved(theme, thread, comment))
}

fn place(theme: &Theme, quote: &Quote) -> [El; 3] {
  let p = theme.palette;

  [
    icon(&glyph::MESSAGE, 14.0).color(p.ink_tertiary),
    text(quote.name().to_owned())
      .font(typography::ROW_STRONG)
      .color(p.ink)
      .truncate_fade()
      .shrink(),
    text(quote.label())
      .font(typography::CAPTION)
      .color(p.ink_tertiary)
      .truncate_fade()
      .grow(1.0)
      .shrink()
      .min_w(0.0),
  ]
}

fn remove(
  theme: &Theme,
  thread: ThreadId,
  key: String,
  id: ReviewCommentId,
) -> El {
  icon_button::tinted(
    theme,
    key,
    (&glyph::CROSS, 12.0, theme.palette.ink_secondary),
    24.0,
    "Remove comment",
  )
  .on_press(move |s: &mut State| s.remove_comment(thread, id))
}

fn saved(theme: &Theme, thread: ThreadId, comment: &ReviewComment) -> El {
  let p = theme.palette;

  let id = comment.id;

  margin().child(
    card(theme).child(
      row()
        .key(format!("note-{id}"))
        .w_full()
        .pl(space::SPACE_3)
        .pr(space::SPACE_1_5)
        .py(space::SPACE_1_5)
        .gap(space::SPACE_2)
        .items_start()
        .radius(radius::MD)
        .hover_fill(p.fill_hover)
        .hover_group()
        .label("Edit comment")
        .child(
          el()
            .h(24.0)
            .center_y()
            .child(icon(&glyph::MESSAGE, 14.0).color(p.ink_tertiary)),
        )
        .child(
          text(comment.text.clone())
            .font(typography::UI)
            .color(p.ink)
            .wrap_anywhere()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .py(space::SPACE_1),
        )
        .child(
          remove(theme, thread, format!("note-{id}/remove"), id)
            .group_opacity(0.0, 1.0),
        )
        .on_press(move |s: &mut State, tx: &mut Tx| s.edit_comment(id, tx)),
    ),
  )
}

pub(crate) fn staged(
  theme: &Theme,
  thread: ThreadId,
  comment: &ReviewComment,
) -> El {
  let id = comment.id;

  row()
    .key(format!("comment-{id}"))
    .w_full()
    .h(28.0)
    .gap(space::SPACE_2)
    .center_y()
    .label(format!("{} {}", comment.quote.path, comment.quote.label()))
    .help(comment.text.clone())
    .children(place(theme, &comment.quote))
    .child(remove(theme, thread, format!("comment-{id}/remove"), id))
    .on_press(move |s: &mut State, tx: &mut Tx| s.open_comment(thread, id, tx))
}
