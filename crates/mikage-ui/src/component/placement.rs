use super::*;

const WIDTH: f32 = 320.0;

fn choice(
  theme: &Theme,
  key: &str,
  name: &str,
  description: String,
  selected: bool,
) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .w_full()
    .px(space::SPACE_2)
    .py(space::SPACE_1_5)
    .gap(space::SPACE_2)
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .label(name)
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_0_5)
        .child(
          text(name.to_owned())
            .font(typography::UI_STRONG)
            .color(p.ink),
        )
        .child(
          text(description)
            .font(typography::CAPTION)
            .color(p.ink_secondary)
            .wrap_anywhere()
            .w_full(),
        ),
    )
    .child(
      el()
        .size(14.0, 18.0)
        .center()
        .children(selected.then(|| icon(&glyph::CHECK, 14.0).color(p.ink))),
    )
}

fn menu(s: &State, theme: &Theme, project: ProjectId, checkout: bool) -> El {
  let p = theme.palette;

  let root = &s.model.projects()[&project].root;

  let branch = s.branches.get(&project).and_then(Listing::ready);

  let files = match branch.map(|branches| &branches.current) {
    Some(Some(branch)) => format!("Your own files in {root}, on {branch}"),
    Some(None) => format!("Your own files in {root}, not on a branch"),
    None => format!("Your own files in {root}"),
  };

  col()
    .key("placement-menu")
    .w(WIDTH)
    .padding(space::SPACE_1)
    .gap(space::SPACE_0_5)
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.palette))
    .anchored("placement", Side::Top, Align::Start, 6.0)
    .cursor(Cursor::Default)
    .on_press(|_: &mut State| {})
    .child(
      choice(
        theme,
        "placement-worktree",
        "New worktree",
        "A separate copy on its own branch".into(),
        !checkout,
      )
      .on_press(move |s: &mut State| {
        if checkout {
          s.placement.clear();
        }

        s.close_popover();
      }),
    )
    .child(
      choice(
        theme,
        "placement-checkout",
        "Current checkout",
        files,
        checkout,
      )
      .on_press(move |s: &mut State| {
        s.placement.set(project, Placement::Checkout);
        s.close_popover();
      }),
    )
}

pub(crate) fn placement(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let project = s
    .hero()
    .filter(|project| s.model.scratch() != Some(*project))?;

  let checkout = s.placement(project) == Placement::Checkout;

  let label = if checkout {
    "Current checkout"
  } else {
    "New worktree"
  };

  let open = matches!(s.popover(), Some(Popover::Placement));

  let trigger = chip::chip(
    theme,
    Some(&glyph::FOLDER),
    label.into(),
    typography::UI,
    p.ink_tertiary,
  )
  .key("placement")
  .fill(if open {
    p.fill_hover
  } else {
    Color::TRANSPARENT
  })
  .label(format!("Workspace: {label}"))
  .help("Where the thread works")
  .on_press(move |s: &mut State| {
    if open {
      s.close_popover();
    } else {
      s.open_popover(Popover::Placement);
    }
  });

  let container = el().child(trigger);

  if !open {
    return Some(container);
  }

  let scrim = el()
    .key("placement-scrim")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .cursor(Cursor::Default)
    .on_press(|s: &mut State| s.close_popover());

  Some(
    container
      .portal("overlay", scrim)
      .portal("overlay", menu(s, theme, project, checkout)),
  )
}
