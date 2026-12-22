use super::*;

pub(crate) struct Harnesses {
  builtins: Vec<Harness>,
  data: Utf8PathBuf,
  secrets: Mutex<Secrets>,
}

impl Harnesses {
  pub(crate) fn all(&self, settings: &Settings) -> Vec<Harness> {
    let secrets = self.secrets.lock().unwrap();

    self
      .infos(settings)
      .into_iter()
      .map(|harness| self.instance(harness, &secrets))
      .collect()
  }

  pub(crate) fn builtin(&self, name: &str) -> bool {
    self
      .builtins
      .iter()
      .any(|harness| harness.name.to_string() == name)
  }

  pub(crate) fn builtins(&self) -> Vec<HarnessInfo> {
    self
      .builtins
      .iter()
      .map(|harness| HarnessInfo {
        args: harness.args.clone(),
        base: None,
        builtin: true,
        enabled: harness.enabled,
        env: harness.env.clone(),
        label: harness.label.clone(),
        name: harness.name.clone(),
        program: harness.program.clone(),
        secrets: BTreeSet::new(),
      })
      .collect()
  }

  pub(crate) fn generator(
    &self,
    settings: &Settings,
    thread: &Thread,
  ) -> Option<Harness> {
    let name = settings
      .text_harness(Some(thread.project))
      .or_else(|| thread.harness.clone())
      .unwrap_or_else(|| settings.harness(Some(thread.project)));

    let harnesses = self.all(settings);

    let usable = harnesses.iter().filter(|harness| harness.enabled);

    usable
      .clone()
      .find(|harness| harness.name == name)
      .or_else(|| usable.clone().next())
      .cloned()
  }

  pub(crate) fn infos(&self, settings: &Settings) -> Vec<HarnessInfo> {
    settings.harnesses(&self.builtins())
  }

  fn instance(&self, info: HarnessInfo, secrets: &Secrets) -> Harness {
    let HarnessInfo {
      args,
      base,
      builtin,
      enabled,
      mut env,
      label,
      name,
      program,
      secrets: variables,
    } = info;

    env.extend(variables.into_iter().filter_map(|variable| {
      let value = secrets.get(&name, &variable)?.to_owned();
      Some((variable, value))
    }));

    let template =
      if builtin { Some(&name) } else { base.as_ref() }.and_then(|template| {
        self
          .builtins
          .iter()
          .find(|harness| harness.name == *template)
      });

    match template {
      Some(template) => Harness {
        args,
        enabled,
        env,
        label,
        name,
        program,
        ..template.clone()
      },
      None => Harness {
        args,
        driver: DriverKind::Acp,
        enabled,
        env,
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label,
        name,
        program,
        text: None,
        versions: Versions::default(),
      },
    }
  }

  pub(crate) fn load(data: &Utf8Path, builtins: Vec<Harness>) -> Result<Self> {
    Ok(Self {
      builtins,
      data: data.into(),
      secrets: Mutex::new(Secrets::load(data)?),
    })
  }

  pub(crate) fn set_secrets(
    &self,
    secrets: Vec<(HarnessName, String, Option<String>)>,
  ) -> Result {
    let mut stored = self.secrets.lock().unwrap();

    let mut updated = stored.clone();

    for (harness, variable, value) in secrets {
      updated.set(&harness, &variable, value);
    }

    updated.save(&self.data)?;

    *stored = updated;

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn set_secrets() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let harnesses = Harnesses::load(data, Vec::new()).unwrap();

    let foo = "foo".parse::<HarnessName>().unwrap();

    let set = |value: &str| {
      harnesses.set_secrets(vec![(
        foo.clone(),
        "BAR".into(),
        Some(value.into()),
      )])
    };

    set("baz").unwrap();

    std::fs::create_dir(data.join("secrets.json.tmp")).unwrap();

    assert_eq!(
      set("qux").unwrap_err().to_string(),
      format!("failed to access secrets at `{data}/secrets.json`"),
    );

    assert_eq!(
      harnesses.secrets.lock().unwrap().get(&foo, "BAR"),
      Some("baz"),
    );
  }
}
