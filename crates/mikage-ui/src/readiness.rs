use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Readiness {
  Attention,
  Checking,
  Missing,
  Ready,
  SignedOut,
}

impl Readiness {
  pub(crate) fn of(probe: Option<&Probe>) -> Option<Self> {
    let Some(probe) = probe else {
      return Some(Self::Checking);
    };

    match probe.status {
      ProbeStatus::Checking if probe.options.is_empty() => Some(Self::Checking),
      ProbeStatus::Checking | ProbeStatus::Ready => Some(match probe.support {
        Some(Support::Broken | Support::Unsupported) => Self::Attention,
        Some(Support::Limited | Support::Supported) | None => Self::Ready,
      }),
      ProbeStatus::Disabled => None,
      ProbeStatus::Error | ProbeStatus::Warning => Some(Self::Attention),
      ProbeStatus::Missing => Some(Self::Missing),
      ProbeStatus::Unauthenticated => Some(Self::SignedOut),
    }
  }

  pub(crate) fn rank(self) -> u8 {
    match self {
      Self::Attention => 2,
      Self::Checking => 3,
      Self::Missing => 4,
      Self::Ready => 0,
      Self::SignedOut => 1,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn of() {
    #[track_caller]
    fn case(
      status: ProbeStatus,
      support: Option<Support>,
      options: bool,
      expected: Option<Readiness>,
    ) {
      let options = if options {
        vec![ConfigOption {
          category: None,
          current: "foo".into(),
          id: "bar".into(),
          name: "baz".into(),
          values: Vec::new(),
        }]
      } else {
        Vec::new()
      };

      assert_eq!(
        Readiness::of(Some(&Probe {
          options,
          support,
          ..Probe::new(status)
        })),
        expected,
      );
    }

    assert_eq!(Readiness::of(None), Some(Readiness::Checking));

    case(
      ProbeStatus::Checking,
      None,
      false,
      Some(Readiness::Checking),
    );
    case(ProbeStatus::Checking, None, true, Some(Readiness::Ready));
    case(ProbeStatus::Disabled, None, false, None);
    case(ProbeStatus::Error, None, false, Some(Readiness::Attention));
    case(ProbeStatus::Missing, None, false, Some(Readiness::Missing));
    case(ProbeStatus::Ready, None, false, Some(Readiness::Ready));
    case(
      ProbeStatus::Ready,
      Some(Support::Broken),
      false,
      Some(Readiness::Attention),
    );
    case(
      ProbeStatus::Ready,
      Some(Support::Limited),
      false,
      Some(Readiness::Ready),
    );
    case(
      ProbeStatus::Unauthenticated,
      None,
      false,
      Some(Readiness::SignedOut),
    );
    case(
      ProbeStatus::Warning,
      None,
      false,
      Some(Readiness::Attention),
    );
  }
}
