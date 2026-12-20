use super::*;

fn label(entries: &[PlanEntry]) -> String {
  let done = entries
    .iter()
    .filter(|entry| entry.status == PlanStatus::Completed)
    .count();

  let tally = format!("Tasks {done}/{}", entries.len());

  match entries
    .iter()
    .find(|entry| entry.status == PlanStatus::InProgress)
  {
    Some(entry) => format!("{tally} · {}", entry.content),
    None => tally,
  }
}

fn marker(theme: &Theme, status: PlanStatus) -> El {
  let p = theme.palette;

  let mark = match status {
    PlanStatus::Completed => icon(&glyph::CHECK, 12.0).color(p.ink_tertiary),
    PlanStatus::InProgress => el()
      .size(11.0, 11.0)
      .center()
      .radius(radius::FULL)
      .border(1.5, p.ink)
      .child(el().size(5.0, 5.0).radius(radius::FULL).fill(p.ink)),
    PlanStatus::Pending => el()
      .size(9.0, 9.0)
      .radius(radius::FULL)
      .border(1.5, p.line_strong),
  };

  el().size(16.0, 16.0).center().child(mark)
}

pub(crate) fn plan(
  s: &State,
  theme: &Theme,
  key: String,
  entries: &[PlanEntry],
) -> El {
  let p = theme.palette;

  let open = s.expanded.contains(&key);

  let header = work::disclosure(
    s,
    theme,
    key,
    Some(work::lane(&glyph::ROWS, p.ink_tertiary)),
    label(entries),
  );

  if !open {
    return header;
  }

  col().w_full().child(header).child(work::rail(
    theme,
    col()
      .w_full()
      .py(space::SPACE_1)
      .gap(space::SPACE_1)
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
      })),
  ))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn label() {
    #[track_caller]
    fn case(statuses: &[PlanStatus], expected: &str) {
      assert_eq!(
        super::label(
          &statuses
            .iter()
            .enumerate()
            .map(|(i, &status)| PlanEntry {
              content: format!("foo{i}"),
              status,
            })
            .collect::<Vec<PlanEntry>>(),
        ),
        expected,
      );
    }

    case(&[], "Tasks 0/0");
    case(&[PlanStatus::Completed, PlanStatus::Pending], "Tasks 1/2");
    case(
      &[
        PlanStatus::Completed,
        PlanStatus::InProgress,
        PlanStatus::InProgress,
      ],
      "Tasks 1/3 · foo1",
    );
  }
}
