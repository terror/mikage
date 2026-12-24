use super::*;

#[derive(Debug, Default)]
pub(crate) struct Variable {
  pub(crate) hidden: SecretInput,
  pub(crate) name: TextEdit,
  pub(crate) secret: bool,
  pub(crate) value: TextEdit,
}

impl Variable {
  pub(crate) fn changes(
    variables: &[Self],
    spec: &VariableSpec,
    (env, secrets): (&BTreeMap<String, String>, &BTreeSet<String>),
    key: impl Fn(String, bool) -> SettingKey,
    set: &mut impl FnMut(SettingKey, Option<SettingValue>),
  ) -> Result<(), String> {
    let mut names = BTreeSet::new();

    for variable in variables {
      let name = variable.name.text.trim();

      if name.is_empty() {
        continue;
      }

      if !(spec.valid)(name) {
        return Err(format!("`{name}` is not a {}.", spec.rule));
      }

      if !names.insert(name.to_owned()) {
        return Err(format!("`{name}` is set twice."));
      }

      if variable.secret {
        let value = variable.hidden.expose_secret(str::to_owned);

        if !value.is_empty() {
          set(key(name.into(), true), Some(value.into()));
        } else if !secrets.contains(name) {
          return Err(format!("Enter a value for `{name}`."));
        }

        if env.contains_key(name) {
          set(key(name.into(), false), None);
        }
      } else {
        if env.get(name) != Some(&variable.value.text) {
          set(
            key(name.into(), false),
            Some(variable.value.text.clone().into()),
          );
        }

        if secrets.contains(name) {
          set(key(name.into(), true), None);
        }
      }
    }

    for name in env.keys().filter(|name| !names.contains(*name)) {
      set(key(name.clone(), false), None);
    }

    for name in secrets.iter().filter(|name| !names.contains(*name)) {
      set(key(name.clone(), true), None);
    }

    Ok(())
  }

  pub(crate) fn plain(name: &str, value: &str) -> Self {
    Self {
      name: TextEdit::new(name),
      value: TextEdit::new(value),
      ..Self::default()
    }
  }

  pub(crate) fn stored(name: &str) -> Self {
    Self {
      name: TextEdit::new(name),
      secret: true,
      ..Self::default()
    }
  }

  pub(crate) fn toggle(&mut self) {
    self.secret = !self.secret;
  }
}
