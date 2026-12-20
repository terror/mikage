use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Block {
  Card,
  Prose,
  Row,
  Rule,
}

impl Block {
  pub(crate) const INSET: f32 = space::SPACE_1;

  pub(crate) const TURN: f32 = space::SPACE_8;

  fn gap(self, below: Self) -> f32 {
    match (self, below) {
      (Self::Row, Self::Row) => 0.0,
      (_, Self::Rule) => space::SPACE_1,
      (Self::Rule, _) => space::SPACE_2,
      _ => space::SPACE_3,
    }
  }

  pub(crate) fn stack(blocks: Vec<(Self, El)>) -> Vec<El> {
    let mut above = None;

    blocks
      .into_iter()
      .map(|(block, el)| {
        let gap = above.map_or(0.0, |above: Self| above.gap(block));

        above = Some(block);

        el.mt(gap)
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn gap() {
    #[track_caller]
    fn case(above: Block, below: Block, expected: f32) {
      assert_eq!(above.gap(below), expected);
    }

    case(Block::Row, Block::Row, 0.0);
    case(Block::Prose, Block::Rule, 4.0);
    case(Block::Rule, Block::Row, 8.0);
    case(Block::Row, Block::Prose, 12.0);
    case(Block::Card, Block::Row, 12.0);
  }
}
