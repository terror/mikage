use super::*;

#[derive(Debug, Default)]
pub struct Parser {
  seal: Option<Seal>,
  state: State,
}

impl Parser {
  fn begin(&mut self, line: &[u8]) -> Result<Vec<Event>> {
    let Some(guard) = line.strip_prefix(b"%begin ") else {
      return Ok(vec![Event::Notification(
        Notification::parse(line).context(error::Parse { line })?,
      )]);
    };

    let mut fields = Fields(guard);

    fields.integer::<u64>().context(error::Parse { line })?;
    fields.integer::<u64>().context(error::Parse { line })?;

    self.state = State::Block {
      block: Block {
        flags: fields.integer().context(error::Parse { line })?,
        output: Vec::new(),
        success: false,
      },
      guard: guard.into(),
    };

    Ok(Vec::new())
  }

  pub fn parse(&mut self, line: &[u8]) -> Result<Vec<Event>> {
    match mem::take(&mut self.state) {
      State::Block { mut block, guard } => {
        if let Some(seal) = self.seal.as_ref().filter(|_| block.control()) {
          if *seal == *line {
            return self.unseal(block, guard);
          }
        } else if let Some(success) = Self::terminator(line, &guard) {
          return Ok(vec![Event::Block(Block { success, ..block })]);
        }

        block.output.push(line.into());

        self.state = State::Block { block, guard };

        Ok(Vec::new())
      }
      State::Idle => self.begin(line),
      State::Seal { guard } => {
        ensure!(
          Self::terminator(line, &guard) == Some(true),
          error::Parse { line },
        );

        Ok(Vec::new())
      }
    }
  }

  pub(crate) fn sealed(seal: Seal) -> Self {
    Self {
      seal: Some(seal),
      state: State::Idle,
    }
  }

  fn terminator(line: &[u8], guard: &[u8]) -> Option<bool> {
    if line.strip_prefix(b"%end ") == Some(guard) {
      Some(true)
    } else if line.strip_prefix(b"%error ") == Some(guard) {
      Some(false)
    } else {
      None
    }
  }

  fn unseal(&mut self, mut block: Block, guard: Vec<u8>) -> Result<Vec<Event>> {
    let Some(begin) = block.output.pop() else {
      self.state = State::Seal { guard };
      return Ok(Vec::new());
    };

    let (end, success) = block
      .output
      .iter()
      .enumerate()
      .rev()
      .find_map(|(index, line)| Some((index, Self::terminator(line, &guard)?)))
      .context(error::Parse {
        line: begin.as_slice(),
      })?;

    let rest = block.output.drain(end..).skip(1).collect::<Output>();

    let mut events = vec![Event::Block(Block { success, ..block })];

    let mut parser = Self::default();

    for line in rest.iter().chain([&begin]) {
      events.extend(parser.parse(line)?);
    }

    let State::Block { guard, .. } = parser.state else {
      return error::Parse { line: begin }.fail();
    };

    self.state = State::Seal { guard };

    Ok(events)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[hegel::test]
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
        [],
      );

      for line in &output {
        assert_eq!(parser.parse(line).unwrap(), []);
      }

      assert_eq!(
        parser.parse(terminator.as_bytes()).unwrap(),
        [Event::Block(Block {
          flags,
          output,
          success,
        })],
      );

      assert_eq!(
        parser.parse(b"%sessions-changed").unwrap(),
        [Event::Notification(Notification::SessionsChanged)],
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
        assert_eq!(parser.parse(line).unwrap(), []);
      }

      assert_eq!(parser.parse(last).unwrap(), [Event::Block(expected)]);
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

  #[hegel::test]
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

  #[hegel::test]
  fn lines_without_percent_are_preserved(tc: TestCase) {
    let line = tc.draw(generators::binary());

    tc.assume(!line.starts_with(b"%"));

    assert_eq!(
      Parser::default().parse(&line).unwrap(),
      [Event::Notification(Notification::Unknown { line })],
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

  #[hegel::test]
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
  fn malformed_seals() {
    #[track_caller]
    fn case(lines: &[&[u8]], expected: &str) {
      let mut parser = Parser::sealed(Seal("foo".into()));

      let (last, lines) = lines.split_last().unwrap();

      for line in lines {
        parser.parse(line).unwrap();
      }

      assert_eq!(parser.parse(last).unwrap_err().to_string(), expected);
    }

    case(
      &[b"%begin 1 2 1", b"foo", b"bar"],
      "malformed control mode line `bar`",
    );
    case(
      &[b"%begin 1 2 1", b"foo", b"%end 1 3 1"],
      "malformed control mode line `%end 1 3 1`",
    );
    case(
      &[b"%begin 1 2 1", b"foo", b"%error 1 2 1"],
      "malformed control mode line `%error 1 2 1`",
    );
    case(
      &[b"%begin 1 2 1", b"bar", b"%begin 1 3 1", b"foo"],
      "malformed control mode line `%begin 1 3 1`",
    );
    case(
      &[b"%begin 1 2 1", b"%end 1 2 1", b"%sessions-changed", b"foo"],
      "malformed control mode line `%sessions-changed`",
    );
    case(
      &[
        b"%begin 1 2 1",
        b"%end 1 2 1",
        b"%pause foo",
        b"%begin 1 3 1",
        b"foo",
      ],
      "malformed control mode line `%pause foo`",
    );
  }

  #[test]
  fn notifications() {
    assert_eq!(
      Parser::default().parse(b"%sessions-changed").unwrap(),
      [Event::Notification(Notification::SessionsChanged)],
    );
  }

  #[hegel::test]
  fn sealed_blocks_are_framed(tc: TestCase) {
    let mut parser = Parser::sealed(Seal("foo".into()));

    let count = tc.draw(generators::integers::<u8>().max_value(3));

    for _ in 0..count {
      let time = tc.draw(generators::integers::<u64>());
      let number = tc.draw(generators::integers::<u64>());
      let flags = tc.draw(generators::integers::<u64>()) | 1;
      let seal = tc.draw(generators::integers::<u64>());
      let lines = tc.draw(generators::vecs(generators::binary()));
      let success = tc.draw(generators::booleans());
      let notifications = tc.draw(generators::integers::<usize>().max_value(2));

      let guard = format!("{time} {number} {flags}");

      let seal = format!("{time} {seal} 1");

      let output = lines
        .into_iter()
        .map(|line| {
          match tc.draw_silent(generators::integers::<u8>().max_value(5)) {
            0 => format!("%begin {guard}").into_bytes(),
            1 => format!("%end {guard}").into_bytes(),
            2 => format!("%error {guard}").into_bytes(),
            3 => format!("%begin {seal}").into_bytes(),
            4 => format!("%end {seal}").into_bytes(),
            _ => line,
          }
        })
        .collect::<Vec<Vec<u8>>>();

      tc.assume(output.iter().all(|line| line != b"foo"));

      let terminator = if success {
        format!("%end {guard}")
      } else {
        format!("%error {guard}")
      };

      assert_eq!(
        parser.parse(format!("%begin {guard}").as_bytes()).unwrap(),
        [],
      );

      for line in &output {
        assert_eq!(parser.parse(line).unwrap(), []);
      }

      assert_eq!(parser.parse(terminator.as_bytes()).unwrap(), []);

      for _ in 0..notifications {
        assert_eq!(parser.parse(b"%sessions-changed").unwrap(), []);
      }

      assert_eq!(
        parser.parse(format!("%begin {seal}").as_bytes()).unwrap(),
        [],
      );

      assert_eq!(
        parser.parse(b"foo").unwrap(),
        iter::once(Event::Block(Block {
          flags,
          output,
          success,
        }))
        .chain(
          iter::repeat_with(|| {
            Event::Notification(Notification::SessionsChanged)
          })
          .take(notifications)
        )
        .collect::<Vec<Event>>(),
      );

      assert_eq!(parser.parse(format!("%end {seal}").as_bytes()).unwrap(), [],);
    }
  }

  #[test]
  fn seals() {
    #[track_caller]
    fn case(lines: &[&[u8]], expected: &[Event]) {
      let mut parser = Parser::sealed(Seal("foo".into()));

      assert_eq!(
        lines
          .iter()
          .flat_map(|line| parser.parse(line).unwrap())
          .collect::<Vec<Event>>(),
        expected,
      );

      assert_eq!(
        parser.parse(b"%sessions-changed").unwrap(),
        [Event::Notification(Notification::SessionsChanged)],
      );
    }

    case(&[b"%begin 1 2 1", b"foo", b"%end 1 2 1"], &[]);

    case(
      &[b"%begin 1 2 0", b"foo", b"%end 1 2 0"],
      &[Event::Block(Block {
        flags: 0,
        output: vec![b"foo".into()],
        success: true,
      })],
    );

    case(
      &[
        b"%begin 1 2 1",
        b"bar",
        b"%end 1 2 1",
        b"baz",
        b"%error 1 2 1",
        b"%sessions-changed",
        b"%begin 1 3 1",
        b"foo",
        b"%end 1 3 1",
      ],
      &[
        Event::Block(Block {
          flags: 1,
          output: vec![b"bar".into(), b"%end 1 2 1".into(), b"baz".into()],
          success: false,
        }),
        Event::Notification(Notification::SessionsChanged),
      ],
    );

    case(
      &[
        b"%begin 1 2 1",
        b"%end 1 2 1",
        b"%begin 1 3 1",
        b"bar",
        b"%end 1 3 1",
        b"%begin 1 4 1",
        b"foo",
        b"%end 1 4 1",
      ],
      &[
        Event::Block(Block {
          flags: 1,
          output: Vec::new(),
          success: true,
        }),
        Event::Block(Block {
          flags: 1,
          output: vec![b"bar".into()],
          success: true,
        }),
      ],
    );
  }
}
