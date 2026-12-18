use super::*;

fn marker(theme: &Theme, status: PlanStatus) -> El {
  let p = theme.palette;

  let mark = match status {
    PlanStatus::Completed => icon(&glyph::CHECK, 12.0).color(p.ink_tertiary),
    PlanStatus::InProgress => {
      el().size(7.0, 7.0).radius(radius::FULL).fill(p.ink)
    }
    PlanStatus::Pending => el()
      .size(9.0, 9.0)
      .radius(radius::FULL)
      .border(1.5, p.line_strong),
  };

  el().size(16.0, 16.0).center().child(mark)
}

pub(crate) fn plan(theme: &Theme, key: String, entries: &[PlanEntry]) -> El {
  let p = theme.palette;

  let done = entries
    .iter()
    .filter(|entry| entry.status == PlanStatus::Completed)
    .count();

  col()
    .key(key)
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_1)
    .radius(radius::LG)
    .fill(p.surface_recessed)
    .box_shadow(shadow::well(p.line))
    .child(
      text(format!("Plan · {done} of {} done", entries.len()))
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .mb(space::SPACE_1),
    )
    .children(entries.iter().map(|entry| {
      row()
        .w_full()
        .gap(space::SPACE_2)
        .child(marker(theme, entry.status))
        .child(
          text(entry.content.clone())
            .font(typography::UI)
            .color(match entry.status {
              PlanStatus::Completed => p.ink_tertiary,
              PlanStatus::InProgress => p.ink,
              PlanStatus::Pending => p.ink_secondary,
            })
            .wrap()
            .shrink()
            .min_w(0.0),
        )
    }))
}
