use super::*;

fn heading(s: &State, theme: &Theme, project: ProjectId) -> El {
  let p = theme.palette;

  let current = s.model.projects().get(&project);

  if current.is_some_and(|project| project.scratch) {
    return col()
      .w_full()
      .items_center()
      .child(
        text("What should we work on?")
          .font(typography::DISPLAY)
          .color(p.ink_strong)
          .wrap()
          .align(Align::Center)
          .w_full()
          .px(space::SPACE_3),
      )
      .child(
        row()
          .key("hero-project")
          .h(28.0)
          .px(space::SPACE_2)
          .gap(space::SPACE_1)
          .center_y()
          .mt(space::SPACE_2)
          .radius(radius::SM)
          .hover_fill(p.fill_hover)
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .label("Choose a project")
          .child(
            text(mikage_protocol::Project::SCRATCH)
              .font(typography::BODY)
              .color(p.ink_secondary),
          )
          .child(
            icon(&glyph::CHEVRON, 12.0)
              .color(p.ink_tertiary)
              .rotate(FRAC_PI_2),
          )
          .on_press(move |s: &mut State, tx: &mut Tx| {
            switch(s, project, tx);
          }),
      );
  }

  let name = current.map_or_else(String::new, |project| project.name.clone());

  col()
    .w_full()
    .items_center()
    .child(
      row()
        .center_y()
        .child(
          text("What should we build in ")
            .font(typography::DISPLAY)
            .color(p.ink_strong),
        )
        .child(
          el()
            .key("hero-project")
            .radius(radius::SM)
            .hover_fill(p.fill_hover)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .label("Choose a project")
            .help("Choose a project")
            .child(
              text(name.clone())
                .font(typography::DISPLAY)
                .color(p.ink_strong)
                .text_decoration(
                  TextDecoration::underline(0..name.len())
                    .color(p.line_strong)
                    .thickness(1.0)
                    .offset(4.0),
                ),
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
              switch(s, project, tx);
            }),
        )
        .child(text("?").font(typography::DISPLAY).color(p.ink_strong)),
    )
    .child(
      el()
        .key("start-scratch")
        .h(24.0)
        .px(space::SPACE_2)
        .center()
        .mt(space::SPACE_2)
        .radius(radius::SM)
        .hover_fill(p.fill_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .help("New thread without a project  ⌥⌘N")
        .child(
          text("or start without a project")
            .font(typography::CAPTION)
            .color(p.ink_tertiary),
        )
        .on_press(|s: &mut State| s.start_scratch()),
    )
}

pub(crate) fn hero(
  s: &State,
  theme: &Theme,
  project: ProjectId,
  now: i64,
) -> El {
  let p = theme.palette;

  let recent = s.threads(project);

  let mut content = col()
    .key("hero")
    .w_full()
    .max_w(composer::WIDTH)
    .items_center()
    .child(heading(s, theme, project))
    .child(composer::composer(s, theme, now).mt(space::SPACE_5));

  if !recent.is_empty() {
    content = content.child(
      col()
        .w_full()
        .mt(space::SPACE_6)
        .px(space::SPACE_3)
        .gap(space::SPACE_0_5)
        .child(
          text("Recents")
            .font(typography::LABEL)
            .color(p.ink_tertiary)
            .px(space::SPACE_2)
            .pb(space::SPACE_1_5),
        )
        .children(recent.into_iter().take(3).map(|(thread, status)| {
          sidebar::thread_row(s, theme, ("recent", false), thread, status, now)
        })),
    );
  }

  col()
    .w_full()
    .grow(1.0)
    .min_h(0.0)
    .px(space::SPACE_6)
    .items_center()
    .child(el().grow(34.0))
    .child(content)
    .child(el().grow(66.0))
}

pub(crate) fn no_projects(theme: &Theme) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .grow(1.0)
    .min_h(0.0)
    .px(space::SPACE_6)
    .items_center()
    .child(el().grow(38.0))
    .child(
      col()
        .key("empty")
        .w_full()
        .max_w(420.0)
        .items_center()
        .child(logo::logo(72.0, p.ink_strong, p.bg_page, p.logo_cheek))
        .child(
          text("Point me at a folder.")
            .font(typography::DISPLAY)
            .color(p.ink_strong)
            .mt(space::SPACE_6),
        )
        .child(
          text(
            "mikage runs coding agents in your projects. \
             Each thread gets its own worktree.",
          )
          .font(typography::BODY)
          .color(p.ink_secondary)
          .wrap()
          .align(Align::Center)
          .w_full()
          .mt(space::SPACE_2),
        )
        .child(
          Button::new("open-folder", "Open folder…")
            .variant(ButtonVariant::Primary)
            .size(ButtonSize::Lg)
            .keys(&["⌘", "O"])
            .build(theme)
            .mt(space::SPACE_6)
            .on_press(|_: &mut State, tx: &mut Tx| State::browse(tx)),
        )
        .child(
          Button::new("start-scratch", "Start without a project")
            .variant(ButtonVariant::Quiet)
            .keys(&["⌥", "⌘", "N"])
            .build(theme)
            .mt(space::SPACE_3)
            .on_press(|s: &mut State| s.start_scratch()),
        ),
    )
    .child(el().grow(62.0))
}

fn switch(s: &State, current: ProjectId, tx: &mut Tx) {
  let menu = s
    .projects()
    .into_iter()
    .filter_map(|id| Some((id, s.model.projects().get(&id)?)))
    .filter(|(_, project)| !project.scratch)
    .fold(PopupMenu::new(), |menu, (id, project)| {
      menu.item(
        PopupItem::new(id.to_string(), project.name.clone())
          .checked(id == current),
      )
    })
    .separator()
    .item(
      PopupItem::new("scratch", mikage_protocol::Project::SCRATCH)
        .checked(s.model.scratch() == Some(current)),
    )
    .separator()
    .item(PopupItem::new("add", "Add project…"));

  tx.popup_menu(
    menu,
    "hero-project",
    |s: &mut State, picked, tx| match picked {
      Some("add") => State::browse(tx),
      Some("scratch") => s.start_scratch(),
      Some(id) => {
        if let Ok(project) = id.parse::<ProjectId>() {
          s.select(Selection::Project(project));
        }
      }
      None => {}
    },
  );
}
