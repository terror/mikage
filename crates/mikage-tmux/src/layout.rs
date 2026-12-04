use super::*;

#[derive(Debug, PartialEq)]
pub struct Layout(pub BTreeMap<PaneId, (u16, u16)>);

impl Layout {
  const DELIMITERS: [char; 5] = [',', '[', ']', '{', '}'];

  fn parse(layout: &str) -> Option<Self> {
    let mut cells = layout.split_inclusive(Self::DELIMITERS).skip(1);

    let mut panes = BTreeMap::new();

    while let Some(cell) = cells.next() {
      let Some((columns, rows)) =
        cell.trim_end_matches(Self::DELIMITERS).split_once('x')
      else {
        continue;
      };

      cells.next()?;

      if !cells.next()?.ends_with(',') {
        continue;
      }

      let pane = cells.next()?.trim_end_matches(Self::DELIMITERS);

      panes.insert(
        PaneId(pane.parse().ok()?),
        (columns.parse().ok()?, rows.parse().ok()?),
      );
    }

    (!panes.is_empty()).then_some(Self(panes))
  }
}

impl FromStr for Layout {
  type Err = Error;

  fn from_str(layout: &str) -> Result<Self> {
    Self::parse(layout).context(error::Parse { line: layout })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(
    tc: &TestCase,
    depth: u8,
    panes: &mut BTreeMap<PaneId, (u16, u16)>,
  ) -> String {
    let columns = tc.draw_silent(generators::integers::<u16>());
    let rows = tc.draw_silent(generators::integers::<u16>());
    let x = tc.draw_silent(generators::integers::<u16>());
    let y = tc.draw_silent(generators::integers::<u16>());

    if depth == 0 || tc.draw_silent(generators::booleans()) {
      let pane = u32::try_from(panes.len()).unwrap();

      panes.insert(PaneId(pane), (columns, rows));

      return format!("{columns}x{rows},{x},{y},{pane}");
    }

    let (open, close) = if tc.draw_silent(generators::booleans()) {
      ('{', '}')
    } else {
      ('[', ']')
    };

    let count =
      tc.draw_silent(generators::integers::<u8>().min_value(2).max_value(3));

    let children = (0..count)
      .map(|_| render(tc, depth - 1, panes))
      .collect::<Vec<String>>()
      .join(",");

    format!("{columns}x{rows},{x},{y}{open}{children}{close}")
  }

  #[test]
  fn malformed() {
    #[track_caller]
    fn case(layout: &str) {
      assert_eq!(
        layout.parse::<Layout>().unwrap_err().to_string(),
        format!("malformed control mode line `{layout}`"),
      );
    }

    case("");
    case("foo");
    case("b25d,80x24,0");
    case("b25d,80x24,0,0");
    case("b25d,80x24,0,0,");
    case("b25d,80x24,0,0,foo");
    case("b25d,80xfoo,0,0,0");
    case("b25d,foox24,0,0,0");
    case("b25d,80x24,0,0{}");
  }

  #[test]
  fn parsing() {
    #[track_caller]
    fn case(layout: &str, expected: &[(u32, (u16, u16))]) {
      assert_eq!(
        layout.parse::<Layout>().unwrap(),
        Layout(
          expected
            .iter()
            .map(|&(pane, size)| (PaneId(pane), size))
            .collect(),
        ),
      );
    }

    case("b25d,80x24,0,0,0", &[(0, (80, 24))]);

    case(
      "6891,24x6,0,0{12x6,0,0,0,11x6,13,0,1}",
      &[(0, (12, 6)), (1, (11, 6))],
    );

    case(
      "foo,9x9,0,0[9x4,0,0,3,9x4,0,5{4x4,0,5,10,4x4,5,5,11}],",
      &[(3, (9, 4)), (10, (4, 4)), (11, (4, 4))],
    );
  }

  #[hegel::test]
  fn rendered_layouts_are_parsed(tc: TestCase) {
    let depth = tc.draw(generators::integers::<u8>().max_value(3));

    let mut panes = BTreeMap::new();

    let layout = format!("foo,{}", render(&tc, depth, &mut panes));

    tc.note(&layout);

    assert_eq!(layout.parse::<Layout>().unwrap(), Layout(panes));
  }
}
