use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
  values: BTreeMap<Scope, BTreeMap<SettingKey, SettingValue>>,
}

impl Settings {
  pub const HARNESS: &str = "claude-code";

  pub const REPROBE: Duration = Duration::from_mins(5);

  pub(crate) fn change(
    &mut self,
    scope: Scope,
    key: &SettingKey,
    value: Option<&SettingValue>,
  ) -> Result<(), StateError> {
    let definition = key.definition();

    ensure! {
      definition.scopes.contains(&scope.kind()),
      state_error::SettingScope { key: key.clone(), scope },
    }

    let Some(value) = value else {
      if let Some(values) = self.values.get_mut(&scope) {
        values.remove(key);
      }

      return Ok(());
    };

    ensure! {
      definition.kind.accepts(value),
      state_error::SettingInvalid { key: key.clone(), value: value.clone() },
    }

    self
      .values
      .entry(scope)
      .or_default()
      .insert(key.clone(), value.clone());

    Ok(())
  }

  #[must_use]
  pub fn config(
    &self,
    project: Option<ProjectId>,
    harness: &HarnessName,
  ) -> BTreeMap<String, String> {
    Scope::from(project)
      .chain()
      .into_iter()
      .rev()
      .flat_map(|scope| self.values(scope))
      .filter_map(|(key, value)| match key {
        SettingKey::Option {
          harness: candidate,
          option,
        } if candidate == harness => {
          Some((option.clone(), value.text()?.to_owned()))
        }
        _ => None,
      })
      .collect()
  }

  #[must_use]
  pub fn get(&self, scope: Scope, key: &SettingKey) -> Option<&SettingValue> {
    self.values.get(&scope)?.get(key)
  }

  #[must_use]
  pub fn harness(&self, project: Option<ProjectId>) -> HarnessName {
    self
      .resolve(project.into(), &SettingKey::Harness)
      .and_then(|resolved| resolved.value.text()?.parse().ok())
      .unwrap_or_else(|| Self::HARNESS.parse().unwrap())
  }

  #[must_use]
  pub fn reprobe(&self) -> Duration {
    self
      .resolve(Scope::Global, &SettingKey::Reprobe)
      .and_then(|resolved| resolved.value.integer())
      .map_or(Self::REPROBE, Duration::from_mins)
  }

  #[must_use]
  pub fn resolve(&self, scope: Scope, key: &SettingKey) -> Option<Resolved> {
    scope
      .chain()
      .into_iter()
      .find_map(|scope| {
        Some(Resolved {
          source: Some(scope),
          value: self.get(scope, key)?.clone(),
        })
      })
      .or_else(|| {
        Some(Resolved {
          source: None,
          value: key.definition().default_value()?,
        })
      })
  }

  #[must_use]
  pub fn resolved(&self, scope: Scope) -> BTreeMap<SettingKey, Resolved> {
    Definition::ALL
      .iter()
      .filter_map(|definition| definition.key.parse::<SettingKey>().ok())
      .chain(
        scope
          .chain()
          .into_iter()
          .flat_map(|scope| self.values(scope).map(|(key, _)| key.clone())),
      )
      .filter_map(|key| Some((key.clone(), self.resolve(scope, &key)?)))
      .collect()
  }

  pub fn values(
    &self,
    scope: Scope,
  ) -> impl Iterator<Item = (&SettingKey, &SettingValue)> {
    self.values.get(&scope).into_iter().flatten()
  }
}
