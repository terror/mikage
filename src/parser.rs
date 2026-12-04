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

  #[hegel::test(test_cases = 1000)]
  fn blocks_are_framed(tc: TestCase) {
    let mut parser = Parser::default();

    let count = tc.draw(generators::integers::<u8>().max_value(3));

    for _ in 0..count {
      let time = tc.draw(generators::integers::<u64>());
      let number = tc.draw(generators::integers::<u64>());
      let flags = tc.draw(generators::integers::<u64>());
      let lines = tc.draw(generators::vecs(generators::binary()));
      let success = tc.draw(generators::booleans());

      let guard = format!("{time} {number} {flags}");

      let output = lines
        .into_iter()
        .map(|line| {
          match tc.draw_silent(generators::integers::<u8>().max_value(4)) {
            0 => format!("%begin {guard}").into_bytes(),
            1 => [format!("%end {guard}").as_bytes(), &line, b"0"].concat(),
            2 => [format!("%error {guard}").as_bytes(), &line, b"0"].concat(),
            3 => [line.as_slice(), format!("%end {guard}").as_bytes()].concat(),
            _ => line,
          }
        })
        .collect::<Vec<Vec<u8>>>();

      let terminator = if success {
        format!("%end {guard}")
      } else {
        format!("%error {guard}")
      };

      tc.assume(output.iter().all(|line| {
        line != format!("%end {guard}").as_bytes()
          && line != format!("%error {guard}").as_bytes()
      }));

      assert_eq!(
        parser.parse(format!("%begin {guard}").as_bytes()).unwrap(),
        None,
      );

      for line in &output {
        assert_eq!(parser.parse(line).unwrap(), None);
      }

      assert_eq!(
        parser.parse(terminator.as_bytes()).unwrap(),
        Some(Event::Block(Block {
          flags,
          output,
          success,
        })),
      );

      assert_eq!(
        parser.parse(b"%sessions-changed").unwrap(),
        Some(Event::Notification(Notification::SessionsChanged)),
      );
    }
  }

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

  #[hegel::test(test_cases = 1000)]
  fn guards_outside_blocks_are_rejected(tc: TestCase) {
    let name = tc.draw(generators::sampled_from(["end", "error"].as_slice()));
    let guard = tc.draw(generators::optional(generators::binary()));

    let line = [Some(format!("%{name}").into_bytes()), guard]
      .into_iter()
      .flatten()
      .collect::<Vec<Vec<u8>>>()
      .join(&b' ');

    assert_eq!(
      Parser::default().parse(&line).unwrap_err().to_string(),
      format!("malformed control mode line `{}`", line.escape_ascii()),
    );
  }

  #[hegel::test(test_cases = 1000)]
  fn lines_without_percent_are_rejected(tc: TestCase) {
    let line = tc.draw(generators::binary());

    tc.assume(!line.starts_with(b"%"));

    assert_eq!(
      Parser::default().parse(&line).unwrap_err().to_string(),
      format!("malformed control mode line `{}`", line.escape_ascii()),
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

  #[hegel::test(test_cases = 1000)]
  fn malformed_guards_are_rejected(tc: TestCase) {
    let fields = tc.draw(
      generators::vecs(generators::integers::<u64>())
        .min_size(3)
        .max_size(3),
    );

    let count = tc.draw(generators::integers::<usize>().max_value(3));

    let mut fields = fields
      .into_iter()
      .map(|field| field.to_string().into_bytes())
      .collect::<Vec<Vec<u8>>>();

    if count < fields.len() {
      fields.truncate(count);
    } else {
      let index =
        tc.draw(generators::integers::<usize>().max_value(fields.len() - 1));

      fields[index] = malformed_integer(&tc, u64::MAX);
    }

    let line = [b"%begin".to_vec()]
      .into_iter()
      .chain(fields)
      .collect::<Vec<Vec<u8>>>()
      .join(&b' ');

    assert_eq!(
      Parser::default().parse(&line).unwrap_err().to_string(),
      format!("malformed control mode line `{}`", line.escape_ascii()),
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
