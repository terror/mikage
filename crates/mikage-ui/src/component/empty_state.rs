use super::*;

fn heading(s: &State, theme: &Theme, project: ProjectId) -> El {
  let p = theme.palette;

  if s.model.scratch() == Some(project) {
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

  let name = s.project_name(project);

  col()
    .w_full()
    .items_center()
    .child(
      row()
        .w_full()
        .flex_wrap()
        .center()
        .child(
          text("What should we build in ")
            .font(typography::DISPLAY)
            .color(p.ink_strong),
        )
        .child(
          row()
            .center_y()
            .child(
              el()
                .key("hero-project")
                .radius(radius::SM)
                .hover_fill(p.fill_hover)
                .label("Choose a project")
                .help("Choose a project")
                .child(
                  text(name)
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
        ),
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
        .help(
          s.keymap
            .help(Action::NewScratchThread, "New thread without a project"),
        )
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
  let content = col()
    .key("hero")
    .w_full()
    .max_w(composer::WIDTH)
    .items_center()
    .child(heading(s, theme, project))
    .child(
      composer::composer(s, theme, now, composer::WIDTH).mt(space::SPACE_5),
    );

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
      Some("add") => s.open_palette(Some(Page::Sources), tx),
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
