use super::*;

#[derive(Debug, Default, PartialEq)]
pub struct Layout(pub BTreeMap<PaneId, Size>);

impl Layout {
  const DELIMITERS: [char; 5] = [',', '[', ']', '{', '}'];

  fn cell(&mut self, layout: &mut &str) -> Option<()> {
    let size = Self::separated(layout)?.parse().ok()?;

    Self::separated(layout)?.parse::<u32>().ok()?;
    Self::field(layout)?.parse::<u32>().ok()?;

    match Self::next(layout)? {
      ',' => {
        self
          .0
          .insert(PaneId(Self::field(layout)?.parse().ok()?), size);
      }
      '[' | '{' => loop {
        self.cell(layout)?;

        match Self::next(layout)? {
          ',' => {}
          ']' | '}' => break,
          _ => return None,
        }
      },
      _ => return None,
    }

    Some(())
  }

  fn field<'a>(layout: &mut &'a str) -> Option<&'a str> {
    let (field, rest) =
      layout.split_at(layout.find(Self::DELIMITERS).unwrap_or(layout.len()));

    *layout = rest;

    (!field.is_empty()).then_some(field)
  }

  fn next(layout: &mut &str) -> Option<char> {
    let mut characters = layout.chars();

    let next = characters.next()?;

    *layout = characters.as_str();

    Some(next)
  }

  fn parse(mut layout: &str) -> Option<Self> {
    let mut panes = Self::default();

    Self::separated(&mut layout)?;

    panes.cell(&mut layout)?;

    layout.is_empty().then_some(panes)
  }

  fn separated<'a>(layout: &mut &'a str) -> Option<&'a str> {
    let field = Self::field(layout)?;

    (Self::next(layout)? == ',').then_some(field)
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
    panes: &mut BTreeMap<PaneId, Size>,
  ) -> String {
    let columns = tc.draw_silent(generators::integers::<u16>());
    let rows = tc.draw_silent(generators::integers::<u16>());
    let x = tc.draw_silent(generators::integers::<u16>());
    let y = tc.draw_silent(generators::integers::<u16>());

    if depth == 0 || tc.draw_silent(generators::booleans()) {
      let pane = u32::try_from(panes.len()).unwrap();

      panes.insert(PaneId(pane), Size { columns, rows });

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
    case("b25d,80x24,0,0,0,");
    case("b25d,80x24,0,0,0}");
    case("b25d,80x24,foo,0,0");
    case("b25d,80x24,0,foo,0");
    case("b25d,80x24,0,0(0)");
    case("b25d,80x24,0,0{40x24,0,0,1");
    case("b25d,80x24,0,0{40x24,0,0,1(");
    case("b25d,80xfoo,0,0,0");
    case("b25d,foox24,0,0,0");
    case("b25d,80x24,0,0{}");
  }

  #[test]
  fn parsing() {
    #[track_caller]
    fn case(layout: &str, expected: &[(u32, &str)]) {
      assert_eq!(
        layout.parse::<Layout>().unwrap(),
        Layout(
          expected
            .iter()
            .map(|&(pane, size)| (PaneId(pane), size.parse().unwrap()))
            .collect(),
        ),
      );
    }

    case("b25d,80x24,0,0,0", &[(0, "80x24")]);

    case(
      "6891,24x6,0,0{12x6,0,0,0,11x6,13,0,1}",
      &[(0, "12x6"), (1, "11x6")],
    );

    case(
      "foo,9x9,0,0[9x4,0,0,3,9x4,0,5{4x4,0,5,10,4x4,5,5,11}]",
      &[(3, "9x4"), (10, "4x4"), (11, "4x4")],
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
