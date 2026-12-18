use super::*;

pub(crate) fn hero(
  s: &State,
  theme: &Theme,
  project: ProjectId,
  now: i64,
) -> El {
  let p = theme.palette;

  let name = s
    .model
    .projects()
    .get(&project)
    .map_or_else(String::new, |project| project.name.clone());

  let recent = s.threads(project);

  let prefix = "What should we build in ";

  let underline = prefix.len()..prefix.len() + name.len();

  let mut content = col()
    .key("hero")
    .w_full()
    .max_w(composer::WIDTH)
    .child(
      text(format!("{prefix}{name}?"))
        .font(typography::DISPLAY)
        .color(p.ink_strong)
        .text_decoration(
          TextDecoration::underline(underline)
            .color(p.line_strong)
            .thickness(1.0)
            .offset(4.0),
        )
        .wrap()
        .align(Align::Center)
        .w_full()
        .px(space::SPACE_3),
    )
    .child(composer::composer(s, theme, now).mt(space::SPACE_5));

  if !recent.is_empty() {
    content = content.child(
      col()
        .w_full()
        .mt(space::SPACE_6)
        .px(space::SPACE_3)
        .gap(space::SPACE_0_5)
        .child(
          text(format!("Recent in {name}"))
            .font(typography::LABEL)
            .color(p.ink_tertiary)
            .px(space::SPACE_2)
            .pb(space::SPACE_1_5),
        )
        .children(recent.into_iter().take(3).map(|(thread, status)| {
          sidebar::thread_row(s, theme, "recent", thread, status, now)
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
          text("or type a path in the sidebar")
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .mt(space::SPACE_3),
        ),
    )
    .child(el().grow(62.0))
}
