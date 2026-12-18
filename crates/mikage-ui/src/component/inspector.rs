use super::*;

pub(crate) const WIDTH: f32 = 480.0;

const LINES: usize = 600;

fn hunks(patch: &str) -> Option<String> {
  let lines = patch
    .lines()
    .skip_while(|line| !line.starts_with("@@"))
    .collect::<Vec<&str>>();

  if lines.is_empty() {
    return None;
  }

  let shown = lines.iter().take(LINES).copied().collect::<Vec<&str>>();

  let hidden = lines.len() - shown.len();

  let more = if hidden == 0 {
    String::new()
  } else {
    format!("\n\n{hidden} more lines")
  };

  Some(format!("```diff\n{}\n```{more}", shown.join("\n")))
}

pub(crate) fn inspector(s: &State, theme: &Theme, thread: ThreadId) -> El {
  let p = theme.palette;

  let changes = s
    .model
    .threads()
    .get(&thread)
    .map_or(&[][..], |thread| thread.changes.as_slice());

  let diffs = s
    .diff
    .as_ref()
    .filter(|(id, _)| *id == thread)
    .map(|(_, files)| files.as_slice());

  let (additions, deletions) = totals(changes);

  let summary = match changes.len() {
    0 => "No changes".to_owned(),
    1 => format!("1 file  +{additions} −{deletions}"),
    n => format!("{n} files  +{additions} −{deletions}"),
  };

  let files = changes.iter().map(|change| {
    let diff = diffs
      .and_then(|diffs| diffs.iter().find(|diff| diff.path == change.path));

    col()
      .key(format!("change-{}", change.path))
      .w_full()
      .gap(space::SPACE_2)
      .child(
        row()
          .w_full()
          .gap(space::SPACE_2)
          .center_y()
          .child(
            text(change.path.clone())
              .font(typography::MONO_SM)
              .color(p.ink)
              .truncate_middle()
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .child(
            text(format!("+{}", change.additions))
              .font(typography::MONO_SM)
              .color(p.ink_secondary),
          )
          .child(
            text(format!("−{}", change.deletions))
              .font(typography::MONO_SM)
              .color(p.ink_tertiary),
          ),
      )
      .children(diff.map(|diff| {
        match hunks(&diff.patch) {
          Some(markdown) => transcript::answer(
            theme,
            format!("patch-{}", change.path),
            &markdown,
            false,
          ),
          None => text("Binary file")
            .font(typography::CAPTION)
            .color(p.ink_tertiary),
        }
      }))
  });

  col()
    .key("inspector")
    .w(WIDTH)
    .h_full()
    .min_h(0.0)
    .fill(p.bg_page)
    .child(
      row()
        .w_full()
        .h(header::HEIGHT)
        .px(space::SPACE_4)
        .gap(space::SPACE_2)
        .center_y()
        .window_drag()
        .child(text("Changes").font(typography::UI_STRONG).color(p.ink))
        .child(
          text(summary)
            .font(typography::CAPTION)
            .color(p.ink_tertiary)
            .grow(1.0),
        )
        .child(
          icon_button::icon_button(
            theme,
            "close-inspector",
            &glyph::CROSS,
            28.0,
            "Close changes",
          )
          .on_press(|s: &mut State| s.inspector = Visibility::Hidden),
        ),
    )
    .child(el().w_full().h(1.0).fill(p.line))
    .child(
      col()
        .key("inspector-files")
        .w_full()
        .px(space::SPACE_4)
        .py(space::SPACE_4)
        .gap(space::SPACE_6)
        .children(files)
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .shrink()
        .min_h(0.0),
    )
}

pub(crate) fn totals(changes: &[FileChange]) -> (u64, u64) {
  changes
    .iter()
    .fold((0, 0), |(additions, deletions), change| {
      (additions + change.additions, deletions + change.deletions)
    })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hunks() {
    #[track_caller]
    fn case(patch: &str, expected: Option<&str>) {
      assert_eq!(super::hunks(patch).as_deref(), expected);
    }

    case("Binary files a/foo and b/foo differ\n", None);

    case(
      "diff --git a/foo b/foo\n--- a/foo\n+++ b/foo\n@@ -1 +1 @@\n-bar\n+baz\n",
      Some("```diff\n@@ -1 +1 @@\n-bar\n+baz\n```"),
    );

    let long = format!("@@ -0,0 +1,601 @@\n{}", "+foo\n".repeat(LINES + 1));

    assert_eq!(
      super::hunks(&long).unwrap().lines().last(),
      Some("2 more lines"),
    );
  }
}
