use super::*;

#[derive(Debug, Default)]
pub(crate) struct Instance {
  pub(crate) args: Vec<TextEdit>,
  pub(crate) label: TextEdit,
  pub(crate) phase: FormPhase,
  pub(crate) program: TextEdit,
  pub(crate) text_model: TextEdit,
  pub(crate) variables: Vec<Variable>,
}

impl Instance {
  pub(crate) fn arg(&mut self, index: usize) -> &mut TextEdit {
    if index >= self.args.len() {
      self.args.resize_with(index + 1, TextEdit::default);
    }

    &mut self.args[index]
  }

  pub(crate) fn changes(
    &self,
    info: &HarnessInfo,
    text_model: Option<&str>,
  ) -> Result<Vec<mikage_protocol::Change>, String> {
    let harness = &info.name;

    let mut changes = Vec::new();

    let mut set = |key: SettingKey, value: Option<SettingValue>| {
      changes.push(mikage_protocol::Change {
        key,
        scope: mikage_protocol::Scope::Global,
        value,
      });
    };

    let label = self.label.text.trim();

    if label != info.label {
      set(
        SettingKey::Label {
          harness: harness.clone(),
        },
        (!label.is_empty()).then(|| label.into()),
      );
    }

    let program = self.program.text.trim();

    if program.is_empty() && !info.builtin && info.base.is_none() {
      return Err("Enter the executable to run.".into());
    }

    if program != info.program {
      set(
        SettingKey::Program {
          harness: harness.clone(),
        },
        (!program.is_empty()).then(|| program.into()),
      );
    }

    let args = self
      .args
      .iter()
      .map(|arg| arg.text.clone())
      .filter(|arg| !arg.is_empty())
      .collect::<Vec<String>>();

    if args != info.args {
      set(
        SettingKey::Args {
          harness: harness.clone(),
        },
        Some(args.into()),
      );
    }

    let mut names = BTreeSet::new();

    for variable in &self.variables {
      let name = variable.name.text.trim();

      if name.is_empty() {
        continue;
      }

      if !SettingKey::variable(name) {
        return Err(format!(
          "`{name}` is not a variable name: use letters, digits and _."
        ));
      }

      if !names.insert(name.to_owned()) {
        return Err(format!("`{name}` is set twice."));
      }

      let env = SettingKey::Env {
        harness: harness.clone(),
        variable: name.into(),
      };

      let secret = SettingKey::Secret {
        harness: harness.clone(),
        variable: name.into(),
      };

      if variable.secret {
        let value = variable.hidden.expose_secret(str::to_owned);

        if !value.is_empty() {
          set(secret, Some(value.into()));
        } else if !info.secrets.contains(name) {
          return Err(format!("Enter a value for `{name}`."));
        }

        if info.env.contains_key(name) {
          set(env, None);
        }
      } else {
        if info.env.get(name) != Some(&variable.value.text) {
          set(env, Some(variable.value.text.clone().into()));
        }

        if info.secrets.contains(name) {
          set(secret, None);
        }
      }
    }

    for name in info.env.keys().filter(|name| !names.contains(*name)) {
      set(
        SettingKey::Env {
          harness: harness.clone(),
          variable: name.clone(),
        },
        None,
      );
    }

    for name in info.secrets.iter().filter(|name| !names.contains(*name)) {
      set(
        SettingKey::Secret {
          harness: harness.clone(),
          variable: name.clone(),
        },
        None,
      );
    }

    let model = self.text_model.text.trim();

    if model != text_model.unwrap_or_default() {
      set(
        SettingKey::TextModel {
          harness: harness.clone(),
        },
        (!model.is_empty()).then(|| model.into()),
      );
    }

    Ok(changes)
  }

  pub(crate) fn new(info: &HarnessInfo, text_model: Option<&str>) -> Self {
    Self {
      args: info.args.iter().map(TextEdit::new).collect(),
      label: TextEdit::new(&info.label),
      phase: FormPhase::Editing,
      program: TextEdit::new(&info.program),
      text_model: TextEdit::new(text_model.unwrap_or_default()),
      variables: info
        .env
        .iter()
        .map(|(name, value)| Variable::plain(name, value))
        .chain(info.secrets.iter().map(|name| Variable::stored(name)))
        .collect(),
    }
  }

  pub(crate) fn typed(&self) -> bool {
    self
      .args
      .iter()
      .chain([&self.label, &self.program, &self.text_model])
      .chain(
        self
          .variables
          .iter()
          .flat_map(|variable| [&variable.name, &variable.value]),
      )
      .any(Dialog::edited)
      || self
        .variables
        .iter()
        .any(|variable| !variable.hidden.is_empty())
  }

  pub(crate) fn variable(&mut self, index: usize) -> &mut Variable {
    if index >= self.variables.len() {
      self.variables.resize_with(index + 1, Variable::default);
    }

    &mut self.variables[index]
  }
}

impl Form for Instance {
  fn phase_mut(&mut self) -> Option<&mut FormPhase> {
    Some(&mut self.phase)
  }

  fn settle(&mut self, command: &Command, refusal: Option<&str>) -> Settled {
    let settled = self.phase.settle(command, refusal);

    if settled == Settled::Close {
      self.phase = FormPhase::Editing;

      for variable in &mut self.variables {
        variable.hidden = SecretInput::empty();
      }
    }

    settled
  }

  fn submission(&self, s: &State) -> Result<Submission, String> {
    let Some(info) = s.selected_provider() else {
      return Ok(Submission::Nothing);
    };

    let text_model = s.model.settings().text_model(None, &info.name);

    self
      .changes(info, text_model.as_deref())
      .map(Submission::from)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn changes() {
    let info = HarnessInfo {
      args: vec!["foo".into()],
      env: [("BAR".into(), "baz".into())].into(),
      label: "Foo".into(),
      program: "foo".into(),
      secrets: ["QUX".into()].into(),
      ..HarnessInfo::local("foo".parse().unwrap())
    };

    let mut instance = Instance::new(&info, None);

    assert_eq!(instance.changes(&info, None), Ok(Vec::new()));

    instance.label = TextEdit::new("");

    instance.args.push(TextEdit::new("bar"));

    instance.variables[0].toggle();

    instance.variables[0].hidden = SecretInput::new("quux");

    instance.variables[1].toggle();

    instance.variables[1].value = TextEdit::new("");

    instance.text_model = TextEdit::new("bob");

    let change =
      |key: &str, value: Option<SettingValue>| mikage_protocol::Change {
        key: key.parse().unwrap(),
        scope: mikage_protocol::Scope::Global,
        value,
      };

    assert_eq!(
      instance.changes(&info, None),
      Ok(vec![
        change("harness.foo.label", None),
        change(
          "harness.foo.args",
          Some(vec!["foo".to_owned(), "bar".to_owned()].into()),
        ),
        change("harness.foo.secret.BAR", Some("quux".into())),
        change("harness.foo.env.BAR", None),
        change("harness.foo.env.QUX", Some("".into())),
        change("harness.foo.secret.QUX", None),
        change("harness.foo.text-model", Some("bob".into())),
      ]),
    );

    instance.program = TextEdit::new(" ");

    assert_eq!(
      instance.changes(&info, None),
      Err("Enter the executable to run.".into()),
    );

    instance.program = TextEdit::new("foo");

    instance.variables[1].name = TextEdit::new("BAR");

    assert_eq!(
      instance.changes(&info, None),
      Err("`BAR` is set twice.".into()),
    );

    instance.variables[1].name = TextEdit::new("0");

    assert_eq!(
      instance.changes(&info, None),
      Err("`0` is not a variable name: use letters, digits and _.".into()),
    );
  }
}
