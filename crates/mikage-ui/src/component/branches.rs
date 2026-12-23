use super::*;

const LIST: f32 = 224.0;

const ROW: f32 = 28.0;

fn choice(
  theme: &Theme,
  picker: &BranchPicker,
  choice: &BranchChoice,
  highlighted: bool,
  dimmed: bool,
) -> El {
  let p = theme.palette;

  let default = picker
    .listing
    .ready()
    .and_then(|branches| branches.default.as_ref());

  let (key, glyph, name, badge, enabled) = match choice {
    BranchChoice::Create(name) => (
      "branch-create".into(),
      Some(&glyph::PLUS),
      match picker.intent {
        BranchIntent::Commit => format!("Commit on \u{201c}{name}\u{201d}"),
        BranchIntent::Create | BranchIntent::Switch => {
          format!("Create branch \u{201c}{name}\u{201d}")
        }
      },
      None,
      !dimmed,
    ),
    BranchChoice::Current(name) => (
      format!("branch-row-{name}"),
      None,
      name.clone(),
      Some("current"),
      true,
    ),
    BranchChoice::Exists(name) => (
      "branch-exists".into(),
      None,
      format!("A branch named \u{201c}{name}\u{201d} already exists."),
      None,
      false,
    ),
    BranchChoice::Name => (
      "branch-name".into(),
      Some(&glyph::PLUS),
      "Create branch\u{2026}".into(),
      None,
      !dimmed,
    ),
    BranchChoice::Occupied(name) => (
      format!("branch-row-{name}"),
      None,
      name.clone(),
      Some("worktree"),
      false,
    ),
    BranchChoice::Switch(name) => (
      format!("branch-row-{name}"),
      None,
      name.clone(),
      (default == Some(name)).then_some("default"),
      !dimmed,
    ),
  };

  let ink = if enabled { p.ink } else { p.ink_tertiary };

  let item = selectable::selectable(
    row()
      .key(key)
      .w_full()
      .h(ROW)
      .px(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .radius(radius::MD),
    p,
    highlighted,
  )
  .label(name.clone())
  .children(glyph.map(|glyph| icon(glyph, 14.0).color(ink)))
  .child(
    text(name)
      .font(typography::UI)
      .color(ink)
      .truncate_middle()
      .grow(1.0)
      .shrink()
      .min_w(0.0),
  )
  .children(
    badge
      .map(|badge| text(badge).font(typography::CAPTION).color(p.ink_tertiary)),
  );

  let item = match choice {
    BranchChoice::Occupied(_) => item.help("Checked out in another worktree"),
    BranchChoice::Create(_)
    | BranchChoice::Current(_)
    | BranchChoice::Exists(_)
    | BranchChoice::Name
    | BranchChoice::Switch(_) => item,
  };

  if enabled {
    let choice = choice.clone();

    item
      .press_fill(p.fill_press)
      .on_press(move |s: &mut State, tx: &mut Tx| {
        s.choose_branch(choice.clone(), tx);
      })
  } else {
    item
  }
}

pub(crate) fn menu(
  s: &State,
  theme: &Theme,
  picker: &BranchPicker,
  anchor: &str,
) -> [El; 2] {
  let p = theme.palette;

  let blocked = s.switch_blocked(picker.thread);

  let choices = picker.choices();

  let highlighted = picker.pick.at(&picker.query.text, choices.len());

  let (glyph, label, placeholder) = match picker.intent {
    BranchIntent::Commit | BranchIntent::Create => {
      (&glyph::BRANCH, "New branch name", "New branch name")
    }
    BranchIntent::Switch => {
      (&glyph::SEARCH, "Search branches", "Search branches...")
    }
  };

  let field = text_input(&picker.query, typography::UI)
    .single_line()
    .key(BranchPicker::FIELD)
    .label(label)
    .placeholder(placeholder, p.ink_tertiary)
    .color(match picker.sent {
      None => p.ink,
      Some(_) => p.ink_tertiary,
    })
    .w_full()
    .on_edit_opt(|s: &mut State| s.branch_picker_mut()?.query_mut());

  let note = |key: &str, note: String| {
    text(note)
      .key(key)
      .font(typography::CAPTION)
      .color(p.ink_secondary)
      .wrap()
      .w_full()
      .px(space::SPACE_2)
      .py(space::SPACE_1_5)
  };

  let hint = match (picker.intent, &picker.listing) {
    (BranchIntent::Commit, _) => Some(
      "Creates the branch from the current commit, then commits your changes \
       on it.",
    ),
    (BranchIntent::Create, _) => Some("Starts from the current commit."),
    (BranchIntent::Switch, Listing::Failed) => {
      Some("Branches could not be listed.")
    }
    (BranchIntent::Switch, Listing::Loading) => Some("Loading branches..."),
    (BranchIntent::Switch, Listing::Ready(_)) => None,
  };

  let status = match (&picker.sent, blocked) {
    (Some(BranchChoice::Create(name)), _) => {
      Some(format!("Creating {name}\u{2026}"))
    }
    (Some(BranchChoice::Switch(name)), _) => {
      Some(format!("Switching to {name}\u{2026}"))
    }
    (
      Some(
        BranchChoice::Current(_)
        | BranchChoice::Exists(_)
        | BranchChoice::Name
        | BranchChoice::Occupied(_),
      )
      | None,
      blocked,
    ) => blocked.map(Into::into),
  };

  let dimmed = blocked.is_some() || picker.sent.is_some();

  let rows = choices.iter().enumerate().map(|(index, row)| {
    choice(theme, picker, row, index == highlighted, dimmed)
  });

  let scrim = el()
    .key("branch-scrim")
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .cursor(Cursor::Default)
    .on_press(|s: &mut State| s.close_popover());

  let menu = col()
    .key("branch-menu")
    .w(details::WIDTH - space::SPACE_2 * 2.0)
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.palette))
    .anchored(anchor, Side::Bottom, Align::Start, 6.0)
    .cursor(Cursor::Default)
    .on_press(|_: &mut State| {})
    .child(
      row()
        .w_full()
        .h(36.0)
        .px(space::SPACE_3)
        .gap(space::SPACE_2)
        .center_y()
        .child(icon(glyph, 14.0).color(p.ink_tertiary))
        .child(el().grow(1.0).shrink().min_w(0.0).child(field)),
    )
    .child(hairline(p.line))
    .child(
      col()
        .key("branch-rows")
        .w_full()
        .max_h(LIST)
        .padding(space::SPACE_1)
        .gap(space::SPACE_0_5)
        .children(rows)
        .children(hint.map(|hint| note("branch-hint", hint.into())))
        .scroll(ScrollSpec::default()),
    )
    .children(status.map(|status| {
      col().w_full().child(hairline(p.line)).child(
        el()
          .w_full()
          .padding(space::SPACE_1)
          .child(note("branch-status", status)),
      )
    }));

  [scrim, menu]
}
