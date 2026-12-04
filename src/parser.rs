use super::*;

#[derive(Debug, Default)]
pub struct Parser {
  block: Option<(Vec<u8>, Block)>,
}

impl Parser {
  pub fn parse(&mut self, line: &[u8]) -> Result<Option<Event>> {
    if let Some((guard, block)) = &mut self.block {
      let success = if line.strip_prefix(b"%end ") == Some(guard) {
        true
      } else if line.strip_prefix(b"%error ") == Some(guard) {
        false
      } else {
        block.output.push(line.into());
        return Ok(None);
      };

      return Ok(
        self
          .block
          .take()
          .map(|(_, block)| Event::Block(Block { success, ..block })),
      );
    }

    if let Some(guard) = line.strip_prefix(b"%begin ") {
      let mut fields = Fields(guard);

      fields.integer::<u64>().context(error::Parse { line })?;
      fields.integer::<u64>().context(error::Parse { line })?;

      self.block = Some((
        guard.into(),
        Block {
          flags: fields.integer().context(error::Parse { line })?,
          output: Vec::new(),
          success: false,
        },
      ));

      return Ok(None);
    }

    Ok(Some(Event::Notification(
      Notification::parse(line).context(error::Parse { line })?,
    )))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn blocks() {
    #[track_caller]
    fn case(lines: &[&[u8]], expected: Block) {
      let mut parser = Parser::default();

      let (last, lines) = lines.split_last().unwrap();

      for line in lines {
        assert_eq!(parser.parse(line).unwrap(), None);
      }

      assert_eq!(parser.parse(last).unwrap(), Some(Event::Block(expected)));
    }

    case(
      &[
        b"%begin 1 2 1",
        b"foo",
        b"%message bar",
        b"%end 1 3 1",
        b"%end 1 2 1",
      ],
      Block {
        flags: 1,
        output: vec![
          b"foo".into(),
          b"%message bar".into(),
          b"%end 1 3 1".into(),
        ],
        success: true,
      },
    );

    case(
      &[b"%begin 1 2 0", b"foo", b"%error 1 2 0"],
      Block {
        flags: 0,
        output: vec![b"foo".into()],
        success: false,
      },
    );
  }

  #[test]
  fn malformed() {
    #[track_caller]
    fn case(line: &[u8], expected: &str) {
      assert_eq!(
        Parser::default().parse(line).unwrap_err().to_string(),
        expected,
      );
    }

    case(b"foo", "malformed control mode line `foo`");
    case(b"%begin", "malformed control mode line `%begin`");
    case(b"%begin 1 2", "malformed control mode line `%begin 1 2`");
    case(b"%end 1 2 3", "malformed control mode line `%end 1 2 3`");
    case(
      b"%error 1 2 3",
      "malformed control mode line `%error 1 2 3`",
    );
    case(
      b"%begin 1 foo 2",
      "malformed control mode line `%begin 1 foo 2`",
    );
    case(b"%pause foo", "malformed control mode line `%pause foo`");
    case(b"%pause %-1", "malformed control mode line `%pause %-1`");
    case(
      b"%output %1 \\9",
      "malformed control mode line `%output %1 \\\\9`",
    );
    case(
      b"%message \xff",
      "malformed control mode line `%message \\xff`",
    );
  }

  #[test]
  fn notifications() {
    assert_eq!(
      Parser::default().parse(b"%sessions-changed").unwrap(),
      Some(Event::Notification(Notification::SessionsChanged)),
    );
  }
}
