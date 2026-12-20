use super::*;

#[derive(
  Clone,
  Copy,
  Debug,
  DeserializeFromStr,
  EnumDiscriminants,
  Eq,
  Ord,
  PartialEq,
  PartialOrd,
  SerializeDisplay,
)]
#[strum_discriminants(
  name(ScopeKind),
  derive(IntoStaticStr, Serialize),
  serde(rename_all = "kebab-case"),
  strum(serialize_all = "kebab-case")
)]
pub enum Scope {
  Global,
  Project(ProjectId),
}

impl Scope {
  #[must_use]
  pub fn chain(self) -> Vec<Self> {
    match self {
      Self::Global => vec![Self::Global],
      Self::Project(_) => vec![self, Self::Global],
    }
  }
}

impl Display for Scope {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Global => write!(f, "global"),
      Self::Project(project) => write!(f, "project:{project}"),
    }
  }
}

impl From<Option<ProjectId>> for Scope {
  fn from(project: Option<ProjectId>) -> Self {
    project.map_or(Self::Global, Self::Project)
  }
}

impl FromStr for Scope {
  type Err = ScopeError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    if s == "global" {
      return Ok(Self::Global);
    }

    s.strip_prefix("project:")
      .and_then(|project| project.parse().ok())
      .map(Self::Project)
      .context(scope_error::Invalid { scope: s })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Option<Scope>) {
      assert_eq!(s.parse::<Scope>().ok(), expected);

      if let Some(expected) = expected {
        assert_eq!(expected.to_string(), s);
      }
    }

    let project = ProjectId::generate();

    case("global", Some(Scope::Global));
    case(&format!("project:{project}"), Some(Scope::Project(project)));
    case("project:foo", None);
    case("foo", None);

    assert_eq!(
      "foo".parse::<Scope>().unwrap_err().to_string(),
      "invalid scope `foo`: expected `global` or `project:ID`",
    );
  }
}
