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
    if !self.instance.phase.editable() {
      return;
    }

    self.instance.phase = FormPhase::Editing;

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
  ) {
    match &self.step {
      AddStep::Config(_) => {}
      AddStep::Identity => {
        self.instance.phase = match self.id.text.trim().parse::<HarnessName>() {
          Err(_) => FormPhase::Refused(
            "Use lowercase letters and digits, with single hyphens between \
             words."
              .into(),
          ),
          Ok(name) if harnesses.iter().any(|info| info.name == name) => {
            FormPhase::Refused(format!("`{name}` already exists."))
          }
          Ok(name) => {
            self.step = AddStep::Config(name);
            FormPhase::Editing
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
  }

  pub(crate) fn submission(
    &self,
    builtins: &[HarnessInfo],
  ) -> Result<Submission, String> {
    match &self.step {
      AddStep::Config(name) => self
        .changes(&self.template(name, builtins))
        .map(Submission::from),
      AddStep::Identity | AddStep::Provider => Ok(Submission::Nothing),
    }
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
