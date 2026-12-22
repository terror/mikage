use super::*;

#[derive(Debug, Default)]
pub(crate) struct AddProvider {
  pub(crate) base: Option<HarnessName>,
  pub(crate) id: TextEdit,
  pub(crate) instance: Instance,
  pub(crate) step: AddStep,
}

impl AddProvider {
  pub(crate) fn back(&mut self) {
    self.instance.error = None;

    self.step = match self.step {
      AddStep::Config(_) => AddStep::Identity,
      AddStep::Identity | AddStep::Provider => AddStep::Provider,
    };
  }

  fn builtin<'a>(
    &self,
    builtins: &'a [HarnessInfo],
  ) -> Option<&'a HarnessInfo> {
    let base = self.base.as_ref()?;
    builtins.iter().find(|info| info.name == *base)
  }

  fn changes(
    &self,
    template: &HarnessInfo,
  ) -> Result<Vec<mikage_protocol::Change>, String> {
    let changes = self.instance.changes(template, None)?;

    let harness = template.name.clone();

    let base = template.base.clone().map(|base| mikage_protocol::Change {
      key: SettingKey::Base {
        harness: harness.clone(),
      },
      scope: mikage_protocol::Scope::Global,
      value: Some(base.to_string().into()),
    });

    let enabled = (!template.enabled).then(|| mikage_protocol::Change {
      key: SettingKey::Enabled {
        harness: harness.clone(),
      },
      scope: mikage_protocol::Scope::Global,
      value: Some(SettingValue::Bool(true)),
    });

    Ok(base.into_iter().chain(changes).chain(enabled).collect())
  }

  pub(crate) fn next(
    &mut self,
    builtins: &[HarnessInfo],
    harnesses: &[HarnessInfo],
  ) -> Option<(HarnessName, Vec<mikage_protocol::Change>)> {
    match &self.step {
      AddStep::Config(name) => {
        let template = self.template(name, builtins);

        match self.changes(&template) {
          Ok(changes) => return Some((template.name, changes)),
          Err(error) => self.instance.error = Some(error),
        }
      }
      AddStep::Identity => {
        self.instance.error = match self.id.text.trim().parse::<HarnessName>() {
          Err(_) => Some(
            "Use lowercase letters and digits, with single hyphens between \
             words."
              .into(),
          ),
          Ok(name) if harnesses.iter().any(|info| info.name == name) => {
            Some(format!("`{name}` already exists."))
          }
          Ok(name) => {
            self.step = AddStep::Config(name);
            None
          }
        };
      }
      AddStep::Provider => {
        let base = self.base.take();

        let n = base.as_ref().and_then(|base| {
          (2..=harnesses.len() + 2).find(|n| {
            harnesses
              .iter()
              .all(|info| info.name.to_string() != format!("{base}-{n}"))
          })
        });

        *self = Self {
          id: TextEdit::new(
            base
              .as_ref()
              .zip(n)
              .map_or_else(String::new, |(base, n)| format!("{base}-{n}")),
          ),
          base,
          step: AddStep::Identity,
          ..Self::default()
        };

        if let Some((builtin, n)) = self.builtin(builtins).zip(n) {
          self.instance = Instance {
            label: TextEdit::new(format!("{} {n}", builtin.label)),
            ..Instance::new(builtin, None)
          };
        }
      }
    }

    None
  }

  pub(crate) fn template(
    &self,
    name: &HarnessName,
    builtins: &[HarnessInfo],
  ) -> HarnessInfo {
    self.builtin(builtins).map_or_else(
      || HarnessInfo::local(name.clone()),
      |base| HarnessInfo {
        base: Some(base.name.clone()),
        builtin: false,
        name: name.clone(),
        ..base.clone()
      },
    )
  }
}
