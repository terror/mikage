use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Builtin {
  Btw,
  Clear,
  Fork,
  Model,
  Side,
}

impl Builtin {
  pub(crate) const ALL: [Self; 5] =
    all![Self::Model, Self::Side, Self::Btw, Self::Fork, Self::Clear];

  pub(crate) fn available(self, at: Selection, s: &State) -> bool {
    match self {
      Self::Btw | Self::Side => s.clearable(at) && !s.beside(at),
      Self::Clear => s.clearable(at),
      Self::Fork => {
        s.clearable(at) && Action::ForkThread.available(at.thread(), s)
      }
      Self::Model => s.switchable(at),
    }
  }

  pub(crate) fn hides(
    at: Selection,
    command: &SlashCommand,
    s: &State,
  ) -> bool {
    Self::ALL.into_iter().any(|builtin| {
      let spec = builtin.spec();
      spec.name == command.name && spec.rival.hides(builtin.available(at, s))
    })
  }

  pub(crate) fn parse<'a>(
    at: Selection,
    text: &'a str,
    s: &State,
  ) -> Option<(Self, &'a str)> {
    let (name, argument) =
      text.split_once(char::is_whitespace).unwrap_or((text, ""));

    let name = name.strip_prefix('/')?;

    let argument = argument.trim();

    let builtin = Self::ALL
      .into_iter()
      .find(|builtin| builtin.spec().name.eq_ignore_ascii_case(name))?;

    let spec = builtin.spec();

    let ours = builtin.available(at, s)
      && (spec.argument.is_some() || argument.is_empty())
      && (spec.rival != Rival::Listed || !s.advertises(at, spec.name));

    ours.then_some((builtin, argument))
  }

  #[cfg(test)]
  fn row(self) -> String {
    let spec = self.spec();

    let usage = match spec.argument {
      Some(argument) => format!("/{} {argument}", spec.name),
      None => format!("/{}", spec.name),
    };

    format!("| `{usage}` | {} |", spec.description)
  }

  pub(crate) fn run(
    self,
    at: Selection,
    argument: &str,
    s: &mut State,
    tx: &mut Tx,
  ) {
    match self {
      Self::Btw | Self::Side => s.start_side_chat(argument),
      Self::Clear => s.freshen(at),
      Self::Fork => {
        if Action::ForkThread.perform(at.thread(), s, tx) {
          s.empty_text(at);
        }
      }
      Self::Model => {
        if s.switch_model(at, argument, tx) {
          s.empty_text(at);
        }
      }
    }
  }

  pub(crate) fn spec(self) -> BuiltinSpec {
    match self {
      Self::Btw => {
        BuiltinSpec::new("btw", "Same as /side").argument("QUESTION")
      }
      Self::Clear => BuiltinSpec::new(
        "clear",
        "Start a fresh session; earlier messages stay visible",
      ),
      Self::Fork => BuiltinSpec::new("fork", "Fork from the last response")
        .rival(Rival::Hidden),
      Self::Model => {
        BuiltinSpec::new("model", "Switch response model for this thread")
          .argument("NAME")
          .rival(Rival::Listed)
      }
      Self::Side => {
        BuiltinSpec::new("side", "Ask a side question in a new side chat")
          .argument("QUESTION")
      }
    }
  }

  pub(crate) fn waits(self) -> bool {
    match self {
      Self::Btw | Self::Side => true,
      Self::Clear | Self::Fork | Self::Model => false,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn documented() {
    assert_eq!(
      include_str!("../../../docs/reference/shortcuts.md")
        .lines()
        .filter(|line| line.starts_with("| `/"))
        .collect::<Vec<&str>>(),
      Builtin::ALL.map(Builtin::row),
    );
  }
}
