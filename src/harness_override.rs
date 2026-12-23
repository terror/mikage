use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HarnessOverride {
  args: Option<Vec<String>>,
  enabled: Option<bool>,
  #[serde(default)]
  env: BTreeMap<String, String>,
  label: Option<String>,
  program: Option<String>,
  text: Option<TextOverride>,
}

impl HarnessOverride {
  const SECRETS: [&'static str; 5] =
    ["AUTH", "KEY", "PASSWORD", "SECRET", "TOKEN"];

  pub(crate) fn changes(
    self,
    harness: HarnessName,
    builtin: bool,
    path: &Utf8Path,
  ) -> Result<Vec<Change>> {
    let Self {
      args,
      enabled,
      env,
      label,
      program,
      text,
    } = self;

    ensure! {
      builtin || program.is_some(),
      error::ImportProgram { harness, path },
    }

    for variable in env.keys() {
      ensure! {
        SettingKey::variable(variable),
        error::ImportVariable {
          harness,
          path,
          variable,
        },
      }
    }

    let change = |key: SettingKey, value: SettingValue| Change {
      key,
      scope: Scope::Global,
      value: Some(value),
    };

    let mut changes = Vec::new();

    changes.extend(args.map(|args| {
      change(
        SettingKey::Args {
          harness: harness.clone(),
        },
        args.into(),
      )
    }));

    changes.extend(enabled.map(|enabled| {
      change(
        SettingKey::Enabled {
          harness: harness.clone(),
        },
        SettingValue::Bool(enabled),
      )
    }));

    changes.extend(env.into_iter().map(|(variable, value)| {
      let secret = Self::SECRETS
        .iter()
        .any(|word| variable.to_uppercase().contains(word));

      let key = if secret {
        SettingKey::Secret {
          harness: harness.clone(),
          variable,
        }
      } else {
        SettingKey::Env {
          harness: harness.clone(),
          variable,
        }
      };

      change(key, value.into())
    }));

    changes.extend(label.map(|label| {
      change(
        SettingKey::Label {
          harness: harness.clone(),
        },
        label.into(),
      )
    }));

    changes.extend(program.map(|program| {
      change(
        SettingKey::Program {
          harness: harness.clone(),
        },
        program.into(),
      )
    }));

    changes.extend(
      text
        .and_then(|text| text.model)
        .map(|model| change(SettingKey::TextModel { harness }, model.into())),
    );

    Ok(changes)
  }
}
