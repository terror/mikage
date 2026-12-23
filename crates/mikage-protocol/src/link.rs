use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Link {
  New {
    project: Option<String>,
    prompt: LinkedPrompt,
  },
  Thread(ThreadId),
}

impl Link {
  pub const SCHEME: &str = "mikage";

  const SCHEMES: [&str; 2] = [Self::SCHEME, "mikage-dev"];

  fn decode(s: &str) -> Result<String, LinkError> {
    let mut bytes = s.bytes();

    let mut decoded = Vec::with_capacity(s.len());

    while let Some(byte) = bytes.next() {
      decoded.push(match byte {
        b'%' => {
          let digit = |byte: Option<u8>| {
            char::from(byte?)
              .to_digit(16)
              .and_then(|digit| u8::try_from(digit).ok())
          };

          let high = digit(bytes.next()).context(link_error::Encoding)?;

          let low = digit(bytes.next()).context(link_error::Encoding)?;

          high << 4 | low
        }
        b'+' => b' ',
        byte => byte,
      });
    }

    String::from_utf8(decoded)
      .ok()
      .context(link_error::Encoding)
  }

  fn encode(s: &str) -> String {
    s.bytes()
      .map(|byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
          char::from(byte).to_string()
        } else {
          format!("%{byte:02X}")
        }
      })
      .collect()
  }
}

impl Display for Link {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}://", Self::SCHEME)?;

    match self {
      Self::New { project, prompt } => {
        write!(f, "new?prompt={}", Self::encode(prompt.text()))?;

        if let Some(project) = project {
          write!(f, "&project={}", Self::encode(project))?;
        }

        Ok(())
      }
      Self::Thread(thread) => write!(f, "threads/{thread}"),
    }
  }
}

impl FromStr for Link {
  type Err = LinkError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let (scheme, rest) = s.split_once("://").context(link_error::Scheme)?;

    ensure! {
      Self::SCHEMES
        .iter()
        .any(|known| scheme.eq_ignore_ascii_case(known)),
      link_error::Scheme,
    }

    let rest = rest.split_once('#').map_or(rest, |(rest, _)| rest);

    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));

    let path = path.strip_suffix('/').unwrap_or(path);

    match path.split('/').collect::<Vec<&str>>().as_slice() {
      ["new"] => {
        let mut project = None;

        let mut prompt = None;

        for pair in query.split('&') {
          let (name, value) = pair.split_once('=').unwrap_or((pair, ""));

          let slot = match Self::decode(name)?.as_str() {
            "project" => &mut project,
            "prompt" => &mut prompt,
            _ => continue,
          };

          if slot.is_none() {
            *slot = Some(Self::decode(value)?);
          }
        }

        Ok(Self::New {
          project: project
            .map(|project| project.trim().to_owned())
            .filter(|project| !project.is_empty()),
          prompt: prompt.context(link_error::Prompt)?.parse()?,
        })
      }
      ["threads", id] => Ok(Self::Thread(
        id.parse().ok().context(link_error::Thread { id: *id })?,
      )),
      _ => link_error::Unknown { path }.fail(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<&str, &str>) {
      assert_eq!(
        s.parse::<Link>()
          .map(|link| link.to_string())
          .map_err(|error| error.to_string()),
        expected.map(str::to_owned).map_err(str::to_owned),
      );
    }

    let thread = "018f0000-0000-7000-8000-000000000000";

    case(
      &format!("mikage://threads/{thread}"),
      Ok(&format!("mikage://threads/{thread}")),
    );
    case(
      &format!("MIKAGE-dev://threads/{thread}/?foo#bar"),
      Ok(&format!("mikage://threads/{thread}")),
    );
    case("mikage://new?prompt=foo", Ok("mikage://new?prompt=foo"));
    case(
      "mikage://new/?baz=qux&project=+bar+&prompt=foo+%C3%A9%0Abar&prompt=baz",
      Ok("mikage://new?prompt=foo%20%C3%A9%0Abar&project=bar"),
    );
    case(
      "mikage://new?prompt=foo&project=",
      Ok("mikage://new?prompt=foo"),
    );
    case("foo", Err("not a mikage link"));
    case("https://new?prompt=foo", Err("not a mikage link"));
    case("mikage://", Err("unknown link ``"));
    case("mikage://settings/foo", Err("unknown link `settings/foo`"));
    case(
      &format!("mikage://threads/{thread}/foo"),
      Err(&format!("unknown link `threads/{thread}/foo`")),
    );
    case("mikage://threads/foo", Err("invalid thread id `foo`"));
    case("mikage://new", Err("link has no prompt"));
    case("mikage://new?prompt=", Err("link has no prompt"));
    case(
      "mikage://new?prompt=%zz",
      Err("link is not percent-encoded UTF-8"),
    );
    case(
      "mikage://new?prompt=%C3",
      Err("link is not percent-encoded UTF-8"),
    );
    case(
      "mikage://new?prompt=%4",
      Err("link is not percent-encoded UTF-8"),
    );
  }
}
