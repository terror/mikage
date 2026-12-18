use super::*;

pub(crate) const WIDTH: f32 = 280.0;

fn item(theme: &Theme, key: &str, glyph: &'static Icon, label: El) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .h(32.0)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_2_5)
    .center_y()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(icon(glyph, 16.0).color(p.ink_secondary))
    .child(label.grow(1.0).shrink().min_w(0.0))
}

pub(crate) fn details(s: &State, theme: &Theme, thread: &Thread) -> El {
  let p = theme.palette;

  let strong = p.ink.alpha(0.8);

  let worktree = thread.worktree.clone();

  let folder = thread
    .worktree
    .file_name()
    .unwrap_or(thread.worktree.as_str())
    .to_owned();

  let workspace = item(
    theme,
    "details-worktree",
    &glyph::FOLDER,
    text(folder)
      .font(typography::UI_STRONG)
      .color(p.ink_secondary)
      .truncate_middle(),
  )
  .w_full()
  .help("Reveal in Finder")
  .on_press({
    let worktree = worktree.clone();
    move |_: &mut State, tx: &mut Tx| {
      tx.reveal_path(&worktree).ok();
    }
  });

  let editor = s.editors.get(s.editor).copied().map(|editor| {
    let menu = s.editors.iter().enumerate().fold(
      PopupMenu::new(),
      |menu, (index, editor)| {
        menu.item(PopupItem::new(index.to_string(), editor.name))
      },
    );

    row()
      .w_full()
      .child(
        item(
          theme,
          "details-editor",
          &glyph::PENCIL,
          text(format!("Open in {}", editor.name))
            .font(typography::UI_STRONG)
            .color(strong)
            .truncate_fade(),
        )
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .corners([radius::MD, 0.0, 0.0, radius::MD])
        .on_press({
          let worktree = worktree.clone();
          move |_: &mut State| editor.open(&worktree)
        }),
      )
      .child(
        el()
          .key("details-editors")
          .size(32.0, 32.0)
          .center()
          .corners([0.0, radius::MD, radius::MD, 0.0])
          .hover_fill(p.fill_hover)
          .press_fill(p.fill_press)
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .label("Choose editor")
          .help("Choose editor")
          .child(
            icon(&glyph::CHEVRON, 12.0)
              .color(p.ink_tertiary)
              .rotate(FRAC_PI_2),
          )
          .on_press(move |_: &mut State, tx: &mut Tx| {
            tx.popup_menu(
              menu.clone(),
              "details-editors",
              |s: &mut State, picked, _| {
                if let Some(index) =
                  picked.and_then(|picked| picked.to_string().parse().ok())
                {
                  s.editor = index;
                }
              },
            );
          }),
      )
  });

  let (additions, deletions) = inspector::totals(&thread.changes);

  let changes = item(
    theme,
    "details-changes",
    &glyph::FILE,
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(text("Changes").font(typography::UI_STRONG).color(strong))
      .child(
        text("Uncommitted")
          .font(typography::UI)
          .color(p.ink_secondary)
          .grow(1.0)
          .shrink()
          .min_w(0.0),
      )
      .child(
        text(format!("+{additions}"))
          .font(typography::UI_STRONG)
          .color(p.diff_add_tinted),
      )
      .child(
        text(format!("−{deletions}"))
          .font(typography::UI_STRONG)
          .color(p.ink_secondary),
      ),
  )
  .w_full()
  .fill(if s.inspector == Visibility::Shown {
    p.fill_selected
  } else {
    Color::TRANSPARENT
  })
  .on_press(|s: &mut State| s.inspect());

  col()
    .key("details")
    .w(WIDTH)
    .padding(space::SPACE_2)
    .radius(radius::XL)
    .fill(p.surface_float.alpha(0.84))
    .box_shadow(shadow::well(p.line_strong))
    .child(workspace)
    .children(editor)
    .child(
      el()
        .w_full()
        .py(space::SPACE_2)
        .px(space::SPACE_1)
        .child(hairline(p.line)),
    )
    .child(changes)
}
