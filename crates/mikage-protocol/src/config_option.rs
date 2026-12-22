use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ConfigOption {
  pub category: Option<Category>,
  pub current: String,
  pub id: String,
  pub name: String,
  pub values: Vec<ConfigValue>,
}

impl ConfigOption {
  pub fn ceiling<'a>(&'a self, value: &'a str) -> Option<&'a str> {
    if self.category != Some(Category::Mode)
      || self.values.iter().any(|candidate| candidate.value == value)
    {
      return Some(value);
    }

    let limit = Access::of(value);

    let ranked = self.values.iter().filter_map(|candidate| {
      Some((Access::of(&candidate.value)?, candidate.value.as_str()))
    });

    ranked
      .clone()
      .filter(|(access, _)| Some(*access) <= limit)
      .max()
      .or_else(|| ranked.min())
      .map(|(_, value)| value)
  }

  #[must_use]
  pub fn chosen<'a>(&'a self, config: &'a BTreeMap<String, String>) -> &'a str {
    config.get(&self.id).unwrap_or(&self.current)
  }

  #[must_use]
  pub fn label<'a>(&'a self, value: &'a str) -> &'a str {
    self
      .values
      .iter()
      .find(|candidate| candidate.value == value)
      .map_or(value, |candidate| candidate.name.as_str())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn ceiling() {
    #[track_caller]
    fn case(
      category: Category,
      values: &[&str],
      value: &str,
      expected: Option<&str>,
    ) {
      let option = ConfigOption {
        category: Some(category),
        current: String::new(),
        id: "foo".into(),
        name: "bar".into(),
        values: values
          .iter()
          .map(|value| ConfigValue {
            name: "baz".into(),
            value: (*value).into(),
          })
          .collect(),
      };

      assert_eq!(option.ceiling(value), expected);
    }

    let codex = ["read-only", "workspace-write", "agent", "agent-full-access"];

    case(Category::Mode, &["default", "plan"], "plan", Some("plan"));
    case(Category::Mode, &["foo"], "foo", Some("foo"));
    case(
      Category::Mode,
      &codex,
      "acceptEdits",
      Some("workspace-write"),
    );
    case(
      Category::Mode,
      &codex,
      "bypassPermissions",
      Some("agent-full-access"),
    );
    case(Category::Mode, &codex, "auto", Some("agent"));
    case(Category::Mode, &codex, "default", Some("read-only"));
    case(Category::Mode, &codex, "plan", Some("read-only"));
    case(
      Category::Mode,
      &["default", "acceptEdits", "plan"],
      "foo",
      Some("plan"),
    );
    case(Category::Mode, &["foo", "bar"], "plan", None);
    case(
      Category::Mode,
      &["full-access", "manual"],
      "bypassPermissions",
      Some("full-access"),
    );
    case(Category::Model, &["foo"], "bar", Some("bar"));
  }
}
